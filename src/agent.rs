use anyhow::Result;
use rig::{client::CompletionClient, completion::Prompt, providers::anthropic};

use crate::tools::shell::ShellTool;

pub struct AgentConfig {
    pub system_prompt: String,
    pub verbose: bool,
    pub dry_run: bool,
}

pub async fn run(
    config: AgentConfig,
    shell_tool: ShellTool,
    api_key: &str,
    model: &str,
) -> Result<String> {
    if config.dry_run {
        eprintln!("[aisha dry-run] system prompt:\n{}", config.system_prompt);
        return Ok(String::new());
    }

    let client = anthropic::Client::new(api_key)?;

    let agent = client
        .agent(model)
        .preamble(&config.system_prompt)
        .tool(shell_tool)
        .default_max_turns(20)
        .build();

    if config.verbose {
        eprintln!("[aisha] executing script...");
    }

    let response = agent
        .prompt(
            "Execute the script described in the system prompt. \
             First write a numbered plan. Then execute each step using the available tools.",
        )
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("max turn") || msg.contains("MaxTurn") {
                anyhow::anyhow!(
                    "Script exceeded the maximum number of steps (20). \
                     The task may be too complex, or the model may be looping. \
                     Try simplifying the script or breaking it into smaller scripts."
                )
            } else {
                anyhow::anyhow!(msg)
            }
        })?;

    if config.verbose {
        eprintln!("[aisha] done.");
    }

    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confirm::AlwaysConfirm;
    use crate::tools::shell::{DEFAULT_DESCRIPTION, ShellTool};

    fn test_shell() -> ShellTool {
        ShellTool::new(DEFAULT_DESCRIPTION, Box::new(AlwaysConfirm(true)))
    }

    #[tokio::test]
    async fn dry_run_returns_empty_stdout_and_writes_to_stderr() {
        let config = AgentConfig {
            system_prompt: "test script content".to_string(),
            verbose: false,
            dry_run: true,
        };
        let result = run(config, test_shell(), "fake-key", "fake-model")
            .await
            .unwrap();
        assert_eq!(result, "");
    }
}
