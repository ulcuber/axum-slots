use std::env;

use dotenvy::dotenv;
use serde::Deserialize;
use anyhow::{Context, Result};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database_url: String,
    pub database_min_connections: u32,
    pub database_max_connections: u32,
    pub gateway_secret: String,
    pub server_port: u16,
    pub server_host: String,
    pub client_id: Option<String>,
    pub redis_url: String,
    pub redis_prefix: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenv().context("Failed to load .env")?;

        fn validate_non_empty(value: &str, name: &str) -> Result<String> {
            if value.is_empty() {
                anyhow::bail!("{} must not be empty", name);
            }
            Ok(value.to_string())
        }

        let database_url = env::var("DATABASE_URL")
            .context("DATABASE_URL must be set")?
            .trim()
            .to_string();
        validate_non_empty(&database_url, "DATABASE_URL")?;

        let database_min_connections = env::var("DATABASE_MIN_CONNECTIONS")
            .unwrap_or_else(|_| "10".to_string())
            .parse::<u32>()
            .context("DATABASE_MIN_CONNECTIONS must be a valid integer (1-65535)")?;

        let database_max_connections = env::var("DATABASE_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "100".to_string())
            .parse::<u32>()
            .context("DATABASE_MAX_CONNECTIONS must be a valid integer (1-65535)")?;

        let gateway_secret = env::var("GATEWAY_SECRET")
            .context("GATEWAY_SECRET must be set")?
            .trim()
            .to_string();
        validate_non_empty(&gateway_secret, "GATEWAY_SECRET")?;

        let server_host = env::var("SERVER_HOST")
            .context("SERVER_HOST must be set")?
            .trim()
            .to_string();
        validate_non_empty(&server_host, "SERVER_HOST")?;

        let server_port = env::var("SERVER_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .context("SERVER_PORT must be a valid port number (1-65535)")?;

        let client_id = env::var("CLIENT_ID").ok();

        let redis_url = std::env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://localhost:6379".to_string());

        let redis_prefix = std::env::var("REDIS_PREFIX")
            .unwrap_or_else(|_| "laravel-cache-".to_string());

        Ok(Config {
            database_url,
            database_min_connections,
            database_max_connections,
            gateway_secret,
            server_port,
            server_host,
            client_id,
            redis_url,
            redis_prefix,
        })
    }
}
