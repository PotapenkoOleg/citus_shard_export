use clap::{Parser, value_parser};

#[derive(Parser, Debug)]
#[command(
    author = "Oleg Potapenko",
    version,
    about = "CLI tool for exporting Citus shard information as SQL script"
)]
pub struct Cli {
    #[arg(
        long,
        short = 'f',
        default_value = "citus_shard_export.toml",
        help = "Configuration file name"
    )]
    pub config_file: String,

    #[arg(
        long,
        short,
        help = "Output file name in current directory",
        default_value = "citus_shards.sql"
    )]
    pub output_file: String,

    #[arg(
        long,
        short,
        default_value = "30",
        value_parser = value_parser!(u64).range(1..=1200),
        help = "Timeout in seconds from 1 to 1200"
    )]
    pub timeout_in_seconds: u64,
}
