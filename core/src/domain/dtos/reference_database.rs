use mycelium_base::utils::errors::{
    execution_err, invalid_arg_err, MappedErrors,
};
use serde::{Deserialize, Serialize};

/// The catalog of downloadable reference databases. The same file is copied
/// to the viewer (`blutils-ui/src/constants/reference-databases.json`).
const CATALOG: &str = include_str!("../../../assets/reference-databases.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Provider {
    Ncbi,
}

/// The taxonomy dump every database of the catalog is built against.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxonomySource {
    pub provider: Provider,
    pub name: String,
    pub archive_url: String,
    pub md5_url: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceDatabase {
    pub id: String,
    pub provider: Provider,
    pub marker: String,
    pub group: String,
    pub description: String,

    /// The name of the BLAST database inside the archive.
    pub blast_database_name: String,

    /// The suggested `--taxon` value for `blu blastn`.
    pub taxon: String,
    pub archive_url: String,
    pub md5_url: String,
    pub metadata_url: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceDatabaseCatalog {
    pub version: u32,
    pub taxonomy: TaxonomySource,
    pub databases: Vec<ReferenceDatabase>,
}

impl ReferenceDatabaseCatalog {
    /// Loads the catalog embedded in the binary.
    pub fn load() -> Result<Self, MappedErrors> {
        serde_json::from_str(CATALOG).map_err(|err| {
            execution_err(format!("Invalid reference database catalog: {err}"))
        })
    }

    pub fn find(&self, id: &str) -> Result<&ReferenceDatabase, MappedErrors> {
        self.databases
            .iter()
            .find(|database| database.id == id)
            .ok_or_else(|| {
                invalid_arg_err(format!(
                    "Unknown reference database {id:?}. Available: {}",
                    self.databases
                        .iter()
                        .map(|database| database.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::dtos::taxon::Taxon;
    use std::{collections::HashSet, str::FromStr};

    #[test]
    fn load_embedded_catalog_returns_the_eight_ncbi_databases() {
        let catalog = ReferenceDatabaseCatalog::load().unwrap();

        assert_eq!(catalog.version, 1);
        assert_eq!(catalog.databases.len(), 8);
        assert_eq!(catalog.taxonomy.name, "new_taxdump");
        assert!(catalog
            .databases
            .iter()
            .all(|database| database.provider == Provider::Ncbi));
    }

    #[test]
    fn load_embedded_catalog_ids_are_unique_and_provider_prefixed() {
        let catalog = ReferenceDatabaseCatalog::load().unwrap();
        let ids: HashSet<&str> = catalog
            .databases
            .iter()
            .map(|database| database.id.as_str())
            .collect();

        assert_eq!(ids.len(), catalog.databases.len());
        assert!(ids.iter().all(|id| id.starts_with("ncbi-")));
    }

    #[test]
    fn load_embedded_catalog_every_taxon_is_a_valid_taxon_argument() {
        let catalog = ReferenceDatabaseCatalog::load().unwrap();

        for database in catalog.databases {
            assert!(
                Taxon::from_str(&database.taxon).is_ok(),
                "{}: {}",
                database.id,
                database.taxon
            );
        }
    }

    #[test]
    fn load_embedded_catalog_urls_are_https_and_named_after_the_database() {
        let catalog = ReferenceDatabaseCatalog::load().unwrap();

        for database in catalog.databases {
            let name = &database.blast_database_name;

            assert!(database.archive_url.starts_with("https://"));
            assert!(database.archive_url.ends_with(&format!("/{name}.tar.gz")));
            assert_eq!(
                database.md5_url,
                format!("{}.md5", database.archive_url)
            );
            assert!(database
                .metadata_url
                .ends_with(&format!("/{name}-nucl-metadata.json")));
        }
    }

    #[test]
    fn load_embedded_catalog_serializes_back_to_the_same_document() {
        // The viewer consumes the file itself, so the Rust types must not
        // drop or rename any of its fields.
        let catalog = ReferenceDatabaseCatalog::load().unwrap();

        assert_eq!(
            serde_json::to_value(&catalog).unwrap(),
            serde_json::from_str::<serde_json::Value>(CATALOG).unwrap()
        );
    }

    #[test]
    fn find_known_id_returns_the_database() {
        let catalog = ReferenceDatabaseCatalog::load().unwrap();

        assert_eq!(
            catalog.find("ncbi-16s").unwrap().blast_database_name,
            "16S_ribosomal_RNA"
        );
    }

    #[test]
    fn find_unknown_id_lists_the_available_ids() {
        let catalog = ReferenceDatabaseCatalog::load().unwrap();
        let message = catalog.find("silva-138").unwrap_err().to_string();

        assert!(message.contains(r#"Unknown reference database "silva-138""#));
        assert!(message.contains("ncbi-16s"), "{message}");
        assert!(message.contains("ncbi-its-fungi"), "{message}");
    }
}
