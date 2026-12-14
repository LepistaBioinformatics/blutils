use blul_core::domain::entities::fetch_remote_archive::FetchRemoteArchive;
use mycelium_base::utils::errors::{execution_err, MappedErrors};
use std::{io::IsTerminal, path::Path};
use subprocess::{Exec, Redirection};

/// Fetches remote files with `curl` and extracts archives with `tar`.
#[derive(Debug)]
pub struct FetchRemoteArchiveProcRepository {}

fn curl() -> Exec {
    Exec::cmd("curl")
        .arg("--fail")
        .arg("--location")
        .arg("--retry")
        .arg("3")
}

impl FetchRemoteArchive for FetchRemoteArchiveProcRepository {
    fn fetch_text(&self, url: &str) -> Result<String, MappedErrors> {
        let response = curl()
            .arg("--silent")
            .arg("--show-error")
            .arg(url)
            .stdout(Redirection::Pipe)
            .stderr(Redirection::Pipe)
            .capture()
            .map_err(|err| {
                execution_err(format!(
                    "Unexpected error detected on execute curl: {err}"
                ))
            })?;

        if !response.success() {
            return execution_err(format!(
                "Could not fetch {url}: {}",
                response.stderr_str().trim()
            ))
            .as_error();
        }

        Ok(response.stdout_str())
    }

    fn download(
        &self,
        url: &str,
        destination: &Path,
    ) -> Result<(), MappedErrors> {
        // `curl` writes to the inherited stderr: a progress bar on a
        // terminal, only its error message otherwise.
        let command = if std::io::stderr().is_terminal() {
            curl().arg("--progress-bar")
        } else {
            curl().arg("--silent").arg("--show-error")
        };

        let status = command
            .arg("--output")
            .arg(destination)
            .arg(url)
            .join()
            .map_err(|err| {
            execution_err(format!(
                "Unexpected error detected on execute curl: {err}"
            ))
        })?;

        if !status.success() {
            return execution_err(format!("Could not download {url}"))
                .as_error();
        }

        Ok(())
    }

    fn extract(
        &self,
        archive: &Path,
        destination: &Path,
    ) -> Result<(), MappedErrors> {
        let response = Exec::cmd("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(destination)
            .stdout(Redirection::Pipe)
            .stderr(Redirection::Pipe)
            .capture()
            .map_err(|err| {
                execution_err(format!(
                    "Unexpected error detected on execute tar: {err}"
                ))
            })?;

        if !response.success() {
            return execution_err(format!(
                "Could not extract {archive:?}: {}",
                response.stderr_str().trim()
            ))
            .as_error();
        }

        Ok(())
    }
}
