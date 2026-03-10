use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize, Default, PartialEq)]
pub struct ToolConfig {
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Default, PartialEq)]
pub struct Config {
    pub model: Option<String>,
    pub api_key: Option<String>,
    #[serde(default)]
    pub tools: HashMap<String, ToolConfig>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = dirs::home_dir()
            .map(|h| h.join(".aisharc"))
            .filter(|p| p.exists());

        match path {
            Some(p) => {
                let contents = std::fs::read_to_string(p)?;
                Ok(toml::from_str(&contents)?)
            }
            None => Ok(Config::default()),
        }
    }

    pub fn load_from_str(s: &str) -> Result<Self> {
        Ok(toml::from_str(s)?)
    }

    /// Resolve the model: config file -> env var AISHA_MODEL -> provided default.
    pub fn resolve_model(&self, default: &str) -> String {
        self.model
            .clone()
            .or_else(|| std::env::var("AISHA_MODEL").ok())
            .unwrap_or_else(|| default.to_string())
    }

    /// Resolve tool description: config override -> provided default.
    pub fn resolve_tool_description<'a>(&'a self, tool_name: &str, default: &'a str) -> &'a str {
        self.tools
            .get(tool_name)
            .and_then(|t| t.description.as_deref())
            .unwrap_or(default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_empty_config() {
        let cfg = Config::load_from_str("").unwrap();
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn parses_model_and_api_key() {
        let cfg = Config::load_from_str(
            r#"
            model = "claude-opus-4-6"
            api_key = "sk-test"
        "#,
        )
        .unwrap();
        assert_eq!(cfg.model.as_deref(), Some("claude-opus-4-6"));
        assert_eq!(cfg.api_key.as_deref(), Some("sk-test"));
    }

    #[test]
    fn parses_tool_description_override() {
        let cfg = Config::load_from_str(
            r#"
            [tools.shell]
            description = "Zsh shell at /usr/bin/zsh"
        "#,
        )
        .unwrap();
        assert_eq!(
            cfg.resolve_tool_description("shell", "default desc"),
            "Zsh shell at /usr/bin/zsh"
        );
    }

    #[test]
    fn falls_back_to_default_tool_description() {
        let cfg = Config::load_from_str("").unwrap();
        assert_eq!(
            cfg.resolve_tool_description("shell", "default desc"),
            "default desc"
        );
    }

    #[test]
    fn resolve_model_falls_back_to_default() {
        // Run with: cargo test config -- --test-threads=1
        // (env var mutation is not safe in parallel tests)
        std::env::remove_var("AISHA_MODEL");
        let cfg = Config::load_from_str("").unwrap();
        assert_eq!(cfg.resolve_model("claude-sonnet-4-6"), "claude-sonnet-4-6");
    }
}
