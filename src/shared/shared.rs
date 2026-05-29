#[derive(Debug)]
pub enum CitusTableType {
    Distributed,
    Reference,
}

pub struct CitusShardInformation {
    pub table_name: String,
    pub citus_table_type: CitusTableType,
    pub distribution_column: String,
    pub colocation_id: i32,
    pub shard_count: i64,
}

impl CitusShardInformation {
    pub fn new(
        table_name: String,
        citus_table_type: CitusTableType,
        distribution_column: String,
        colocation_id: i32,
        shard_count: i64,
    ) -> Self {
        Self {
            table_name,
            citus_table_type,
            distribution_column,
            colocation_id,
            shard_count,
        }
    }
}
