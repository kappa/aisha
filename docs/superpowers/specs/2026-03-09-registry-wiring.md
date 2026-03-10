# Registry Wiring Spec

**Date:** 2026-03-09
**Status:** Approved
**Scope:** `src/tools/mod.rs`, `src/agent.rs`, `src/main.rs`

## Problem

`Registry` is dead code in production. `main.rs` constructs `ShellTool` and passes it directly to `agent::run`, bypassing the registry entirely. The registry exists but nothing registers into it and nothing reads from it in the production path.

The root cause: `Registry` stores `Box<dyn tools::Tool>` (our internal trait). To integrate with rig's agent builder, tools must implement `rig::tool::Tool`, which has a `const NAME: &'static str` and associated types that make it non-object-safe. You can't extract a rig-compatible tool from a `Box<dyn tools::Tool>`, so the current code hands `ShellTool` directly to rig, skipping the registry.

## Solution

Redesign `Registry` to own tools in two parallel forms:

1. **`rig_tools: Vec<Box<dyn rig::tool::ToolDyn>>`** — rig's object-safe trait, auto-implemented for anything that implements `rig::tool::Tool`. Used to build the rig agent.
2. **`metadata: Vec<(&'static str, String)>`** — `(name, description)` pairs stored at registration time. Used for verbose output and any other metadata needs.

`register<T>` consumes a concrete tool value, extracts metadata from it, and stores the tool as a `Box<dyn rig::tool::ToolDyn>`.

`agent::run` receives `Registry` instead of `ShellTool` and calls `registry.into_rig_tools()` to build the rig agent.

`main.rs` creates the registry, registers tools into it, and passes the registry to the agent. `ShellTool` is never passed around directly in production code.

## API

### `src/tools/mod.rs`

```rust
pub struct Registry {
    metadata: Vec<(&'static str, String)>,
    rig_tools: Vec<Box<dyn rig::tool::ToolDyn>>,
}

impl Registry {
    pub fn new() -> Self { ... }

    /// Register a tool. T must implement both our internal Tool trait
    /// (for the description) and rig's Tool trait (for agent dispatch).
    /// Tool names are compile-time constants via rig's T::NAME.
    pub fn register<T>(&mut self, tool: T)
    where
        T: crate::tools::Tool + rig::tool::Tool + 'static,
    {
        self.metadata.push((T::NAME, tool.description().to_string()));
        self.rig_tools.push(Box::new(tool));
    }

    /// Returns (name, description) pairs sorted by name.
    /// Used for --verbose tool listing.
    pub fn descriptions(&self) -> Vec<(&'static str, &str)> { ... }

    /// Consume the registry and return rig-compatible tools for the agent builder.
    pub fn into_rig_tools(self) -> Vec<Box<dyn rig::tool::ToolDyn>> {
        self.rig_tools
    }
}
```

**Remove:** `get()` — no longer needed in production. Tests that use it must be updated.

**Internal `Tool` trait:** unchanged. `register` uses it for the `description()` bound. The trait continues to serve as the contract for all aisha tools and is used in unit tests.

### `src/agent.rs`

Change `run` signature:

```rust
// Before
pub async fn run(config: AgentConfig, shell_tool: ShellTool, api_key: &str, model: &str) -> Result<String>

// After
pub async fn run(config: AgentConfig, registry: Registry, api_key: &str, model: &str) -> Result<String>
```

Inside `run`, replace `.tool(shell_tool)` with `.tools(registry.into_rig_tools())`.

`agent.rs` no longer imports `ShellTool`.

### `src/main.rs`

```rust
// Before
let shell_tool = tools::shell::ShellTool::new(shell_desc, Box::new(confirm::TtyConfirm));
let output = agent::run(agent_config, shell_tool, &api_key, &model).await?;

// After
let mut registry = tools::Registry::new();
registry.register(tools::shell::ShellTool::new(shell_desc, Box::new(confirm::TtyConfirm)));
let output = agent::run(agent_config, registry, &api_key, &model).await?;
```

### `src/tools/shell.rs`

No changes to `ShellTool` itself. It already implements both `crate::tools::Tool` and `rig::tool::Tool`.

## Tests

### `src/tools/mod.rs` tests

`FakeTool` in tests cannot implement `rig::tool::Tool` (requires `const NAME` and associated types that don't make sense for a generic test double). Update tests as follows:

- Replace `FakeTool` with a concrete test tool that implements both traits. Use `ShellTool` with `AlwaysConfirm` as the registered type in registry tests, or define a minimal `TestTool` struct with `const NAME = "test"` that implements both traits.
- Remove or replace the `get_unknown_tool_returns_none` test: `get()` is removed. Replace with a test that asserts `descriptions()` is empty for an empty registry.
- Remove `invoke_returns_result` test: `invoke` via registry is no longer supported in production. The tool's own unit tests cover invocation.
- Keep `descriptions_sorted_by_name` but adapt it to use the new concrete test tool type.
- Add `into_rig_tools_returns_registered_tool` test: register one tool, call `into_rig_tools()`, assert length is 1.

### `src/agent.rs` tests

Update `dry_run_returns_empty_stdout_and_writes_to_stderr`:

```rust
// Before
let result = run(config, test_shell(), "fake-key", "fake-model").await.unwrap();

// After
let mut registry = Registry::new();
registry.register(test_shell());
let result = run(config, registry, "fake-key", "fake-model").await.unwrap();
```

## What Does Not Change

- `ShellTool` implementation (both trait impls, tests, destructive detection)
- `confirm.rs`
- `context.rs`
- `config.rs`
- Integration tests in `tests/integration.rs`
- The internal `Tool` trait signature
