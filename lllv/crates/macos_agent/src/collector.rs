/// System metrics collector
///
/// This module collects various system metrics from macOS using sysinfo and heim.

use anyhow::Result;
use macos_common::proto::{
    DiskMetrics, DiskPartition, NetworkInterface, NetworkMetrics, ProcessMetrics, SystemMetrics,
};
use sysinfo::{CpuExt, DiskExt, NetworkExt, ProcessExt, System, SystemExt};
use tracing::{debug, warn};

/// Collect system-level metrics (CPU, memory, uptime)
pub async fn collect_system_metrics() -> Result<SystemMetrics> {
    let mut sys = System::new_all();
    sys.refresh_all();

    // CPU metrics
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let cpu_per_core: Vec<f32> = sys.cpus().iter().map(|cpu| cpu.cpu_usage()).collect();

    // Get CPU frequency (first core)
    let cpu_frequency = sys.cpus().first().map(|cpu| cpu.frequency() as f32);

    // Memory metrics
    let memory_total = sys.total_memory();
    let memory_used = sys.used_memory();
    let memory_available = sys.available_memory();
    let swap_total = sys.total_swap();
    let swap_used = sys.used_swap();

    // System info
    let os_version = format!(
        "{} {}",
        System::name().unwrap_or_default(),
        System::os_version().unwrap_or_default()
    );
    let uptime = System::uptime() as i64;
    let process_count = sys.processes().len() as u32;

    debug!(
        "System metrics: CPU={:.1}%, Memory={:.1}GB/{:.1}GB",
        cpu_usage,
        memory_used as f64 / 1024.0 / 1024.0 / 1024.0,
        memory_total as f64 / 1024.0 / 1024.0 / 1024.0
    );

    Ok(SystemMetrics {
        cpu_usage_percent: cpu_usage,
        cpu_per_core,
        cpu_temperature: None, // TODO: macOS-specific temperature reading
        cpu_frequency_mhz: cpu_frequency,
        memory_total_bytes: memory_total,
        memory_used_bytes: memory_used,
        memory_available_bytes: memory_available,
        swap_total_bytes: swap_total,
        swap_used_bytes: swap_used,
        os_version,
        uptime_seconds: uptime,
        process_count,
    })
}

/// Collect process metrics
pub async fn collect_process_metrics() -> Result<Vec<ProcessMetrics>> {
    let mut sys = System::new_all();
    sys.refresh_processes();

    let mut processes = Vec::new();

    // Limit to top 50 processes by CPU or memory
    let mut proc_list: Vec<_> = sys.processes().iter().collect();
    proc_list.sort_by(|a, b| {
        b.1.cpu_usage()
            .partial_cmp(&a.1.cpu_usage())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for (pid, process) in proc_list.iter().take(50) {
        let start_time = process.start_time() as i64;

        processes.push(ProcessMetrics {
            pid: pid.as_u32(),
            name: process.name().to_string(),
            exe_path: process
                .exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            cpu_percent: process.cpu_usage(),
            memory_bytes: process.memory(),
            virtual_memory_bytes: process.virtual_memory(),
            start_time,
            status: format!("{:?}", process.status()),
            user: process.user_id().map(|u| u.to_string()),
        });
    }

    debug!("Collected {} process metrics", processes.len());

    Ok(processes)
}

/// Collect network metrics
pub async fn collect_network_metrics() -> Result<NetworkMetrics> {
    let mut sys = System::new_all();
    sys.refresh_networks();

    let networks = sys.networks();

    let mut total_bytes_sent = 0u64;
    let mut total_bytes_recv = 0u64;
    let mut total_packets_sent = 0u64;
    let mut total_packets_recv = 0u64;
    let mut interfaces = Vec::new();

    for (interface_name, network) in networks {
        let bytes_sent = network.total_transmitted();
        let bytes_recv = network.total_received();
        let packets_sent = network.total_packets_transmitted();
        let packets_recv = network.total_packets_received();

        total_bytes_sent += bytes_sent;
        total_bytes_recv += bytes_recv;
        total_packets_sent += packets_sent;
        total_packets_recv += packets_recv;

        // Get IP address (basic implementation)
        let ip_address = "".to_string(); // TODO: Get actual IP

        interfaces.push(NetworkInterface {
            name: interface_name.to_string(),
            ip_address,
            bytes_sent,
            bytes_recv,
            is_up: true, // TODO: Detect interface status
        });
    }

    debug!(
        "Network metrics: Sent={:.2}MB, Recv={:.2}MB",
        total_bytes_sent as f64 / 1024.0 / 1024.0,
        total_bytes_recv as f64 / 1024.0 / 1024.0
    );

    Ok(NetworkMetrics {
        bytes_sent: total_bytes_sent,
        bytes_recv: total_bytes_recv,
        packets_sent: total_packets_sent,
        packets_recv: total_packets_recv,
        active_connections: 0, // TODO: Count active connections
        interfaces,
    })
}

/// Collect disk metrics
pub async fn collect_disk_metrics() -> Result<DiskMetrics> {
    let mut sys = System::new_all();
    sys.refresh_disks();

    let mut partitions = Vec::new();
    let mut total_read = 0u64;
    let mut total_write = 0u64;

    for disk in sys.disks() {
        let mount_point = disk.mount_point().to_string_lossy().to_string();
        let device = disk.name().to_string_lossy().to_string();
        let total_bytes = disk.total_space();
        let available_bytes = disk.available_space();
        let used_bytes = total_bytes - available_bytes;
        let usage_percent = if total_bytes > 0 {
            (used_bytes as f64 / total_bytes as f64) * 100.0
        } else {
            0.0
        };
        let filesystem_type = format!("{:?}", disk.file_system());

        partitions.push(DiskPartition {
            mount_point,
            device,
            total_bytes,
            used_bytes,
            available_bytes,
            usage_percent: usage_percent as f32,
            filesystem_type,
        });
    }

    debug!("Collected {} disk partitions", partitions.len());

    Ok(DiskMetrics {
        partitions,
        total_read_bytes: total_read,
        total_write_bytes: total_write,
    })
}

#[cfg(target_os = "macos")]
pub async fn get_cpu_temperature() -> Option<f32> {
    // macOS-specific temperature reading
    // This requires IOKit or SMC access
    // For now, return None
    // TODO: Implement using IOKit or smc command
    None
}

#[cfg(not(target_os = "macos"))]
pub async fn get_cpu_temperature() -> Option<f32> {
    None
}
