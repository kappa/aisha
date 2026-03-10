use std::process::Command;

use anyhow::Result;
use async_trait::async_trait;
use rig::completion::ToolDefinition;
use serde::{Deserialize, Serialize};

use crate::confirm::Confirm;
use crate::tools::Tool;

pub const DEFAULT_DESCRIPTION: &str =
    "Normal Linux Bash shell. Invoke shell commands using the binary at /bin/bash. \
     Use for file system operations, running programs, and any system tasks.";

/// Patterns that suggest a potentially destructive command.
const DESTRUCTIVE_PATTERNS: &[&str] = &[
    "rm ",
    "rm\t",
    "rm -",
    "dd ",
    "mkfs",
    "truncate",
    "> /",
    "shred",
    "wipefs",
    "parted",
    "fdisk",
];

pub fn looks_destructive(command: &str) -> bool {
    let cmd = command.trim();
    DESTRUCTIVE_PATTERNS.iter().any(|p| cmd.contains(p))
}

#[derive(Deserialize)]
pub struct ShellArgs {
    pub command: String,
}

#[derive(Serialize, Deserialize)]
pub struct ShellOutput {
    pub output: String,
}

#[derive(Debug)]
pub struct ShellError(anyhow::Error);

impl std::fmt::Display for ShellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ShellError {}

impl From<anyhow::Error> for ShellError {
    fn from(value: anyhow::Error) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for ShellOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.output)
    }
}

pub struct ShellTool {
    description: String,
    confirm: Box<dyn Confirm>,
}

impl ShellTool {
    pub fn new(description: impl Into<String>, confirm: Box<dyn Confirm>) -> Self {
        Self {
            description: description.into(),
            confirm,
        }
    }

    async fn execute(&self, command: &str) -> Result<String> {
        if looks_destructive(command) {
            let approved = self.confirm.ask(&format!("Run: {}", command)).await?;
            if !approved {
                return Ok("Command rejected by user.".to_string());
            }
        }

        let output = Command::new("/bin/bash").arg("-c").arg(command).output()?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let exit_code = output.status.code().unwrap_or(-1);

        let mut result = String::new();
        if !stdout.is_empty() {
            result.push_str(&stdout);
        }
        if !stderr.is_empty() {
            if !result.is_empty() {
                result.push('\n');
            }
            result.push_str("[stderr] ");
            result.push_str(&stderr);
        }
        if exit_code != 0 {
            result.push_str(&format!("\n[exit code: {}]", exit_code));
        }
        if result.is_empty() {
            result = "(no output)".to_string();
        }

        Ok(result)
    }
}

#[async_trait]
impl Tool for ShellTool {
    fn name(&self) -> &str {
        "shell"
    }

    fn description(&self) -> &str {
        &self.description
    }

    async fn invoke(&self, args: serde_json::Value) -> Result<String> {
        let args: ShellArgs = serde_json::from_value(args)?;
        self.execute(args.command.trim()).await
    }
}

impl rig::tool::Tool for ShellTool {
    const NAME: &'static str = "shell";
    type Error = ShellError;
    type Args = ShellArgs;
    type Output = ShellOutput;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: self.description.clone(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "The shell command to execute"
                    }
                },
                "required": ["command"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let output = self
            .execute(args.command.trim())
            .await
            .map_err(ShellError::from)?;
        Ok(ShellOutput { output })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confirm::AlwaysConfirm;

    fn tool(approve: bool) -> ShellTool {
        ShellTool::new(DEFAULT_DESCRIPTION, Box::new(AlwaysConfirm(approve)))
    }

    #[test]
    fn detects_destructive_rm() {
        assert!(looks_destructive("rm -rf /tmp/test"));
        assert!(looks_destructive("rm file.txt"));
    }

    #[test]
    fn detects_destructive_dd() {
        assert!(looks_destructive("dd if=/dev/zero of=/dev/sda"));
    }

    #[test]
    fn non_destructive_not_flagged() {
        assert!(!looks_destructive("ls -la"));
        assert!(!looks_destructive("echo hello"));
        assert!(!looks_destructive("cat /etc/hosts"));
    }

    #[tokio::test]
    async fn runs_command_and_captures_stdout() {
        let result = tool(true)
            .invoke(serde_json::json!({"command": "echo hello"}))
            .await
            .unwrap();
        assert!(result.contains("hello"));
    }

    #[tokio::test]
    async fn captures_stderr() {
        let result = tool(true)
            .invoke(serde_json::json!({"command": "echo error >&2"}))
            .await
            .unwrap();
        assert!(result.contains("error"));
    }

    #[tokio::test]
    async fn includes_nonzero_exit_code() {
        let result = tool(true)
            .invoke(serde_json::json!({"command": "exit 42"}))
            .await
            .unwrap();
        assert!(result.contains("42"));
    }

    #[tokio::test]
    async fn rejected_destructive_command_returns_message() {
        let result = tool(false)
            .invoke(serde_json::json!({"command": "rm -rf /tmp/test"}))
            .await
            .unwrap();
        assert!(result.contains("rejected"));
    }

    #[tokio::test]
    async fn non_destructive_runs_without_confirmation() {
        let result = tool(false)
            .invoke(serde_json::json!({"command": "echo safe"}))
            .await
            .unwrap();
        assert!(result.contains("safe"));
    }
}
