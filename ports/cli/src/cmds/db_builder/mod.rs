mod commands;

use self::commands::{
    BuildKraken2DatabaseArguments, DownloadReferenceDatabaseArguments,
    ListFormat, ListReferenceDatabasesArguments,
};

use anyhow::{anyhow, bail, Result};
use blul_core::domain::dtos::reference_database::ReferenceDatabaseCatalog;
use blul_core::use_cases::{
    build_kraken_db_from_ncbi_files, build_qiime_db_from_blutils_db,
    build_ref_db_from_ncbi_files, check_download_requirements,
    check_host_requirements, download_reference_database,
    list_reference_databases, DownloadReferenceDatabaseConfig,
    ReferenceDatabaseListing,
};
use blul_proc::fetch_remote_archive::FetchRemoteArchiveProcRepository;
use commands::BuildQiimeDatabaseArguments;
pub(crate) use commands::{Arguments, BuildBlutilsDatabaseArguments, Commands};
use std::collections::HashMap;

pub(crate) fn run_blast_and_build_consensus_cmd(
    args: BuildBlutilsDatabaseArguments,
) -> Result<()> {
    // Execute system checks before running the blast
    check_host_requirements(Some("debug")).map_err(|err| anyhow!("{err}"))?;

    build_ref_db_from_ncbi_files(
        &args.blast_database_path,
        args.taxdump_directory_path,
        args.skip_taxid,
        parse_replace_rank(args.replace_rank)?,
        args.drop_non_linnaean_taxonomies,
        args.output_file_path,
    )
    .map_err(|err| anyhow!("{err}"))
}

pub(crate) fn build_qiime_db_from_blutils_db_cmd(
    args: BuildQiimeDatabaseArguments,
) -> Result<()> {
    // Execute system checks before running the blast
    check_host_requirements(Some("debug")).map_err(|err| anyhow!("{err}"))?;

    build_qiime_db_from_blutils_db(
        &args.taxonomies_database_path,
        args.output_taxonomies_file,
        &args.blast_database_path,
        args.output_sequences_file,
        Some(args.use_taxid),
    )
    .map_err(|err| anyhow!("{err}"))
}

pub(crate) fn build_kraken_db_from_ncbi_files_cmd(
    args: BuildKraken2DatabaseArguments,
) -> Result<()> {
    // Execute system checks before running the blast
    check_host_requirements(Some("debug")).map_err(|err| anyhow!("{err}"))?;

    build_kraken_db_from_ncbi_files(
        &args.blast_database_path,
        args.output_directory,
    )
    .map_err(|err| anyhow!("{err}"))
}

fn parse_replace_rank(
    ranks: Option<Vec<String>>,
) -> Result<Option<HashMap<String, String>>> {
    let Some(ranks) = ranks else {
        return Ok(None);
    };

    let mut replace_rank = HashMap::new();
    for rank in ranks {
        let splitted: Vec<&str> = rank.split("=").collect();
        if splitted.len() != 2 {
            bail!(
                "Invalid replace rank option: {rank:?} (expected `<rank>=<replacement>`)"
            );
        }
        replace_rank.insert(splitted[0].to_owned(), splitted[1].to_owned());
    }

    Ok(Some(replace_rank))
}

pub(crate) fn list_reference_databases_cmd(
    args: ListReferenceDatabasesArguments,
) -> Result<()> {
    let fetcher = FetchRemoteArchiveProcRepository {};

    if args.remote {
        check_download_requirements(Some("debug"))
            .map_err(|err| anyhow!("{err}"))?;
    }

    let listing = list_reference_databases(
        args.marker.as_deref(),
        args.remote.then_some(&fetcher),
    )
    .map_err(|err| anyhow!("{err}"))?;

    match args.format {
        ListFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&listing)?)
        }
        ListFormat::Table => print_listing(&listing, args.remote),
    }

    Ok(())
}

fn print_listing(listing: &[ReferenceDatabaseListing], remote: bool) {
    let mut rows = vec![{
        let mut header = vec!["ID", "MARKER", "GROUP", "TAXON"];
        if remote {
            header.extend(["SEQUENCES", "DOWNLOAD", "UPDATED"]);
        }
        header.push("DESCRIPTION");
        header.into_iter().map(str::to_string).collect::<Vec<_>>()
    }];

    for entry in listing {
        let database = &entry.database;
        let mut row = vec![
            database.id.to_owned(),
            database.marker.to_owned(),
            database.group.to_owned(),
            database.taxon.to_owned(),
        ];

        if remote {
            let figures = entry.remote.to_owned().unwrap_or_default();
            let or_dash =
                |value: Option<String>| value.unwrap_or("-".to_string());

            row.push(or_dash(figures.sequences.map(|n| n.to_string())));
            row.push(or_dash(
                figures.compressed_bytes.map(|bytes| {
                    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
                }),
            ));
            // `2026-12-10T00:00:00` -> `2026-12-10`
            row.push(or_dash(figures.last_updated.map(|date| {
                date.split('T').next().unwrap_or_default().to_string()
            })));
        }

        row.push(database.description.to_owned());
        rows.push(row);
    }

    let columns = rows[0].len();
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            rows.iter().map(|row| row[column].len()).max().unwrap_or(0)
        })
        .collect();

    for row in rows {
        let line = row
            .iter()
            .enumerate()
            .map(|(column, cell)| {
                // The last column is not padded.
                if column == columns - 1 {
                    cell.to_owned()
                } else {
                    format!("{cell:<width$}", width = widths[column])
                }
            })
            .collect::<Vec<_>>()
            .join("  ");

        println!("{line}");
    }
}

pub(crate) fn download_reference_database_cmd(
    args: DownloadReferenceDatabaseArguments,
) -> Result<()> {
    // An unknown id fails here, before the host checks and any download.
    ReferenceDatabaseCatalog::load()
        .and_then(|catalog| catalog.find(&args.id).map(|_| ()))
        .map_err(|err| anyhow!("{err}"))?;

    check_download_requirements(Some("debug"))
        .map_err(|err| anyhow!("{err}"))?;

    if !args.skip_build {
        check_host_requirements(Some("debug"))
            .map_err(|err| anyhow!("{err}"))?;
    }

    let downloaded = download_reference_database(
        DownloadReferenceDatabaseConfig {
            id: args.id,
            output_directory: args.output_directory,
            force: args.force,
            skip_build: args.skip_build,
            ignore_taxids: args.skip_taxid,
            replace_rank: parse_replace_rank(args.replace_rank)?,
            drop_non_linnaean_taxonomies: args.drop_non_linnaean_taxonomies,
        },
        &FetchRemoteArchiveProcRepository {},
    )
    .map_err(|err| anyhow!("{err}"))?;

    let database = downloaded.blast_database_path.display();
    let name = downloaded
        .blast_database_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    let taxdump = downloaded.taxdump_directory_path.display();

    println!("BLAST database:     {database}");
    println!("NCBI taxdump:       {taxdump}");
    if let Some(taxonomy_file) = &downloaded.taxonomy_file_path {
        println!("Taxonomy database:  {}", taxonomy_file.display());
    }
    println!("Manifest:           {}", downloaded.manifest_path.display());
    println!();
    println!("Next step:");

    match &downloaded.taxonomy_file_path {
        // One option per line, joined with the shell line continuation.
        Some(taxonomy_file) => println!(
            "  {}",
            [
                "blu blastn run-with-consensus query.fna".to_string(),
                format!("-d {database}"),
                format!("-t {}", taxonomy_file.display()),
                format!("--taxon {}", downloaded.taxon),
                "--strategy cautious".to_string(),
                "--blast-out-file blast.out".to_string(),
                "--blutils-out-file result".to_string(),
            ]
            .join(" \\\n      "),
        ),
        // The build writes `<stem>.blutils.json` next to the given path.
        None => println!(
            "  blu build-db blu {database} {taxdump} {}",
            downloaded
                .taxdump_directory_path
                .with_file_name(format!("{name}.json"))
                .display(),
        ),
    }

    Ok(())
}
