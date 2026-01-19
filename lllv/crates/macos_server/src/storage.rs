/// Storage for metrics and agent status
///
/// This is a simple in-memory storage for now.
/// TODO: Implement persistent storage with PostgreSQL or use lllv_store

use macos_common::types::AgentHealth;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct MetricsSnapshot {
    pub timestamp: i64,
    pub cpu_usage: f32,
    pub memory_used_gb: f64,
    pub memory_total_gb: f64,
    pub disk_usage_percent: f32,
    pub uptime_seconds: i64,
}

pub struct MetricsStorage {
    agents: HashMap<String, AgentHealth>,
    metrics: HashMap<String, Vec<MetricsSnapshot>>,
}

impl MetricsStorage {
    pub fn new() -> Self {
        Self {
            agents: HashMap::new(),
            metrics: HashMap::new(),
        }
    }

    pub fn update_agent_status(&mut self, agent: AgentHealth) {
        self.agents.insert(agent.agent_id.clone(), agent);
    }

    pub fn get_agent_status(&self, agent_id: &str) -> Option<&AgentHealth> {
        self.agents.get(agent_id)
    }

    pub fn list_agents(&self) -> Vec<&AgentHealth> {
        self.agents.values().collect()
    }

    pub fn store_metrics(&mut self, agent_id: String, snapshot: MetricsSnapshot) {
        self.metrics
            .entry(agent_id)
            .or_insert_with(Vec::new)
            .push(snapshot);

        // Keep only last 1000 snapshots per agent
        if let Some(snapshots) = self.metrics.get_mut(&agent_id) {
            if snapshots.len() > 1000 {
                snapshots.drain(0..snapshots.len() - 1000);
            }
        }
    }

    pub fn get_latest_metrics(&self, agent_id: &str) -> Option<&MetricsSnapshot> {
        self.metrics.get(agent_id)?.last()
    }

    pub fn get_metrics_history(&self, agent_id: &str, limit: usize) -> Vec<&MetricsSnapshot> {
        self.metrics
            .get(agent_id)
            .map(|snapshots| {
                let start = snapshots.len().saturating_sub(limit);
                snapshots[start..].iter().collect()
            })
            .unwrap_or_default()
    }
}

impl Default for MetricsStorage {
    fn default() -> Self {
        Self::new()
    }
}
