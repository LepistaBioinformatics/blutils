use mycelium_base::utils::errors::MappedErrors;
use std::{fmt::Debug, path::Path};

/// Access to the remote files of a reference database provider.
pub trait FetchRemoteArchive: Sync + Send + Debug {
    /// Returns the content of a small remote text file.
    fn fetch_text(&self, url: &str) -> Result<String, MappedErrors>;

    /// Downloads a remote file to `destination`.
    fn download(
        &self,
        url: &str,
        destination: &Path,
    ) -> Result<(), MappedErrors>;

    /// Extracts a `.tar.gz` archive into the existing `destination` directory.
    fn extract(
        &self,
        archive: &Path,
        destination: &Path,
    ) -> Result<(), MappedErrors>;
}
