pub mod shell;

use anyhow::Result;
use async_trait::async_trait;
use std::collections::HashMap;

/// Our internal tool abstraction -> used for description management.
/// Separate from rig's own Tool trait which is used for actual LLM tool calling.
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    async fn invoke(&self, args: serde_json::Value) -> Result<String>;
}

pub struct Registry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    /// Returns (name, description) pairs sorted by name.
    pub fn descriptions(&self) -> Vec<(&str, &str)> {
        let mut pairs: Vec<_> = self
            .tools
            .values()
            .map(|t| (t.name(), t.description()))
            .collect();
        pairs.sort_by_key(|(name, _)| *name);
        pairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeTool {
        name: String,
        description: String,
    }

    #[async_trait]
    impl Tool for FakeTool {
        fn name(&self) -> &str {
            &self.name
        }

        fn description(&self) -> &str {
            &self.description
        }

        async fn invoke(&self, _args: serde_json::Value) -> Result<String> {
            Ok("fake result".to_string())
        }
    }

    fn fake(name: &str, desc: &str) -> Box<dyn Tool> {
        Box::new(FakeTool {
            name: name.to_string(),
            description: desc.to_string(),
        })
    }

    #[test]
    fn register_and_get_tool() {
        let mut reg = Registry::new();
        reg.register(fake("shell", "bash shell"));
        let tool = reg.get("shell").unwrap();
        assert_eq!(tool.name(), "shell");
        assert_eq!(tool.description(), "bash shell");
    }

    #[test]
    fn get_unknown_tool_returns_none() {
        let reg = Registry::new();
        assert!(reg.get("nonexistent").is_none());
    }

    #[test]
    fn descriptions_sorted_by_name() {
        let mut reg = Registry::new();
        reg.register(fake("zsh", "z shell"));
        reg.register(fake("bash", "b shell"));
        let descs = reg.descriptions();
        assert_eq!(descs[0].0, "bash");
        assert_eq!(descs[1].0, "zsh");
    }

    #[tokio::test]
    async fn invoke_returns_result() {
        let mut reg = Registry::new();
        reg.register(fake("shell", "bash"));
        let tool = reg.get("shell").unwrap();
        let result = tool
            .invoke(serde_json::json!({"command": "echo hi"}))
            .await
            .unwrap();
        assert_eq!(result, "fake result");
    }
}
