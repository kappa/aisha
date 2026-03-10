use std::collections::HashMap;

pub struct ScriptContext {
    pub script: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub stdin: StdinState,
}

pub enum StdinState {
    Piped(String),
    Tty,
}

/// Build the system prompt preamble from script context.
pub fn build_system_prompt(ctx: &ScriptContext) -> String {
    let mut parts: Vec<String> = Vec::new();

    parts.push(
        "You are aisha, a script interpreter. \
         Execute the user's script by first writing a numbered plan, \
         then executing each step using the available tools. \
         Your final response becomes the script's stdout. \
         Do not add markdown, code fences, quotes, labels, or conversational framing. \
         Do not add explanations or summaries unless the script explicitly asks for them. \
         Output only the final content the script should print."
            .to_string(),
    );

    parts.push(format!("## Script\n{}", ctx.script));

    if !ctx.args.is_empty() {
        parts.push(format!("## Arguments\n{}", ctx.args.join(" ")));
    }

    if !ctx.env.is_empty() {
        let mut pairs: Vec<_> = ctx.env.iter().collect();
        pairs.sort_by_key(|(k, _)| k.as_str());
        let env_str = pairs
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("\n");
        parts.push(format!("## Environment\n{}", env_str));
    }

    match &ctx.stdin {
        StdinState::Piped(data) => {
            parts.push(format!("## Stdin\n{}", data));
        }
        StdinState::Tty => {
            parts.push("## Stdin\n(connected to terminal, not a pipe)".to_string());
        }
    }

    parts.join("\n\n")
}

/// Collect a filtered subset of env vars.
/// Excludes keys containing TOKEN, SECRET, PASSWORD, or _KEY.
pub fn collect_env() -> HashMap<String, String> {
    std::env::vars()
        .filter(|(k, _)| {
            let k_upper = k.to_uppercase();
            !["TOKEN", "SECRET", "PASSWORD", "_KEY"]
                .iter()
                .any(|s| k_upper.contains(s))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_ctx(script: &str, args: Vec<&str>, stdin: StdinState) -> ScriptContext {
        ScriptContext {
            script: script.to_string(),
            args: args.into_iter().map(String::from).collect(),
            env: HashMap::new(),
            stdin,
        }
    }

    #[test]
    fn includes_script_in_prompt() {
        let ctx = make_ctx("delete all logs", vec![], StdinState::Tty);
        let prompt = build_system_prompt(&ctx);
        assert!(prompt.contains("delete all logs"));
    }

    #[test]
    fn includes_args_when_present() {
        let ctx = make_ctx("deploy", vec!["production", "--force"], StdinState::Tty);
        let prompt = build_system_prompt(&ctx);
        assert!(prompt.contains("production"));
        assert!(prompt.contains("--force"));
    }

    #[test]
    fn omits_args_section_when_empty() {
        let ctx = make_ctx("list files", vec![], StdinState::Tty);
        let prompt = build_system_prompt(&ctx);
        assert!(!prompt.contains("## Arguments"));
    }

    #[test]
    fn includes_piped_stdin() {
        let ctx = make_ctx(
            "process input",
            vec![],
            StdinState::Piped("hello world".to_string()),
        );
        let prompt = build_system_prompt(&ctx);
        assert!(prompt.contains("hello world"));
    }

    #[test]
    fn notes_tty_stdin() {
        let ctx = make_ctx("do something", vec![], StdinState::Tty);
        let prompt = build_system_prompt(&ctx);
        assert!(prompt.contains("terminal"));
    }

    #[test]
    fn prompt_requires_plain_stdout_without_extra_formatting() {
        let ctx = make_ctx("count lines and print only the number", vec![], StdinState::Tty);
        let prompt = build_system_prompt(&ctx);
        assert!(
            prompt.contains("Your final response becomes the script's stdout")
                && prompt.contains("Do not add markdown")
                && prompt.contains("Do not add explanations"),
            "prompt missing output contract: {prompt}"
        );
    }

    #[test]
    fn collect_env_filters_sensitive_keys() {
        // Note: run with --test-threads=1 to avoid races on env mutation
        std::env::set_var("AISHA_TEST_SECRET_VALUE", "secret123");
        std::env::set_var("AISHA_TEST_NORMAL_VAR", "hello");
        let env = collect_env();
        assert!(!env.contains_key("AISHA_TEST_SECRET_VALUE"));
        assert!(env.contains_key("AISHA_TEST_NORMAL_VAR"));
        std::env::remove_var("AISHA_TEST_SECRET_VALUE");
        std::env::remove_var("AISHA_TEST_NORMAL_VAR");
    }
}
