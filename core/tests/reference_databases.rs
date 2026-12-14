//! `list_reference_databases` and `download_reference_database` over a mock
//! `FetchRemoteArchive`. The build step shells out to `blastdbcmd` and is
//! covered through the `blu` binary (`ports/cli/tests/reference_databases.rs`);
//! here every download runs with `skip_build`.

use blul_core::{
    domain::entities::fetch_remote_archive::FetchRemoteArchive,
    use_cases::{
        download_reference_database, list_reference_databases,
        DownloadReferenceDatabaseConfig, RemoteMetadata,
    },
};
use mycelium_base::utils::errors::{execution_err, MappedErrors};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

const BASE: &str = "https://ftp.ncbi.nlm.nih.gov/blast/db";
const TAXDUMP: &str =
    "https://ftp.ncbi.nlm.nih.gov/pub/taxonomy/new_taxdump/new_taxdump.tar.gz";

/// Serves in-memory "remote" files. An archive is any byte string; `extract`
/// writes it as `<destination>/content`.
#[derive(Debug, Default)]
struct MockFetcher {
    files: HashMap<String, Vec<u8>>,
    calls: Mutex<Vec<String>>,
}

impl MockFetcher {
    fn with(mut self, url: &str, content: &[u8]) -> Self {
        self.files.insert(url.to_string(), content.to_vec());
        self
    }

    /// Adds an archive and the matching `.md5` file.
    fn with_archive(self, url: &str, content: &[u8]) -> Self {
        let md5 = format!("{:x}  archive\n", md5::compute(content));
        self.with(url, content)
            .with(&format!("{url}.md5"), md5.as_bytes())
    }

    fn get(&self, url: &str) -> Result<&Vec<u8>, MappedErrors> {
        self.files
            .get(url)
            .ok_or_else(|| execution_err(format!("Could not fetch {url}")))
    }

    fn calls(&self, prefix: &str) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|call| call.starts_with(prefix))
            .cloned()
            .collect()
    }
}

impl FetchRemoteArchive for MockFetcher {
    fn fetch_text(&self, url: &str) -> Result<String, MappedErrors> {
        self.calls.lock().unwrap().push(format!("text {url}"));
        Ok(String::from_utf8(self.get(url)?.to_owned()).unwrap())
    }

    fn download(
        &self,
        url: &str,
        destination: &Path,
    ) -> Result<(), MappedErrors> {
        self.calls.lock().unwrap().push(format!("download {url}"));
        fs::write(destination, self.get(url)?).unwrap();
        Ok(())
    }

    fn extract(
        &self,
        archive: &Path,
        destination: &Path,
    ) -> Result<(), MappedErrors> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("extract {}", archive.display()));
        fs::copy(archive, destination.join("content")).unwrap();
        Ok(())
    }
}

fn metadata_json() -> &'static [u8] {
    br#"{"dbname":"16S_ribosomal_RNA","number-of-sequences":27657,
        "bytes-total-compressed":72941745,"last-updated":"2026-12-10T00:00:00"}"#
}

fn remote_16s() -> MockFetcher {
    MockFetcher::default()
        .with_archive(&format!("{BASE}/16S_ribosomal_RNA.tar.gz"), b"blast-v1")
        .with_archive(TAXDUMP, b"taxdump-v1")
        .with(
            &format!("{BASE}/16S_ribosomal_RNA-nucl-metadata.json"),
            metadata_json(),
        )
}

fn config(output_directory: &Path) -> DownloadReferenceDatabaseConfig {
    DownloadReferenceDatabaseConfig {
        id: "ncbi-16s".to_string(),
        output_directory: output_directory.to_path_buf(),
        force: false,
        skip_build: true,
        ignore_taxids: None,
        replace_rank: None,
        drop_non_linnaean_taxonomies: None,
    }
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];

    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path.strip_prefix(dir).unwrap().to_path_buf());
            }
        }
    }

    files.sort();
    files
}

// ? ---------------------------------------------------------------------------
// ? list_reference_databases
// ? ---------------------------------------------------------------------------

#[test]
fn list_without_filter_returns_the_whole_catalog_without_remote_figures() {
    let listing = list_reference_databases(None, None).unwrap();

    assert_eq!(listing.len(), 8);
    assert!(listing.iter().all(|entry| entry.remote.is_none()));
}

#[test]
fn list_marker_filter_is_case_insensitive() {
    let listing = list_reference_databases(Some("its"), None).unwrap();
    let ids: Vec<&str> = listing
        .iter()
        .map(|entry| entry.database.id.as_str())
        .collect();

    assert_eq!(ids, ["ncbi-its-fungi", "ncbi-its-eukaryotes"]);
}

#[test]
fn list_unknown_marker_returns_no_entries() {
    assert!(list_reference_databases(Some("coi"), None)
        .unwrap()
        .is_empty());
}

#[test]
fn list_with_fetcher_adds_remote_figures_and_keeps_unreadable_entries() {
    // Only the 16S metadata exists on the mock remote.
    let fetcher = remote_16s();
    let listing = list_reference_databases(None, Some(&fetcher)).unwrap();

    assert_eq!(listing.len(), 8);

    let with_figures: Vec<_> = listing
        .iter()
        .filter(|entry| entry.remote.is_some())
        .collect();

    assert_eq!(with_figures.len(), 1);
    assert_eq!(with_figures[0].database.id, "ncbi-16s");
    assert_eq!(
        with_figures[0].remote,
        Some(RemoteMetadata {
            sequences: Some(27657),
            compressed_bytes: Some(72941745),
            last_updated: Some("2026-12-10T00:00:00".to_string()),
        })
    );
}

#[test]
fn list_serializes_catalog_fields_flat_with_remote_nested() {
    let fetcher = remote_16s();
    let listing =
        list_reference_databases(Some("16S"), Some(&fetcher)).unwrap();
    let json = serde_json::to_value(&listing).unwrap();

    assert_eq!(json[0]["id"], "ncbi-16s");
    assert_eq!(json[0]["blastDatabaseName"], "16S_ribosomal_RNA");
    assert_eq!(json[0]["remote"]["compressedBytes"], 72941745);
}

// ? ---------------------------------------------------------------------------
// ? download_reference_database
// ? ---------------------------------------------------------------------------

#[test]
fn download_skip_build_produces_the_documented_layout() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("refdb");
    let fetcher = remote_16s();

    let downloaded =
        download_reference_database(config(&out), &fetcher).unwrap();

    assert_eq!(
        files_under(&out),
        [
            "16S_ribosomal_RNA/content",
            "archives/16S_ribosomal_RNA.tar.gz",
            "archives/new_taxdump.tar.gz",
            "ncbi-16s.manifest.json",
            "new_taxdump/content",
        ]
        .map(PathBuf::from)
    );
    assert_eq!(
        fs::read(out.join("16S_ribosomal_RNA/content")).unwrap(),
        b"blast-v1"
    );

    assert_eq!(downloaded.id, "ncbi-16s");
    assert_eq!(downloaded.taxon, "bacteria");
    assert_eq!(
        downloaded.blast_database_path,
        out.join("16S_ribosomal_RNA/16S_ribosomal_RNA")
    );
    assert_eq!(downloaded.taxdump_directory_path, out.join("new_taxdump"));
    assert_eq!(downloaded.taxonomy_file_path, None);
    assert_eq!(downloaded.manifest_path, out.join("ncbi-16s.manifest.json"));
}

#[test]
fn download_writes_a_manifest_with_sources_checksums_and_version() {
    let dir = tempfile::tempdir().unwrap();
    let fetcher = remote_16s();

    let downloaded =
        download_reference_database(config(dir.path()), &fetcher).unwrap();

    let content = fs::read_to_string(downloaded.manifest_path).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&content).unwrap();

    assert_eq!(manifest["id"], "ncbi-16s");
    assert_eq!(content.matches(r#""id""#).count(), 1, "{content}");
    assert_eq!(manifest["blutilsVersion"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["lastUpdated"], "2026-12-10T00:00:00");
    assert_eq!(
        manifest["database"]["archiveUrl"],
        format!("{BASE}/16S_ribosomal_RNA.tar.gz")
    );
    assert_eq!(
        manifest["database"]["md5"],
        format!("{:x}", md5::compute(b"blast-v1"))
    );
    assert_eq!(manifest["taxonomy"]["archiveUrl"], TAXDUMP);
    assert_eq!(
        manifest["taxonomy"]["md5"],
        format!("{:x}", md5::compute(b"taxdump-v1"))
    );
    assert_eq!(manifest["taxon"], "bacteria");
    assert!(manifest["taxonomyFilePath"].is_null());
}

#[test]
fn download_without_readable_metadata_stores_null_last_updated() {
    let dir = tempfile::tempdir().unwrap();
    let mut fetcher = remote_16s();
    fetcher
        .files
        .remove(&format!("{BASE}/16S_ribosomal_RNA-nucl-metadata.json"));

    let downloaded =
        download_reference_database(config(dir.path()), &fetcher).unwrap();

    let manifest: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(downloaded.manifest_path).unwrap(),
    )
    .unwrap();

    assert!(manifest["lastUpdated"].is_null());
}

#[test]
fn download_unknown_id_fails_before_any_remote_access() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("refdb");
    let fetcher = remote_16s();

    let mut unknown = config(&out);
    unknown.id = "silva-138".to_string();

    let err = download_reference_database(unknown, &fetcher)
        .unwrap_err()
        .to_string();

    assert!(err.contains("Unknown reference database"), "{err}");
    assert!(err.contains("ncbi-16s"), "{err}");
    assert!(fetcher.calls("").is_empty());
    assert!(!out.exists());
}

#[test]
fn download_md5_mismatch_fails_and_leaves_no_archive() {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("{BASE}/16S_ribosomal_RNA.tar.gz");
    // The archive served is not the one the checksum was computed for.
    let fetcher = remote_16s().with(&url, b"corrupted");

    let err = download_reference_database(config(dir.path()), &fetcher)
        .unwrap_err()
        .to_string();

    assert!(err.contains(&format!("MD5 mismatch for {url}")), "{err}");
    assert!(files_under(dir.path()).is_empty());
    assert!(fetcher.calls("extract").is_empty());
}

#[test]
fn download_unreachable_md5_fails_before_downloading_the_archive() {
    let dir = tempfile::tempdir().unwrap();
    let mut fetcher = remote_16s();
    fetcher
        .files
        .remove(&format!("{BASE}/16S_ribosomal_RNA.tar.gz.md5"));

    assert!(download_reference_database(config(dir.path()), &fetcher).is_err());
    assert!(fetcher.calls("download").is_empty());
}

#[test]
fn download_md5_file_without_checksum_fails_naming_the_url() {
    let dir = tempfile::tempdir().unwrap();
    let md5_url = format!("{BASE}/16S_ribosomal_RNA.tar.gz.md5");
    let fetcher = remote_16s().with(&md5_url, b"<html>moved</html>");

    let err = download_reference_database(config(dir.path()), &fetcher)
        .unwrap_err()
        .to_string();

    assert!(
        err.contains(&format!("No MD5 checksum found at {md5_url}")),
        "{err}"
    );
}

#[test]
fn download_twice_reuses_current_archives_and_extractions() {
    let dir = tempfile::tempdir().unwrap();
    let fetcher = remote_16s();

    download_reference_database(config(dir.path()), &fetcher).unwrap();
    download_reference_database(config(dir.path()), &fetcher).unwrap();

    assert_eq!(fetcher.calls("download").len(), 2);
    assert_eq!(fetcher.calls("extract").len(), 2);
}

#[test]
fn download_with_force_redoes_download_and_extraction() {
    let dir = tempfile::tempdir().unwrap();
    let fetcher = remote_16s();

    download_reference_database(config(dir.path()), &fetcher).unwrap();

    let mut forced = config(dir.path());
    forced.force = true;
    download_reference_database(forced, &fetcher).unwrap();

    assert_eq!(fetcher.calls("download").len(), 4);
    assert_eq!(fetcher.calls("extract").len(), 4);
}

#[test]
fn download_after_a_provider_update_replaces_only_the_changed_archive() {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("{BASE}/16S_ribosomal_RNA.tar.gz");

    download_reference_database(config(dir.path()), &remote_16s()).unwrap();

    let updated = remote_16s().with_archive(&url, b"blast-v2");
    download_reference_database(config(dir.path()), &updated).unwrap();

    assert_eq!(updated.calls("download"), [format!("download {url}")]);
    assert_eq!(updated.calls("extract").len(), 1);
    assert_eq!(
        fs::read(dir.path().join("16S_ribosomal_RNA/content")).unwrap(),
        b"blast-v2"
    );
}

#[test]
fn download_with_missing_extraction_extracts_again_without_downloading() {
    let dir = tempfile::tempdir().unwrap();

    download_reference_database(config(dir.path()), &remote_16s()).unwrap();
    fs::remove_dir_all(dir.path().join("new_taxdump")).unwrap();

    let fetcher = remote_16s();
    download_reference_database(config(dir.path()), &fetcher).unwrap();

    assert!(fetcher.calls("download").is_empty());
    assert_eq!(fetcher.calls("extract").len(), 1);
    assert!(dir.path().join("new_taxdump/content").is_file());
}
