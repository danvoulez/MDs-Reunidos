/// gRPC server implementation for macOS remote observability

use macos_common::proto::{
    mac_os_remote_server::{MacOsRemote, MacOsRemoteServer},
    CommandRequest, CommandResponse, LogEntry, LogStreamRequest, MetricsRequest,
    MetricsResponse, ProcessManagementRequest, ProcessManagementResponse, ScreenCaptureRequest,
    ScreenCaptureResponse, StatusRequest, StatusResponse,
};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio_stream::{Stream, StreamExt};
use tonic::{transport::Server, Request, Response, Status};
use tracing::{debug, error, info};

use crate::storage::MetricsStorage;

pub struct MacOSRemoteService {
    storage: Arc<RwLock<MetricsStorage>>,
}

impl MacOSRemoteService {
    pub fn new(storage: Arc<RwLock<MetricsStorage>>) -> Self {
        Self { storage }
    }
}

#[tonic::async_trait]
impl MacOsRemote for MacOSRemoteService {
    type StreamMetricsStream =
        Pin<Box<dyn Stream<Item = Result<MetricsResponse, Status>> + Send>>;
    type StreamLogsStream = Pin<Box<dyn Stream<Item = Result<LogEntry, Status>> + Send>>;

    async fn stream_metrics(
        &self,
        request: Request<tonic::Streaming<MetricsRequest>>,
    ) -> Result<Response<Self::StreamMetricsStream>, Status> {
        let mut stream = request.into_inner();
        let storage = Arc::clone(&self.storage);

        let output_stream = async_stream::stream! {
            while let Some(result) = stream.next().await {
                match result {
                    Ok(metrics_req) => {
                        debug!(
                            "📊 Received metrics from agent: {}",
                            metrics_req.agent_id
                        );

                        // Store metrics (for now, just acknowledge)
                        // TODO: Actually store in database

                        // Send acknowledgment
                        yield Ok(MetricsResponse {
                            timestamp: chrono::Utc::now().timestamp(),
                            system: None,
                            processes: vec![],
                            network: None,
                            disk: None,
                        });
                    }
                    Err(e) => {
                        error!("❌ Error receiving metrics: {}", e);
                        yield Err(Status::internal(format!("Stream error: {}", e)));
                        break;
                    }
                }
            }
        };

        Ok(Response::new(Box::pin(output_stream)))
    }

    async fn execute_command(
        &self,
        request: Request<CommandRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let req = request.into_inner();
        info!("▶️  Execute command request: {}", req.command);

        // For now, return a dummy response
        // The actual execution happens on the agent side
        Ok(Response::new(CommandResponse {
            exit_code: 0,
            stdout: "Command queued for execution".to_string(),
            stderr: String::new(),
            duration_ms: 0,
            timed_out: false,
            error: None,
        }))
    }

    async fn capture_screen(
        &self,
        request: Request<ScreenCaptureRequest>,
    ) -> Result<Response<ScreenCaptureResponse>, Status> {
        let req = request.into_inner();
        info!("📸 Screen capture request for display {}", req.display_index);

        // This would be forwarded to the agent
        // For now, return an error
        Err(Status::unimplemented("Screen capture not yet implemented on server"))
    }

    async fn stream_logs(
        &self,
        request: Request<LogStreamRequest>,
    ) -> Result<Response<Self::StreamLogsStream>, Status> {
        let req = request.into_inner();
        info!("📋 Log stream request: subsystems={:?}", req.subsystems);

        // Create a dummy stream for now
        let output_stream = async_stream::stream! {
            // This would forward logs from the agent
            // For now, just close the stream
            yield Err(Status::unimplemented("Log streaming not yet implemented"));
        };

        Ok(Response::new(Box::pin(output_stream)))
    }

    async fn get_system_status(
        &self,
        request: Request<StatusRequest>,
    ) -> Result<Response<StatusResponse>, Status> {
        let req = request.into_inner();
        info!("🔍 Status request for agent: {}", req.agent_id);

        // Get status from storage
        let storage = self.storage.read().await;
        let status = storage.get_agent_status(&req.agent_id);

        match status {
            Some(status) => Ok(Response::new(StatusResponse {
                agent_id: status.agent_id,
                hostname: status.hostname,
                os_version: String::new(),
                uptime_seconds: 0,
                is_healthy: status.is_healthy,
                last_check_timestamp: status.last_seen,
                current_metrics: None,
            })),
            None => Err(Status::not_found(format!(
                "Agent {} not found",
                req.agent_id
            ))),
        }
    }

    async fn manage_process(
        &self,
        request: Request<ProcessManagementRequest>,
    ) -> Result<Response<ProcessManagementResponse>, Status> {
        let req = request.into_inner();
        info!("🔧 Process management request: action={:?}", req.action);

        // This would be forwarded to the agent
        Err(Status::unimplemented("Process management not yet implemented on server"))
    }
}

pub async fn start_grpc_server(
    addr: SocketAddr,
    storage: Arc<RwLock<MetricsStorage>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let service = MacOSRemoteService::new(storage);

    info!("🎯 Starting gRPC server on {}", addr);

    Server::builder()
        .add_service(MacOsRemoteServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}
