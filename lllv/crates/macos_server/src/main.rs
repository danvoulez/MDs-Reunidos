mod grpc_server;
mod http_api;
mod storage;
mod auth;

use anyhow::{Context, Result};
use clap::Parser;
use macos_common::config::ServerConfig;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

#[derive(Parser, Debug)]
#[command(name = "macos-server")]
#[command(about = "Central server for macOS remote observability and control")]
struct Args {
    /// Configuration file path
    #[arg(short, long, default_value = "server.toml")]
    config: PathBuf,

    /// Generate default configuration file
    #[arg(long)]
    generate_config: bool,

    /// Verbose logging
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize tracing
    let log_level = if args.verbose { "debug" } else { "info" };
    tracing_subscriber::fmt()
        .with_env_filter(log_level)
        .with_target(false)
        .init();

    info!("🚀 Starting macOS Server...");

    // Generate config if requested
    if args.generate_config {
        generate_default_config(&args.config)?;
        return Ok(());
    }

    // Load configuration
    let config = load_config(&args.config)?;

    info!("gRPC server will listen on: {}", config.grpc_bind_addr);
    info!("HTTP API will listen on: {}", config.http_bind_addr);
    info!("Web dashboard will be served on: {}", config.web_bind_addr);

    // Initialize storage
    let storage = Arc::new(RwLock::new(storage::MetricsStorage::new()));

    // Run servers
    run_server(config, storage).await?;

    Ok(())
}

fn generate_default_config(path: &PathBuf) -> Result<()> {
    let config = ServerConfig::default();
    let toml = toml::to_string_pretty(&config).context("Failed to serialize config")?;
    std::fs::write(path, toml).context("Failed to write config file")?;
    info!("✅ Generated default config at: {}", path.display());
    Ok(())
}

fn load_config(path: &PathBuf) -> Result<ServerConfig> {
    if !path.exists() {
        warn!("Config file not found, using defaults");
        return Ok(ServerConfig::default());
    }

    let content = std::fs::read_to_string(path).context("Failed to read config file")?;
    let config: ServerConfig = toml::from_str(&content).context("Failed to parse config")?;
    Ok(config)
}

async fn run_server(
    config: ServerConfig,
    storage: Arc<RwLock<storage::MetricsStorage>>,
) -> Result<()> {
    // Start gRPC server
    let grpc_addr = config.grpc_bind_addr.parse()?;
    let grpc_storage = Arc::clone(&storage);
    let grpc_handle = tokio::spawn(async move {
        grpc_server::start_grpc_server(grpc_addr, grpc_storage)
            .await
            .expect("gRPC server failed");
    });

    // Start HTTP API server
    let http_addr = config.http_bind_addr.parse()?;
    let http_storage = Arc::clone(&storage);
    let http_handle = tokio::spawn(async move {
        http_api::start_http_server(http_addr, http_storage)
            .await
            .expect("HTTP server failed");
    });

    info!("✅ All servers started successfully");

    // Wait for both servers
    tokio::try_join!(grpc_handle, http_handle)?;

    Ok(())
}
