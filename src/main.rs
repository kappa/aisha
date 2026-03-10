mod agent;
mod config;
mod confirm;
mod context;
mod tools;

use anyhow::{Context, Result};
use clap::Parser;
use std::io::{self, IsTerminal, Read};

#[derive(Parser)]
#[command(name = "aisha", about = "LLM-powered script interpreter")]
struct Cli {
    /// Path to the aisha script
    script: String,

    /// Arguments forwarded to the script
    #[arg(trailing_var_arg = true)]
    args: Vec<String>,

    /// Print plan and step trace to stderr
    #[arg(long, short)]
    verbose: bool,

    /// Show assembled context without executing (writes to stderr)
    #[arg(long)]
    dry_run: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let raw = std::fs::read_to_string(&cli.script)
        .with_context(|| format!("Cannot read script: {}", cli.script))?;

    let script = if raw.starts_with("#!") {
        raw.lines().skip(1).collect::<Vec<_>>().join("\n")
    } else {
        raw
    };

    let stdin_state = if io::stdin().is_terminal() {
        context::StdinState::Tty
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        context::StdinState::Piped(buf)
    };

    let ctx = context::ScriptContext {
        script,
        args: cli.args.clone(),
        env: context::collect_env(),
        stdin: stdin_state,
    };
    let system_prompt = context::build_system_prompt(&ctx);

    let cfg = config::Config::load().unwrap_or_default();
    let model = cfg.resolve_model("claude-sonnet-4-6");
    let api_key = cfg
        .api_key
        .clone()
        .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok())
        .unwrap_or_default();

    let shell_desc = cfg
        .resolve_tool_description("shell", tools::shell::DEFAULT_DESCRIPTION)
        .to_string();
    let shell_tool = tools::shell::ShellTool::new(shell_desc, Box::new(confirm::TtyConfirm));

    let agent_config = agent::AgentConfig {
        system_prompt,
        verbose: cli.verbose,
        dry_run: cli.dry_run,
    };

    let output = agent::run(agent_config, shell_tool, &api_key, &model).await?;
    print!("{}", output);

    Ok(())
}
