use sqlx::{mysql::MySqlPoolOptions, Pool, MySql};
use anyhow::Result;

#[derive(Clone)]
pub struct Database {
    pub pool: Pool<MySql>,
}

impl Database {
    pub async fn new(database_url: &str, min_connections: u32, max_connections: u32) -> Result<Self> {
        let pool = MySqlPoolOptions::new()
            .min_connections(min_connections)
            .max_connections(max_connections)
            .connect(database_url)
            .await
            .expect("Failed to connect to MySQL");

        Ok(Self { pool })
    }
}
