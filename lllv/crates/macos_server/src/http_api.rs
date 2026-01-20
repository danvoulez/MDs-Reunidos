/// HTTP/REST API for the dashboard and external integrations

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tracing::info;

use crate::storage::MetricsStorage;

type SharedState = Arc<RwLock<MetricsStorage>>;

#[derive(Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T> ApiResponse<T> {
    fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}

#[derive(Serialize)]
struct AgentInfo {
    agent_id: String,
    hostname: String,
    last_seen: i64,
    is_healthy: bool,
}

#[derive(Serialize)]
struct SystemMetricsSummary {
    cpu_usage: f32,
    memory_used_gb: f64,
    memory_total_gb: f64,
    disk_usage_percent: f32,
    uptime_seconds: i64,
}

pub async fn start_http_server(
    addr: SocketAddr,
    storage: Arc<RwLock<MetricsStorage>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/", get(root_handler))
        .route("/health", get(health_handler))
        .route("/api/agents", get(list_agents_handler))
        .route("/api/agents/:agent_id", get(get_agent_handler))
        .route("/api/agents/:agent_id/metrics", get(get_agent_metrics_handler))
        .route("/api/agents/:agent_id/command", post(execute_command_handler))
        .layer(CorsLayer::permissive())
        .with_state(storage);

    info!("🌐 Starting HTTP API server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "macOS Remote Observability Server",
        "version": env!("CARGO_PKG_VERSION"),
        "status": "running"
    }))
}

async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "healthy": true,
        "timestamp": chrono::Utc::now().timestamp()
    }))
}

async fn list_agents_handler(
    State(storage): State<SharedState>,
) -> Json<ApiResponse<Vec<AgentInfo>>> {
    let storage = storage.read().await;
    let agents = storage.list_agents();

    let agent_infos: Vec<AgentInfo> = agents
        .into_iter()
        .map(|agent| AgentInfo {
            agent_id: agent.agent_id,
            hostname: agent.hostname,
            last_seen: agent.last_seen,
            is_healthy: agent.is_healthy,
        })
        .collect();

    Json(ApiResponse::ok(agent_infos))
}

async fn get_agent_handler(
    State(storage): State<SharedState>,
    Path(agent_id): Path<String>,
) -> Result<Json<ApiResponse<AgentInfo>>, StatusCode> {
    let storage = storage.read().await;

    match storage.get_agent_status(&agent_id) {
        Some(agent) => Ok(Json(ApiResponse::ok(AgentInfo {
            agent_id: agent.agent_id,
            hostname: agent.hostname,
            last_seen: agent.last_seen,
            is_healthy: agent.is_healthy,
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn get_agent_metrics_handler(
    State(storage): State<SharedState>,
    Path(agent_id): Path<String>,
) -> Result<Json<ApiResponse<SystemMetricsSummary>>, StatusCode> {
    let storage = storage.read().await;

    match storage.get_latest_metrics(&agent_id) {
        Some(metrics) => Ok(Json(ApiResponse::ok(SystemMetricsSummary {
            cpu_usage: metrics.cpu_usage,
            memory_used_gb: metrics.memory_used_gb,
            memory_total_gb: metrics.memory_total_gb,
            disk_usage_percent: metrics.disk_usage_percent,
            uptime_seconds: metrics.uptime_seconds,
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[derive(Deserialize)]
struct CommandRequest {
    command: String,
    args: Vec<String>,
}

async fn execute_command_handler(
    State(_storage): State<SharedState>,
    Path(_agent_id): Path<String>,
    Json(_payload): Json<CommandRequest>,
) -> Json<ApiResponse<String>> {
    // TODO: Forward command to agent via gRPC
    Json(ApiResponse::error(
        "Command execution not yet implemented".to_string(),
    ))
}
