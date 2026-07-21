use tokio::net::TcpListener;
use tracing::info;
use anyhow::{Context, Result};
use laravel_passport_introspection::app::setup_logging;

use slots::{
    app::create_app,
    config::Config,
    database::Database,
};

#[tokio::main]
async fn main() -> Result<()> {
    setup_logging(module_path!())?;

    let config = Config::from_env().map_err(|e| anyhow::anyhow!("Configuration error: {}", e))?;

    let db = Database::new(
        &config.database_url, config.database_min_connections, config.database_max_connections,
    ).await?;
    let app = create_app(config.clone(), db).await;

    let port = config.server_port;
    let host = config.server_host;
    let listener = TcpListener::bind(format!("{}:{}", host, port))
        .await
        .with_context(|| format!("Failed to bind {}:{}", host, port))?;

    info!("Slots service listening on {}:{}", host, port);
    axum::serve(listener, app).await?;

    Ok(())
}
