use anyhow::Result;
use tokio_postgres::NoTls;

use crate::config_provider::SourceDatabase;
use crate::shared::shared::CitusShardInformation;
use crate::shared::shared::CitusTableType;

pub struct PostgresProvider {
    source_database: SourceDatabase,
}

impl PostgresProvider {
    pub fn new(source_database: &SourceDatabase) -> Self {
        PostgresProvider {
            source_database: source_database.clone(),
        }
    }

    fn get_connection_string(&self) -> String {
        format!(
            "host={} port={} dbname={} user={} password={}",
            self.source_database.get_host_as_ref(),
            self.source_database.get_port_as_ref(),
            self.source_database.get_database_as_ref(),
            self.source_database.get_user_as_ref(),
            self.source_database.get_password_as_ref()
        )
    }

    pub async fn get_shard_information(&self) -> Result<Vec<CitusShardInformation>> {
        let (client, connection) =
            tokio_postgres::connect(&self.get_connection_string(), NoTls).await?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("Postgres Connection Error: {}", e);
            }
        });

        let rows = client
            .query("SELECT table_name::varchar, citus_table_type, distribution_column, colocation_id, shard_count FROM citus_tables;", &[])
            .await?;

        let mut result: Vec<CitusShardInformation> = Vec::new();
        println!(
            "LINE NUMBER : TABLE_NAME : CITUS_TABLE_TYPE : DISTRIBUTION_COLUMN : COLOCATION_ID : SHARD_COUNT"
        );
        for (i, row) in rows.iter().enumerate() {
            let table_name: &str = row.get(0);
            let citus_table_type: &str = row.get(1);
            let distribution_column: &str = row.get(2);
            let colocation_id: i32 = row.get(3);
            let shard_count: i64 = row.get(4);

            result.push(CitusShardInformation::new(
                table_name.to_string(),
                match citus_table_type {
                    "distributed" => CitusTableType::Distributed,
                    "reference" => CitusTableType::Reference,
                    _ => {
                        eprintln!("Unknown Citus table type: {}", citus_table_type);
                        continue;
                    }
                },
                distribution_column.to_string(),
                colocation_id,
                shard_count,
            ));
            println!(
                "{} : {} : {} : {} : {} : {}",
                i, table_name, citus_table_type, distribution_column, colocation_id, shard_count
            );
        }

        Ok(result)
    }
}
