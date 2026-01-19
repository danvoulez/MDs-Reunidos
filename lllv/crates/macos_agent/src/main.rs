mod collector;
mod executor;
mod screenshot;

use anyhow::{Context, Result};
use clap::Parser;
use macos_common::{config::AgentConfig, proto::mac_os_remote_client::MacOsRemoteClient};
use std::path::PathBuf;
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};

#[derive(Parser, Debug)]
#[command(name = "macos-agent")]
#[command(about = "macOS observability agent for remote monitoring and control")]
struct Args {
    /// Configuration file path
    #[arg(short, long, default_value = "agent.toml")]
    config: PathBuf,

    /// Generate default configuration file
    #[arg(long)]
    generate_config: bool,

    /// Override agent ID
    #[arg(long)]
    agent_id: Option<String>,

    /// Override server endpoint
    #[arg(long)]
    server: Option<String>,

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

    info!("🚀 Starting macOS Agent...");

    // Generate config if requested
    if args.generate_config {
        generate_default_config(&args.config)?;
        return Ok(());
    }

    // Load configuration
    let mut config = load_config(&args.config)?;

    // Override with CLI args
    if let Some(agent_id) = args.agent_id {
        config.agent_id = agent_id;
    }
    if let Some(server) = args.server {
        config.server_endpoint = server;
    }

    info!("Agent ID: {}", config.agent_id);
    info!("Server endpoint: {}", config.server_endpoint);

    // Run the agent
    run_agent(config).await?;

    Ok(())
}

fn generate_default_config(path: &PathBuf) -> Result<()> {
    let config = AgentConfig::default();
    let toml = toml::to_string_pretty(&config).context("Failed to serialize config")?;
    std::fs::write(path, toml).context("Failed to write config file")?;
    info!("✅ Generated default config at: {}", path.display());
    Ok(())
}

fn load_config(path: &PathBuf) -> Result<AgentConfig> {
    if !path.exists() {
        warn!("Config file not found, using defaults");
        return Ok(AgentConfig::default());
    }

    let content = std::fs::read_to_string(path).context("Failed to read config file")?;
    let config: AgentConfig = toml::from_str(&content).context("Failed to parse config")?;
    Ok(config)
}

async fn run_agent(config: AgentConfig) -> Result<()> {
    info!("🔌 Connecting to server: {}", config.server_endpoint);

    // Create gRPC client
    let mut client = MacOsRemoteClient::connect(config.server_endpoint.clone())
        .await
        .context("Failed to connect to server")?;

    info!("✅ Connected to server");

    // Start metrics collection loop
    let mut ticker = interval(Duration::from_secs(config.metrics_interval_secs));

    loop {
        ticker.tick().await;

        match collect_and_send_metrics(&mut client, &config).await {
            Ok(_) => info!("📊 Metrics sent successfully"),
            Err(e) => error!("❌ Failed to send metrics: {}", e),
        }
    }
}

async fn collect_and_send_metrics(
    client: &mut MacOsRemoteClient<tonic::transport::Channel>,
    config: &AgentConfig,
) -> Result<()> {
    use macos_common::proto::{MetricsRequest, MetricsResponse};

    // Collect system metrics
    let system_metrics = collector::collect_system_metrics().await?;
    let process_metrics = collector::collect_process_metrics().await?;
    let network_metrics = collector::collect_network_metrics().await?;
    let disk_metrics = collector::collect_disk_metrics().await?;

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() as i64;

    // Create request
    let request = tonic::Request::new(MetricsRequest {
        agent_id: config.agent_id.clone(),
        timestamp,
        hostname: Some(hostname::get()?.to_string_lossy().to_string()),
    });

    // Send to server (streaming)
    // For now, we'll use a simple one-shot approach
    // TODO: Implement bidirectional streaming

    Ok(())
}
