use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Unique identifier for this agent
    pub agent_id: String,

    /// Server endpoint to connect to
    pub server_endpoint: String,

    /// Authentication token
    pub auth_token: Option<String>,

    /// Metrics collection interval in seconds
    pub metrics_interval_secs: u64,

    /// Enable screenshot capture
    pub enable_screenshots: bool,

    /// Enable command execution
    pub enable_command_execution: bool,

    /// Whitelist of allowed commands (if empty, all are allowed)
    pub command_whitelist: Vec<String>,

    /// TLS certificate path (optional)
    pub tls_cert_path: Option<PathBuf>,

    /// Log level
    pub log_level: String,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            agent_id: format!("agent-{}", uuid::Uuid::new_v4()),
            server_endpoint: "http://localhost:50051".to_string(),
            auth_token: None,
            metrics_interval_secs: 5,
            enable_screenshots: false,
            enable_command_execution: false,
            command_whitelist: vec![],
            tls_cert_path: None,
            log_level: "info".to_string(),
        }
    }
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// gRPC server bind address
    pub grpc_bind_addr: String,

    /// HTTP/REST API bind address
    pub http_bind_addr: String,

    /// Dashboard web UI bind address
    pub web_bind_addr: String,

    /// Enable authentication
    pub enable_auth: bool,

    /// JWT secret for authentication
    pub jwt_secret: Option<String>,

    /// Database connection string
    pub database_url: Option<String>,

    /// TLS certificate path
    pub tls_cert_path: Option<PathBuf>,

    /// TLS key path
    pub tls_key_path: Option<PathBuf>,

    /// Log level
    pub log_level: String,

    /// Enable Prometheus metrics
    pub enable_prometheus: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            grpc_bind_addr: "0.0.0.0:50051".to_string(),
            http_bind_addr: "0.0.0.0:8080".to_string(),
            web_bind_addr: "0.0.0.0:3000".to_string(),
            enable_auth: true,
            jwt_secret: None,
            database_url: None,
            tls_cert_path: None,
            tls_key_path: None,
            log_level: "info".to_string(),
            enable_prometheus: true,
        }
    }
}
