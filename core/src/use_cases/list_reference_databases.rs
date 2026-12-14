use crate::domain::{
    dtos::reference_database::{ReferenceDatabase, ReferenceDatabaseCatalog},
    entities::fetch_remote_archive::FetchRemoteArchive,
};

use mycelium_base::utils::errors::{execution_err, MappedErrors};
use serde::{Deserialize, Serialize};
use tracing::warn;

/// Figures published by the provider next to the database archive.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteMetadata {
    pub sequences: Option<u64>,
    pub compressed_bytes: Option<u64>,
    pub last_updated: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceDatabaseListing {
    #[serde(flatten)]
    pub database: ReferenceDatabase,

    /// `None` when the provider metadata was not requested or not readable.
    pub remote: Option<RemoteMetadata>,
}

/// List the reference databases of the catalog
///
/// `marker` keeps only the databases of that marker (case-insensitive). When a
/// `fetcher` is given, each entry is completed with the provider metadata.
#[tracing::instrument(name = "List reference databases", skip(fetcher))]
pub fn list_reference_databases(
    marker: Option<&str>,
    fetcher: Option<&dyn FetchRemoteArchive>,
) -> Result<Vec<ReferenceDatabaseListing>, MappedErrors> {
    let catalog = ReferenceDatabaseCatalog::load()?;

    Ok(catalog
        .databases
        .into_iter()
        .filter(|database| {
            marker.is_none_or(|marker| {
                database.marker.eq_ignore_ascii_case(marker.trim())
            })
        })
        .map(|database| {
            let remote =
                fetcher.and_then(|fetcher| {
                    match fetch_remote_metadata(fetcher, &database.metadata_url)
                    {
                        Ok(metadata) => Some(metadata),
                        Err(err) => {
                            warn!(
                                "Could not read the metadata of {}: {err}",
                                database.id
                            );
                            None
                        }
                    }
                });

            ReferenceDatabaseListing { database, remote }
        })
        .collect())
}

pub(crate) fn fetch_remote_metadata(
    fetcher: &dyn FetchRemoteArchive,
    metadata_url: &str,
) -> Result<RemoteMetadata, MappedErrors> {
    let content = fetcher.fetch_text(metadata_url)?;

    let metadata: serde_json::Value =
        serde_json::from_str(&content).map_err(|err| {
            execution_err(format!("Invalid metadata at {metadata_url}: {err}"))
        })?;

    Ok(RemoteMetadata {
        sequences: metadata["number-of-sequences"].as_u64(),
        compressed_bytes: metadata["bytes-total-compressed"].as_u64(),
        last_updated: metadata["last-updated"].as_str().map(str::to_string),
    })
}
