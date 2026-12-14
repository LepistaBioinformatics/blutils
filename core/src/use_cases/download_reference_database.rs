use super::{
    build_ref_db_from_ncbi_files,
    list_reference_databases::fetch_remote_metadata,
};
use crate::domain::{
    dtos::reference_database::ReferenceDatabaseCatalog,
    entities::fetch_remote_archive::FetchRemoteArchive,
};

use mycelium_base::utils::errors::{execution_err, MappedErrors};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tracing::{info, warn};

#[derive(Clone, Debug)]
pub struct DownloadReferenceDatabaseConfig {
    /// The catalog id of the database (e.g. `ncbi-16s`).
    pub id: String,
    pub output_directory: PathBuf,

    /// Download, extract and build again even when the outputs are current.
    pub force: bool,

    /// Stop after the extraction; the taxonomy database is not built.
    pub skip_build: bool,
    pub ignore_taxids: Option<Vec<u64>>,
    pub replace_rank: Option<HashMap<String, String>>,
    pub drop_non_linnaean_taxonomies: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadedReferenceDatabase {
    pub id: String,

    /// The suggested `--taxon` value for `blu blastn`.
    pub taxon: String,

    /// The value for `blu blastn --database`.
    pub blast_database_path: PathBuf,
    pub taxdump_directory_path: PathBuf,

    /// The value for `blu blastn --tax-file`; `None` when the build was
    /// skipped and no previous build exists.
    pub taxonomy_file_path: Option<PathBuf>,
    pub manifest_path: PathBuf,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ManifestSource<'a> {
    archive_url: &'a str,
    md5: &'a str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest<'a> {
    blutils_version: &'a str,
    last_updated: Option<String>,
    database: ManifestSource<'a>,
    taxonomy: ManifestSource<'a>,
    #[serde(flatten)]
    outputs: &'a DownloadedReferenceDatabase,
}

struct Archive {
    path: PathBuf,
    md5: String,
    downloaded: bool,
}

/// Download a reference database of the catalog and build its taxonomy
///
/// Downloads the BLAST archive and the taxonomy dump, verifies both against
/// the provider MD5, extracts them and builds the Blutils taxonomy database.
/// Steps whose outputs are already current are skipped unless `force` is set.
#[tracing::instrument(name = "Download reference database", skip_all)]
pub fn download_reference_database(
    config: DownloadReferenceDatabaseConfig,
    fetcher: &dyn FetchRemoteArchive,
) -> Result<DownloadedReferenceDatabase, MappedErrors> {
    let catalog = ReferenceDatabaseCatalog::load()?;
    let database = catalog.find(&config.id)?;
    let name = &database.blast_database_name;

    let output_directory = &config.output_directory;
    let archives_directory = output_directory.join("archives");
    fs::create_dir_all(&archives_directory)
        .map_err(|err| io_err("create", &archives_directory, err))?;

    // ? -----------------------------------------------------------------------
    // ? Download and extract the BLAST database and the taxonomy dump
    // ? -----------------------------------------------------------------------

    let database_archive = ensure_archive(
        fetcher,
        &database.archive_url,
        &database.md5_url,
        &archives_directory,
        config.force,
    )?;

    let taxonomy_archive = ensure_archive(
        fetcher,
        &catalog.taxonomy.archive_url,
        &catalog.taxonomy.md5_url,
        &archives_directory,
        config.force,
    )?;

    let database_directory = output_directory.join(name);
    let taxdump_directory = output_directory.join(&catalog.taxonomy.name);

    let database_extracted = ensure_extracted(
        fetcher,
        &database_archive,
        &database_directory,
        config.force,
    )?;

    let taxonomy_extracted = ensure_extracted(
        fetcher,
        &taxonomy_archive,
        &taxdump_directory,
        config.force,
    )?;

    // ? -----------------------------------------------------------------------
    // ? Build the taxonomy database
    // ? -----------------------------------------------------------------------

    let blast_database_path = database_directory.join(name);
    let taxonomy_file = output_directory.join(format!("{name}.blutils.json"));

    if !config.skip_build {
        let is_current = taxonomy_file.is_file()
            && !database_extracted
            && !taxonomy_extracted;

        if is_current {
            info!("Taxonomy database is up to date: {taxonomy_file:?}");
        } else {
            // A previous build must not survive a failed rebuild.
            if taxonomy_file.exists() {
                fs::remove_file(&taxonomy_file)
                    .map_err(|err| io_err("remove", &taxonomy_file, err))?;
            }

            // The build writes `<stem>.blutils.json` next to the given path.
            build_ref_db_from_ncbi_files(
                &blast_database_path.to_string_lossy(),
                taxdump_directory.to_owned(),
                config.ignore_taxids,
                config.replace_rank,
                config.drop_non_linnaean_taxonomies,
                output_directory.join(format!("{name}.json")),
            )?;
        }
    }

    // ? -----------------------------------------------------------------------
    // ? Write the manifest
    // ? -----------------------------------------------------------------------

    let last_updated =
        match fetch_remote_metadata(fetcher, &database.metadata_url) {
            Ok(metadata) => metadata.last_updated,
            Err(err) => {
                warn!("Could not read the metadata of {}: {err}", database.id);
                None
            }
        };

    let outputs = DownloadedReferenceDatabase {
        id: database.id.to_owned(),
        taxon: database.taxon.to_owned(),
        blast_database_path,
        taxdump_directory_path: taxdump_directory,
        taxonomy_file_path: taxonomy_file.is_file().then_some(taxonomy_file),
        manifest_path: output_directory
            .join(format!("{}.manifest.json", database.id)),
    };

    let manifest = serde_json::to_string_pretty(&Manifest {
        blutils_version: env!("CARGO_PKG_VERSION"),
        last_updated,
        database: ManifestSource {
            archive_url: &database.archive_url,
            md5: &database_archive.md5,
        },
        taxonomy: ManifestSource {
            archive_url: &catalog.taxonomy.archive_url,
            md5: &taxonomy_archive.md5,
        },
        outputs: &outputs,
    })
    .map_err(|err| {
        execution_err(format!("Could not serialize the manifest: {err}"))
    })?;

    fs::write(&outputs.manifest_path, manifest + "\n")
        .map_err(|err| io_err("write", &outputs.manifest_path, err))?;

    Ok(outputs)
}

/// Makes sure the archive at `archive_url` is in `archives_directory` and
/// matches the provider MD5, downloading it only when needed.
fn ensure_archive(
    fetcher: &dyn FetchRemoteArchive,
    archive_url: &str,
    md5_url: &str,
    archives_directory: &Path,
    force: bool,
) -> Result<Archive, MappedErrors> {
    let file_name = archive_url.rsplit('/').next().unwrap_or(archive_url);
    let path = archives_directory.join(file_name);

    let expected =
        parse_md5(&fetcher.fetch_text(md5_url)?).ok_or_else(|| {
            execution_err(format!("No MD5 checksum found at {md5_url}"))
        })?;

    if !force && path.is_file() && file_md5(&path)? == expected {
        info!("Archive is up to date: {path:?}");

        return Ok(Archive {
            path,
            md5: expected,
            downloaded: false,
        });
    }

    info!("Downloading {archive_url}");

    let partial = archives_directory.join(format!("{file_name}.part"));

    let verified = fetcher
        .download(archive_url, &partial)
        .and_then(|_| file_md5(&partial))
        .and_then(|actual| {
            if actual == expected {
                return Ok(());
            }

            execution_err(format!(
                "MD5 mismatch for {archive_url}: expected {expected}, got {actual}"
            ))
            .as_error()
        });

    if let Err(err) = verified {
        let _ = fs::remove_file(&partial);
        return Err(err);
    }

    fs::rename(&partial, &path).map_err(|err| io_err("write", &path, err))?;

    Ok(Archive {
        path,
        md5: expected,
        downloaded: true,
    })
}

/// Extracts the archive into `destination` when it was just downloaded, when
/// forced or when `destination` is missing. Returns whether it extracted.
fn ensure_extracted(
    fetcher: &dyn FetchRemoteArchive,
    archive: &Archive,
    destination: &Path,
    force: bool,
) -> Result<bool, MappedErrors> {
    if !force && !archive.downloaded && destination.is_dir() {
        info!("Already extracted: {destination:?}");
        return Ok(false);
    }

    info!("Extracting {:?}", archive.path);

    // Extracted aside and renamed, so an interrupted extraction is never
    // mistaken for a finished one.
    let mut partial = destination.as_os_str().to_owned();
    partial.push(".part");
    let partial = PathBuf::from(partial);

    for directory in [&partial, &destination.to_path_buf()] {
        if directory.exists() {
            fs::remove_dir_all(directory)
                .map_err(|err| io_err("remove", directory, err))?;
        }
    }

    fs::create_dir_all(&partial)
        .map_err(|err| io_err("create", &partial, err))?;

    fetcher.extract(&archive.path, &partial)?;

    fs::rename(&partial, destination)
        .map_err(|err| io_err("write", destination, err))?;

    Ok(true)
}

/// Reads the checksum from a `md5sum`-style line (`<hex>  <file name>`).
fn parse_md5(content: &str) -> Option<String> {
    content
        .split_whitespace()
        .next()
        .filter(|token| {
            token.len() == 32 && token.chars().all(|c| c.is_ascii_hexdigit())
        })
        .map(str::to_lowercase)
}

struct Md5Writer(md5::Context);

impl Write for Md5Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.consume(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn file_md5(path: &Path) -> Result<String, MappedErrors> {
    let mut file =
        fs::File::open(path).map_err(|err| io_err("read", path, err))?;
    let mut writer = Md5Writer(md5::Context::new());

    io::copy(&mut file, &mut writer)
        .map_err(|err| io_err("read", path, err))?;

    Ok(format!("{:x}", writer.0.compute()))
}

fn io_err(action: &str, path: &Path, err: io::Error) -> MappedErrors {
    execution_err(format!("Could not {action} {path:?}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_md5_md5sum_line_returns_the_lowercase_checksum() {
        assert_eq!(
            parse_md5("613CCB13F0F8B8C4F81DD99A07FD7840  16S.tar.gz\n"),
            Some("613ccb13f0f8b8c4f81dd99a07fd7840".to_string())
        );
    }

    #[test]
    fn parse_md5_without_a_checksum_returns_none() {
        assert_eq!(parse_md5(""), None);
        assert_eq!(parse_md5("<html>Not Found</html>"), None);
        assert_eq!(parse_md5("613ccb13  file"), None);
    }

    #[test]
    fn file_md5_returns_the_hex_digest_of_the_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file");
        fs::write(&path, "hello world").unwrap();

        assert_eq!(
            file_md5(&path).unwrap(),
            "5eb63bbbe01eeed093cb22bb8f5acdc3"
        );
    }
}
