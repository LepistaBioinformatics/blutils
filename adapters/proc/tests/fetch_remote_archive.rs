//! `FetchRemoteArchiveProcRepository` driven with the real `curl` and `tar`
//! of the host over `file://` URLs, so no network is needed.
#![cfg(unix)]

use blul_core::domain::entities::fetch_remote_archive::FetchRemoteArchive;
use blul_proc::fetch_remote_archive::FetchRemoteArchiveProcRepository;
use std::{fs, path::Path, process::Command};

fn file_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

/// Packs `<dir>/payload/hello.txt` into `<dir>/payload.tar.gz`.
fn archive(dir: &Path) -> std::path::PathBuf {
    let payload = dir.join("payload");
    fs::create_dir(&payload).unwrap();
    fs::write(payload.join("hello.txt"), "hello").unwrap();

    let archive = dir.join("payload.tar.gz");
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&payload)
        .arg("hello.txt")
        .status()
        .unwrap();
    assert!(status.success());

    archive
}

#[test]
fn fetch_text_existing_file_returns_its_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("archive.md5");
    fs::write(&path, "abc  archive.tar.gz\n").unwrap();

    let content = FetchRemoteArchiveProcRepository {}
        .fetch_text(&file_url(&path))
        .unwrap();

    assert_eq!(content, "abc  archive.tar.gz\n");
}

#[test]
fn fetch_text_missing_file_returns_err_naming_the_url() {
    let dir = tempfile::tempdir().unwrap();
    let url = file_url(&dir.path().join("missing"));

    let err = FetchRemoteArchiveProcRepository {}
        .fetch_text(&url)
        .unwrap_err()
        .to_string();

    assert!(err.contains(&format!("Could not fetch {url}")), "{err}");
}

#[test]
fn download_existing_file_writes_the_destination() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.bin");
    let destination = dir.path().join("destination.bin");
    fs::write(&source, [0u8, 1, 2, 255]).unwrap();

    FetchRemoteArchiveProcRepository {}
        .download(&file_url(&source), &destination)
        .unwrap();

    assert_eq!(fs::read(destination).unwrap(), [0u8, 1, 2, 255]);
}

#[test]
fn download_missing_file_returns_err_naming_the_url() {
    let dir = tempfile::tempdir().unwrap();
    let url = file_url(&dir.path().join("missing"));

    let err = FetchRemoteArchiveProcRepository {}
        .download(&url, &dir.path().join("destination"))
        .unwrap_err()
        .to_string();

    assert!(err.contains(&format!("Could not download {url}")), "{err}");
}

#[test]
fn extract_tar_gz_unpacks_into_the_destination() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive(dir.path());
    let destination = dir.path().join("out");
    fs::create_dir(&destination).unwrap();

    FetchRemoteArchiveProcRepository {}
        .extract(&archive, &destination)
        .unwrap();

    assert_eq!(
        fs::read_to_string(destination.join("hello.txt")).unwrap(),
        "hello"
    );
}

#[test]
fn extract_invalid_archive_returns_err_naming_the_archive() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("broken.tar.gz");
    fs::write(&archive, "not an archive").unwrap();

    let err = FetchRemoteArchiveProcRepository {}
        .extract(&archive, dir.path())
        .unwrap_err()
        .to_string();

    assert!(err.contains("Could not extract"), "{err}");
    assert!(err.contains("broken.tar.gz"), "{err}");
}
