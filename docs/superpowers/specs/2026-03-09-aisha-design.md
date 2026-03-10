# aisha — LLM Script Interpreter Design

**Date:** 2026-03-09
**Status:** Approved

## Overview

`aisha` is a Unix script interpreter that uses an LLM to interpret and execute scripts written in plain human language. A script begins with `#!/usr/bin/aisha` and the rest is a natural language description of what to do.

```bash
#!/usr/bin/aisha
Find all log files older than 7 days in /var/log and delete them,
but ask me before deleting anything larger than 100MB.
```

## Execution Model

**Hybrid plan-then-execute:**

1. **Plan phase** — the LLM reads the full script context and generates an ordered list of steps
2. **Execute phase** — for each step, the LLM calls tools and sees the results before proceeding
3. **Output** — final result is written to stdout

## Context Provided to the LLM

The system prompt includes:
- The script content
- Forwarded argv (arguments passed after the script name)
- Relevant environment variables
- Stdin contents if piped; otherwise a note that stdin is a tty

## Architecture

```
aisha script [args...]
      │
      ▼
┌─────────────┐
│  CLI entry  │  parse flags (--verbose, --dry-run), read script file
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   Context   │  script text + argv + env vars + stdin snapshot
│  assembler  │
└──────┬──────┘
       │
       ▼
┌─────────────────────────────────────┐
│           rig Agent loop            │
│                                     │
│  1. Plan — LLM generates steps      │
│  2. Execute — tool calls + results  │
│  3. Emit final output → stdout      │
└──────┬──────────────────────────────┘
       │
       ▼
┌─────────────┐     destructive?    ┌──────────────┐
│  Tool       │ ──────────────────► │  /dev/tty    │
│  registry   │ ◄────────────────── │  confirm     │
│  • shell    │    y/n              │  prompt      │
└─────────────┘                     └──────────────┘
```

**Stdout is reserved for script output only.** aisha itself produces no output unless `--verbose` is set.

## Components

### `main.rs` — CLI entry
Parses args with `clap`: script path, forwarded args, `--verbose`, `--dry-run`. Reads script file. Wires everything together.

### `context.rs` — Context assembler
Builds the system prompt:
- Script content
- Forwarded argv
- Env vars (filtered, not a full dump)
- Stdin: read if piped; note "no stdin" if tty

### `agent.rs` — rig agent loop
Wraps `rig`'s agent with the compiled tool registry. Runs the two-phase plan → execute loop. Streams tool results back into context.

### `tools/mod.rs` — Tool registry
A `Tool` trait with `name()`, `description()`, `invoke(args) -> Result`. All tools are compiled in. Descriptions can be overridden via `~/.aisharc`.

### `tools/shell.rs` — Shell tool
- Default description: `"Normal Linux Bash shell. Use the binary at /bin/bash."`
- Runs commands via `/bin/bash -c`
- Checks heuristically for destructive commands (rm, dd, mkfs, truncate, etc.)
- If destructive, prompts via `/dev/tty` before executing
- Captures and returns both stdout and stderr to the LLM

### `config.rs` — Config loader
Reads `~/.aisharc` (TOML). Configurable at runtime:
- API key
- Model selection
- Tool description overrides

Everything else is compile-time.

### `confirm.rs` — Confirmation gate
Opens `/dev/tty` for read+write (bypasses pipes). Prints the command and asks `y/N`. Used by tools for destructive operations, same pattern as `rm -i`.

## Tool System

Tools are compiled into the binary. Each tool has:
- A **name** (used by the LLM to call it)
- A **description** (injected into the LLM context — this is what the LLM reads to understand the tool)
- An **invoke** function

The description is the configuration. To change the shell from bash to zsh, override the description in `~/.aisharc`:

```toml
[tools.shell]
description = "Normal Linux Zsh shell. Use the binary at /usr/bin/zsh."
```

Initial toolset: `shell` only. Future tools (http_request, read_file, write_file, ask_user) will be added as compiled-in implementations.

## Output & UI

| Mode | stdout | stderr | /dev/tty |
|------|--------|--------|----------|
| Normal | script output | nothing | confirmations only |
| `--verbose` | script output | plan + step trace | confirmations only |
| `--dry-run` | nothing | plan only | nothing |

## Configuration (`~/.aisharc`)

Minimal by design. Example:

```toml
model = "claude-opus-4-6"

[tools.shell]
description = "Normal Linux Zsh shell. Use the binary at /usr/bin/zsh."
```

API key is read from environment variables (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, etc.) or can be set in `~/.aisharc`.

## Error Handling

- **LLM API failure** → message to stderr, exit 1
- **Tool failure** → shell exit code + stderr returned to LLM; LLM decides whether to retry or abort
- **User declines confirmation** → "user rejected" returned to LLM; LLM decides how to proceed
- **Script file not found** → immediate exit 1, message to stderr

## Technology

- **Language:** Rust
- **LLM framework:** [`rig`](https://github.com/0xPlaygrounds/rig) — multi-provider (Claude, OpenAI, Gemini, Ollama, etc.), tool calling, agent loop
- **CLI:** `clap`
- **Config:** `toml` crate

## Testing

- Unit tests for context assembly (argv, env, stdin handling)
- Unit tests for shell tool (destructive heuristic, stdout/stderr capture)
- Unit tests for config parsing and description overrides
- Integration tests with a mock LLM backend (rig supports swappable backends) running simple scripts
