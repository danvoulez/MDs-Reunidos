/// Command executor module
///
/// Handles remote command execution with security checks and whitelisting.

use anyhow::{anyhow, Context, Result};
use macos_common::proto::{CommandRequest, CommandResponse};
use std::process::{Command, Stdio};
use std::time::Instant;
use tracing::{debug, info, warn};

pub struct CommandExecutor {
    whitelist: Vec<String>,
    enabled: bool,
}

impl CommandExecutor {
    pub fn new(whitelist: Vec<String>, enabled: bool) -> Self {
        Self { whitelist, enabled }
    }

    /// Execute a command with security checks
    pub async fn execute(&self, request: CommandRequest) -> Result<CommandResponse> {
        if !self.enabled {
            return Err(anyhow!("Command execution is disabled"));
        }

        // Security check: verify command is whitelisted
        if !self.whitelist.is_empty() && !self.is_whitelisted(&request.command) {
            warn!(
                "⚠️  Command '{}' is not whitelisted, rejecting",
                request.command
            );
            return Err(anyhow!(
                "Command '{}' is not whitelisted",
                request.command
            ));
        }

        info!("▶️  Executing command: {} {:?}", request.command, request.args);

        let start = Instant::now();

        // Build command
        let mut cmd = Command::new(&request.command);
        cmd.args(&request.args);

        // Set working directory if specified
        if let Some(ref working_dir) = request.working_dir {
            cmd.current_dir(working_dir);
        }

        // Set environment variables
        for (key, value) in &request.env {
            cmd.env(key, value);
        }

        // Set up stdio capture
        if request.capture_output {
            cmd.stdout(Stdio::piped());
            cmd.stderr(Stdio::piped());
        } else {
            cmd.stdout(Stdio::null());
            cmd.stderr(Stdio::null());
        }

        // Execute with timeout
        let output = if let Some(timeout_secs) = request.timeout_seconds {
            self.execute_with_timeout(cmd, timeout_secs).await?
        } else {
            cmd.output().context("Failed to execute command")?
        };

        let duration = start.elapsed();

        let exit_code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        debug!(
            "✅ Command completed: exit_code={}, duration={:?}",
            exit_code, duration
        );

        Ok(CommandResponse {
            exit_code,
            stdout,
            stderr,
            duration_ms: duration.as_millis() as u64,
            timed_out: false,
            error: None,
        })
    }

    async fn execute_with_timeout(
        &self,
        mut cmd: Command,
        timeout_secs: u32,
    ) -> Result<std::process::Output> {
        use tokio::process::Command as TokioCommand;
        use tokio::time::{timeout, Duration};

        // Convert std::process::Command to tokio::process::Command
        // This is a bit hacky but necessary for async timeout
        let program = cmd.get_program().to_string_lossy().to_string();
        let args: Vec<String> = cmd
            .get_args()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        let mut tokio_cmd = TokioCommand::new(program);
        tokio_cmd.args(args);
        tokio_cmd.stdout(Stdio::piped());
        tokio_cmd.stderr(Stdio::piped());

        let result = timeout(Duration::from_secs(timeout_secs as u64), tokio_cmd.output()).await;

        match result {
            Ok(Ok(output)) => Ok(output),
            Ok(Err(e)) => Err(e.into()),
            Err(_) => Err(anyhow!("Command timed out after {} seconds", timeout_secs)),
        }
    }

    fn is_whitelisted(&self, command: &str) -> bool {
        // Check if command matches any whitelist entry
        // Support exact match and glob patterns
        self.whitelist.iter().any(|pattern| {
            if pattern.contains('*') {
                // Simple glob matching
                glob_match(pattern, command)
            } else {
                pattern == command
            }
        })
    }
}

/// Simple glob pattern matching
fn glob_match(pattern: &str, text: &str) -> bool {
    // Very basic implementation, could use a proper glob crate
    if pattern == "*" {
        return true;
    }

    if pattern.starts_with('*') && pattern.ends_with('*') {
        let middle = &pattern[1..pattern.len() - 1];
        text.contains(middle)
    } else if pattern.starts_with('*') {
        let suffix = &pattern[1..];
        text.ends_with(suffix)
    } else if pattern.ends_with('*') {
        let prefix = &pattern[..pattern.len() - 1];
        text.starts_with(prefix)
    } else {
        pattern == text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glob_match() {
        assert!(glob_match("*", "anything"));
        assert!(glob_match("echo", "echo"));
        assert!(glob_match("echo*", "echo"));
        assert!(glob_match("echo*", "echo hello"));
        assert!(glob_match("*echo", "echo"));
        assert!(glob_match("*echo", "hello echo"));
        assert!(glob_match("*echo*", "hello echo world"));
        assert!(!glob_match("echo", "ls"));
    }

    #[tokio::test]
    async fn test_execute_simple_command() {
        let executor = CommandExecutor::new(vec!["echo".to_string()], true);

        let request = CommandRequest {
            command: "echo".to_string(),
            args: vec!["hello".to_string(), "world".to_string()],
            working_dir: None,
            env: Default::default(),
            timeout_seconds: Some(5),
            capture_output: true,
        };

        let result = executor.execute(request).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.exit_code, 0);
        assert!(response.stdout.contains("hello world"));
    }

    #[tokio::test]
    async fn test_whitelist_blocking() {
        let executor = CommandExecutor::new(vec!["echo".to_string()], true);

        let request = CommandRequest {
            command: "ls".to_string(),
            args: vec![],
            working_dir: None,
            env: Default::default(),
            timeout_seconds: Some(5),
            capture_output: true,
        };

        let result = executor.execute(request).await;
        assert!(result.is_err());
    }
}
