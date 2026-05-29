use crate::clap_parser::clap_parser::Cli;
use crate::config_provider::{Config, ConfigProvider};
use crate::helpers::{print_banner, print_separator};
use crate::postgres_provider::postgres_provider::PostgresProvider;
use crate::settings::settings::Settings;
use crate::shared::shared::CitusTableType;
use clap::Parser;
use colored::Colorize;
use std::process;
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

pub mod clap_parser;
pub mod config_provider;
mod helpers;
mod postgres_provider;
pub mod settings;
pub mod shared;
mod version;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let cli = Cli::parse();
    print_separator();
    print_banner();
    print_separator();
    // region Command Line Args
    let settings = Arc::new(Settings::from_args(&cli));
    println!("{}", settings);
    // endregion
    print_separator();
    // region Config File
    println!("Loading Config File: <{}> ", &cli.config_file);
    let config_provider = ConfigProvider::new(&cli.config_file);
    let file_load_result = config_provider.read_config().await;
    if file_load_result.is_err() {
        eprintln!("{}", file_load_result.err().unwrap().to_string().red());
        process::exit(1);
    }
    let config = file_load_result.ok().unwrap();
    println!("{}", "DONE Loading Config File".green());
    // endregion
    print_separator();
    // region Processing
    println!("{}", "Exporting Citus Shard Information".green());
    let export_result = export_shard_information(settings, config).await;
    if export_result.is_err() {
        eprintln!("{}", export_result.err().unwrap().to_string().red());
        process::exit(1);
    }
    println!("{}", "DONE Exporting Citus Shard Information".green());
    // endregion
    print_separator();
}
async fn export_shard_information(
    settings: Arc<Settings>,
    config: Config,
) -> tokio::io::Result<()> {
    let postgres_provider = PostgresProvider::new(&config.get_source_database_as_ref());
    let shard_information = postgres_provider.get_shard_information().await;
    if shard_information.is_err() {
        eprintln!("{}", shard_information.err().unwrap().to_string().red());
        process::exit(1);
    }
    let mut file = File::create(settings.get_output_file_as_ref()).await?;
    for shard in shard_information.unwrap() {
        let output_lines = match shard.citus_table_type {
            CitusTableType::Distributed => {
                format!(
                    "-- TABLE {} <-> SHARDS: {} <-> COLLOCATION ID:{}\n\
                    SELECT create_distributed_table('{}', '{}');\n\
                    SELECT truncate_local_data_after_distributing_table('{}');\n",
                    shard.table_name,
                    shard.shard_count,
                    shard.colocation_id,
                    shard.table_name,
                    shard.distribution_column,
                    shard.table_name
                )
            }
            CitusTableType::Reference => {
                format!(
                    "-- TABLE: {}\nSELECT create_reference_table({});\n",
                    shard.table_name, shard.table_name
                )
            }
        };
        file.write_all(output_lines.as_bytes()).await?;
    }
    Ok(())
}
