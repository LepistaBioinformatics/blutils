use clap::{ArgAction, Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
pub(crate) struct Arguments {
    #[clap(subcommand)]
    pub build: Commands,
}

#[derive(Parser, Debug)]
pub(crate) enum Commands {
    /// Build the Blutils database.
    Blu(BuildBlutilsDatabaseArguments),

    /// Build QIIME database from the Blutils database.
    Qiime2(BuildQiimeDatabaseArguments),

    /// Build Kraken2 database from the Blutils database.
    Kraken2(BuildKraken2DatabaseArguments),

    /// List the reference databases available for download.
    List(ListReferenceDatabasesArguments),

    /// Download a reference database and build its Blutils database.
    Download(DownloadReferenceDatabaseArguments),
}

#[derive(Parser, Debug)]
pub(crate) struct BuildBlutilsDatabaseArguments {
    /// The path to the blast database
    ///
    /// The path to the blast database that will be used to build the consensus
    /// taxonomy. The blast database should be a nucleotide database. The
    /// database should be created using the makeblastdb command from the blast
    /// package.
    ///
    pub(super) blast_database_path: String,

    /// The path to the taxdump directory
    ///
    /// The path to the taxdump directory that contains the NCBI taxonomy
    /// database. The taxdump directory should be downloaded from the NCBI
    /// taxonomy database. The taxdump should be downloaded from the NCBI and
    /// uncompressed.
    ///
    pub(super) taxdump_directory_path: PathBuf,

    /// The path where the output file will be saved
    ///
    /// The output file is a JSON file that contains the taxonomies database.
    pub(super) output_file_path: PathBuf,

    /// Drop non Linnaean taxonomies
    ///
    /// If this option is set, the non Linnaean taxonomies will be dropped from
    /// the taxonomy building process. The non Linnaean taxonomies are the ones
    /// that are not part of the Linnaean taxonomy system. The default value is
    /// false.
    ///
    #[arg(short, long, action=ArgAction::SetTrue)]
    pub(super) drop_non_linnaean_taxonomies: Option<bool>,

    /// Specify taxids to be skipped
    /// Example: --skip-taxid 131567
    ///
    /// The specified taxid will be skipped in the taxonomy building process. It
    /// should be used to skip multiple taxids.
    /// Example: --skip-taxid 131567 --skip-taxid 2
    ///
    #[arg(short, long)]
    pub(super) skip_taxid: Option<Vec<u64>>,

    /// Replace a rank by another
    /// Example: --replace-rank 'clade=cl'. Taxdumps released before 2025
    /// name the bacterial domain `superkingdom`; use
    /// --replace-rank 'superkingdom=d' with them. Current taxdumps already use
    /// `domain`.
    ///
    /// Multiple ranks can be replaced by using the option multiple times.
    /// Example: --replace-rank 'superkingdom=d' --replace-rank 'clade=cl'
    ///
    #[arg(short, long)]
    pub(super) replace_rank: Option<Vec<String>>,
}

#[derive(Parser, Debug)]
pub(crate) struct BuildQiimeDatabaseArguments {
    /// The path to the blutils taxonomy database
    pub(super) taxonomies_database_path: PathBuf,

    /// The path to the QIIME output taxonomies file
    pub(super) output_taxonomies_file: PathBuf,

    /// The path to the blast database
    pub(super) blast_database_path: PathBuf,

    /// The path to the QIIME output sequences file
    pub(super) output_sequences_file: PathBuf,

    /// Use taxid instead of taxonomy
    ///
    /// If true, the consensus will be based on the taxid instead of the
    /// taxonomy itself.
    #[arg(short, long, default_value = "false")]
    pub(super) use_taxid: bool,
}

#[derive(Parser, Debug)]
pub(crate) struct BuildKraken2DatabaseArguments {
    /// The path to the blast database
    pub(super) blast_database_path: PathBuf,

    /// The path to the QIIME output taxonomies file
    #[arg(short, long)]
    pub(super) output_directory: PathBuf,
}

#[derive(Clone, Debug, ValueEnum)]
pub(crate) enum ListFormat {
    /// Aligned text table
    Table,

    /// JSON document
    Json,
}

#[derive(Parser, Debug)]
pub(crate) struct ListReferenceDatabasesArguments {
    /// Keep only the databases of this marker
    /// Example: --marker ITS
    ///
    /// The comparison is case-insensitive.
    #[arg(short, long)]
    pub(super) marker: Option<String>,

    /// Read the current figures from the provider
    ///
    /// Adds the number of sequences, the download size and the last update
    /// date of each database. Requires network access and `curl`.
    #[arg(short, long, default_value = "false")]
    pub(super) remote: bool,

    /// The output format
    #[arg(long, default_value = "table")]
    pub(super) format: ListFormat,
}

#[derive(Parser, Debug)]
pub(crate) struct DownloadReferenceDatabaseArguments {
    /// The id of the database
    ///
    /// Use `blu build-db list` to see the available ids.
    pub(super) id: String,

    /// The directory where the database will be saved
    ///
    /// Receives the downloaded archives, the BLAST database, the NCBI taxdump,
    /// the Blutils taxonomy database and a manifest of what was downloaded.
    #[arg(short, long)]
    pub(super) output_directory: PathBuf,

    /// Download, extract and build again
    ///
    /// By default the archives that already match the provider checksum are
    /// not downloaded again and the steps whose outputs exist are skipped.
    #[arg(short, long, default_value = "false")]
    pub(super) force: bool,

    /// Do not build the Blutils taxonomy database
    ///
    /// Stops after downloading and extracting. NCBI BLAST+ is not required.
    #[arg(long, default_value = "false")]
    pub(super) skip_build: bool,

    /// Drop non Linnaean taxonomies (see `blu build-db blu`)
    #[arg(short, long, action=ArgAction::SetTrue)]
    pub(super) drop_non_linnaean_taxonomies: Option<bool>,

    /// Specify taxids to be skipped (see `blu build-db blu`)
    /// Example: --skip-taxid 131567
    #[arg(short, long)]
    pub(super) skip_taxid: Option<Vec<u64>>,

    /// Replace a rank by another (see `blu build-db blu`)
    /// Example: --replace-rank 'clade=cl'
    #[arg(short, long)]
    pub(super) replace_rank: Option<Vec<String>>,
}
