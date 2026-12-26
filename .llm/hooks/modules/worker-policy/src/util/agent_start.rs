use serde_json::Value;

const STARTERS: [&str; 5] = [
    "implementer",
    "debugger",
    "detekt-rule-author",
    "rust-rule-author",
    "linter-rollout",
];
const HELPERS: [&str; 5] = [
    "gradle-check",
    "cargo-check",
    "lookup",
    "test-triage",
    "test-writer",
];

pub(crate) fn is_pre_tool_use(event: Option<&Value>) -> bool {
    match event {
        None | Some(Value::Null) => true,
        Some(event) => event == "PreToolUse",
    }
}

pub(crate) fn is_caller_name(caller: &str) -> bool {
    let is_escaped = |symbol: char| symbol < ' ' || matches!(symbol, '"' | '\\');
    !caller.is_empty() && !caller.contains(is_escaped)
}

pub(crate) fn is_starter(caller: &str) -> bool {
    STARTERS.contains(&caller)
}

fn is_unset(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::Bool(flag)) => !flag,
        Some(Value::Number(number)) => number.as_f64() == Some(0.0),
        Some(Value::String(text)) => text.is_empty(),
        Some(Value::Array(items)) => items.is_empty(),
        Some(Value::Object(entries)) => entries.is_empty(),
    }
}

pub(crate) fn find_agent_refusal(caller: &str, tool_input: &Value) -> Option<String> {
    if !is_starter(caller) {
        return Some(format!(
            "BLOCKED by worker-guard: {caller} starts no agents; return the request to your parent (subagents.md)"
        ));
    }
    let subagent = tool_input.get("subagent_type").and_then(Value::as_str);
    let is_helper = subagent.is_some_and(|subagent| HELPERS.contains(&subagent));
    if is_helper && is_unset(tool_input.get("model")) {
        return None;
    }
    let helpers = HELPERS.join(", ");
    Some(format!(
        "BLOCKED by worker-guard: {caller} starts only {helpers}, without a model override; return the request to your parent (subagents.md)"
    ))
}
