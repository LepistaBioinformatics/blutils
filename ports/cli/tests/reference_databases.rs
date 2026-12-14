//! `blu build-db list` and `blu build-db download` through the binary, with
//! fake `curl`/`tar`/`blastdbcmd` on the CHILD's `PATH` (`tests/bin/download`).
//! The fake `curl` serves files from a local directory, so no test touches the
//! network.
#![cfg(unix)]

mod common;

use common::{blu, fake_path};
use predicates::prelude::*;
use std::{fs, path::Path, process::Command};

const MISSING_DEPENDENCIES: &str = "Missing dependencies detected. Please install them before running the command again.";

const NAMES: &str = "\
1\t|\troot\t|\t\t|\tscientific name\t|
2\t|\tBacteria\t|\tBacteria <bacteria>\t|\tscientific name\t|
1239\t|\tBacillota\t|\t\t|\tscientific name\t|
1386\t|\tBacillus\t|\t\t|\tscientific name\t|
1423\t|\tBacillus subtilis\t|\t\t|\tscientific name\t|
";

const NODES: &str = "\
1\t|\t1\t|\tno rank\t|
2\t|\t1\t|\tdomain\t|
1239\t|\t2\t|\tphylum\t|
1386\t|\t1239\t|\tgenus\t|
1423\t|\t1386\t|\tspecies\t|
";

const LINEAGES: &str = "\
1\t|\t\t|
2\t|\t1 \t|
1239\t|\t1 2 \t|
1386\t|\t1 2 1239 \t|
1423\t|\t1 2 1239 1386 \t|
";

/// Packs `files` into `<remote>/<name>.tar.gz` and writes the matching
/// `.md5`, like the provider does.
fn publish(remote: &Path, name: &str, files: &[(&str, &str)]) {
    let staging = tempfile::tempdir().unwrap();
    for (file, content) in files {
        fs::write(staging.path().join(file), content).unwrap();
    }

    let archive = remote.join(format!("{name}.tar.gz"));
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(staging.path())
        .args(files.iter().map(|(file, _)| file))
        .status()
        .unwrap();
    assert!(status.success());

    fs::write(
        remote.join(format!("{name}.tar.gz.md5")),
        format!(
            "{:x}  {name}.tar.gz\n",
            md5::compute(fs::read(&archive).unwrap())
        ),
    )
    .unwrap();
}

/// A local stand-in for the NCBI site with the 16S database and the taxdump.
fn remote(dir: &Path) -> std::path::PathBuf {
    let remote = dir.join("remote");
    fs::create_dir(&remote).unwrap();

    publish(
        &remote,
        "16S_ribosomal_RNA",
        &[("16S_ribosomal_RNA.nsq", ""), ("taxdb.btd", "")],
    );
    publish(
        &remote,
        "new_taxdump",
        &[
            ("names.dmp", NAMES),
            ("nodes.dmp", NODES),
            ("taxidlineage.dmp", LINEAGES),
            ("delnodes.dmp", ""),
            ("merged.dmp", ""),
        ],
    );
    fs::write(
        remote.join("16S_ribosomal_RNA-nucl-metadata.json"),
        r#"{"number-of-sequences":2,"bytes-total-compressed":2500000,"last-updated":"2026-12-10T00:00:00"}"#,
    )
    .unwrap();

    remote
}

fn download(dir: &Path, scenario: &str, extra: &[&str]) -> assert_cmd::Command {
    let mut cmd = blu(dir);
    cmd.env("PATH", fake_path(scenario))
        .env("FAKE_REMOTE_DIR", dir.join("remote"))
        .env(
            "FAKE_BLASTDBCMD_STDOUT",
            "ACC1.1  1423  0\nACC2.1  1423  1\n",
        )
        .args(["build-db", "download", "ncbi-16s", "-o", "refdb"])
        .args(extra);
    cmd
}

// ? ---------------------------------------------------------------------------
// ? build-db list
// ? ---------------------------------------------------------------------------

#[test]
fn list_prints_every_catalog_entry_without_host_tools() {
    let dir = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();

    let assert = blu(dir.path())
        .env("PATH", empty.path())
        .args(["build-db", "list"])
        .assert()
        .success();

    let stdout =
        String::from_utf8(assert.get_output().stdout.to_owned()).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();

    assert_eq!(lines.len(), 9, "{stdout}");
    assert!(lines[0].starts_with("ID "), "{stdout}");
    assert!(lines[0].ends_with("DESCRIPTION"), "{stdout}");
    assert!(!lines[0].contains("SEQUENCES"), "{stdout}");
    assert!(lines[1].starts_with("ncbi-16s "), "{stdout}");
    assert!(lines[1].contains("bacteria"), "{stdout}");
}

#[test]
fn list_marker_filter_keeps_only_that_marker() {
    let dir = tempfile::tempdir().unwrap();

    blu(dir.path())
        .args(["build-db", "list", "--marker", "its"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ncbi-its-fungi"))
        .stdout(predicate::str::contains("ncbi-its-eukaryotes"))
        .stdout(predicate::str::contains("ncbi-16s").not());
}

#[test]
fn list_remote_adds_provider_figures_and_dashes_for_unreadable_entries() {
    let dir = tempfile::tempdir().unwrap();
    remote(dir.path());

    let assert = blu(dir.path())
        .env("PATH", fake_path("download"))
        .env("FAKE_REMOTE_DIR", dir.path().join("remote"))
        .args(["build-db", "list", "--remote"])
        .assert()
        .success();

    let stdout =
        String::from_utf8(assert.get_output().stdout.to_owned()).unwrap();
    let row = |id: &str| -> Vec<&str> {
        stdout
            .lines()
            .find(|line| line.starts_with(id))
            .unwrap()
            .split_whitespace()
            .collect()
    };

    assert!(stdout.lines().next().unwrap().contains("SEQUENCES"));
    assert!(row("ncbi-16s ").contains(&"2026-12-10"), "{stdout}");
    assert!(row("ncbi-16s ").join(" ").contains("2.5 MB"), "{stdout}");
    // Only the 16S metadata exists on the fake remote.
    assert!(
        row("ncbi-its-fungi ").join(" ").contains("- - -"),
        "{stdout}"
    );
}

#[test]
fn list_json_format_prints_the_listing_as_json() {
    let dir = tempfile::tempdir().unwrap();

    let assert = blu(dir.path())
        .args(["build-db", "list", "-m", "16S", "--format", "json"])
        .assert()
        .success();

    let listing: serde_json::Value =
        serde_json::from_slice(&assert.get_output().stdout).unwrap();

    assert_eq!(listing.as_array().unwrap().len(), 1);
    assert_eq!(listing[0]["id"], "ncbi-16s");
    assert_eq!(listing[0]["blastDatabaseName"], "16S_ribosomal_RNA");
    assert!(listing[0]["remote"].is_null());
}

// ? ---------------------------------------------------------------------------
// ? build-db download
// ? ---------------------------------------------------------------------------

#[test]
fn download_builds_a_database_ready_for_blastn() {
    let dir = tempfile::tempdir().unwrap();
    remote(dir.path());
    let out = dir.path().join("refdb");

    download(dir.path(), "download", &[])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "BLAST database:     refdb/16S_ribosomal_RNA/16S_ribosomal_RNA",
        ))
        .stdout(predicate::str::contains(
            "Taxonomy database:  refdb/16S_ribosomal_RNA.blutils.json",
        ))
        .stdout(predicate::str::contains(
            "blu blastn run-with-consensus query.fna \\\n      -d refdb/16S_ribosomal_RNA/16S_ribosomal_RNA \\\n      -t refdb/16S_ribosomal_RNA.blutils.json \\\n      --taxon bacteria \\\n      --strategy cautious \\\n      --blast-out-file blast.out \\\n      --blutils-out-file result",
        ));

    assert!(out
        .join("16S_ribosomal_RNA/16S_ribosomal_RNA.nsq")
        .is_file());
    assert!(out.join("new_taxdump/names.dmp").is_file());
    assert!(out.join("archives/16S_ribosomal_RNA.tar.gz").is_file());
    assert!(out.join("archives/new_taxdump.tar.gz").is_file());

    let taxonomies: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(out.join("16S_ribosomal_RNA.blutils.json"))
            .unwrap(),
    )
    .unwrap();
    let units = taxonomies["taxonomies"].as_array().unwrap();
    assert_eq!(units.len(), 1);
    assert_eq!(units[0]["taxid"], 1423);
    assert_eq!(units[0]["accessions"].as_array().unwrap().len(), 2);

    let manifest: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(out.join("ncbi-16s.manifest.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(manifest["lastUpdated"], "2026-12-10T00:00:00");
    assert_eq!(
        manifest["taxonomyFilePath"],
        "refdb/16S_ribosomal_RNA.blutils.json"
    );
}

#[test]
fn download_skip_build_works_without_blast_and_suggests_the_build_command() {
    let dir = tempfile::tempdir().unwrap();
    remote(dir.path());
    let out = dir.path().join("refdb");

    download(dir.path(), "download_no_blast", &["--skip-build"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Taxonomy database:").not())
        .stdout(predicate::str::contains(
            "blu build-db blu refdb/16S_ribosomal_RNA/16S_ribosomal_RNA refdb/new_taxdump refdb/16S_ribosomal_RNA.json",
        ));

    assert!(out
        .join("16S_ribosomal_RNA/16S_ribosomal_RNA.nsq")
        .is_file());
    assert!(out.join("new_taxdump/nodes.dmp").is_file());
    assert!(!out.join("16S_ribosomal_RNA.blutils.json").exists());
}

#[test]
fn download_after_skip_build_builds_without_downloading_again() {
    let dir = tempfile::tempdir().unwrap();
    let remote = remote(dir.path());

    download(dir.path(), "download", &["--skip-build"])
        .assert()
        .success();

    // The archives are gone from the remote: only the checksums can be read.
    fs::remove_file(remote.join("16S_ribosomal_RNA.tar.gz")).unwrap();
    fs::remove_file(remote.join("new_taxdump.tar.gz")).unwrap();

    download(dir.path(), "download", &[]).assert().success();

    assert!(dir
        .path()
        .join("refdb/16S_ribosomal_RNA.blutils.json")
        .is_file());
}

#[test]
fn download_without_blast_fails_before_downloading() {
    let dir = tempfile::tempdir().unwrap();
    remote(dir.path());

    download(dir.path(), "download_no_blast", &[])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("panicked").not())
        .stderr(predicate::str::contains(MISSING_DEPENDENCIES));

    assert!(!dir.path().join("refdb").exists());
}

#[test]
fn download_without_curl_and_tar_fails_before_downloading() {
    let dir = tempfile::tempdir().unwrap();
    remote(dir.path());

    // The `all` scenario has BLAST+ but neither `curl` nor `tar`.
    download(dir.path(), "all", &["--skip-build"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("panicked").not())
        .stderr(predicate::str::contains(MISSING_DEPENDENCIES));

    assert!(!dir.path().join("refdb").exists());
}

#[test]
fn download_unknown_id_fails_listing_the_available_ids() {
    let dir = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();

    blu(dir.path())
        .env("PATH", empty.path())
        .args(["build-db", "download", "silva-138", "-o", "refdb"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("panicked").not())
        .stderr(predicate::str::contains(
            r#"Unknown reference database "silva-138""#,
        ))
        .stderr(predicate::str::contains("ncbi-its-fungi"));

    assert!(!dir.path().join("refdb").exists());
}

#[test]
fn download_corrupted_archive_fails_and_leaves_no_archive() {
    let dir = tempfile::tempdir().unwrap();
    let remote = remote(dir.path());
    fs::write(remote.join("16S_ribosomal_RNA.tar.gz"), "corrupted").unwrap();

    download(dir.path(), "download", &[])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("panicked").not())
        .stderr(predicate::str::contains("MD5 mismatch"));

    let archives = dir.path().join("refdb/archives");
    assert_eq!(fs::read_dir(archives).unwrap().count(), 0);
}

#[test]
fn download_invalid_replace_rank_fails_with_the_expected_format() {
    let dir = tempfile::tempdir().unwrap();
    remote(dir.path());

    download(dir.path(), "download", &["-r", "clade"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("Invalid replace rank option"));
}
