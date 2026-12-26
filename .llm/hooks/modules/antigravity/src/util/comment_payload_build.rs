use crate::model::{AgyEvent, ToolCall};
use serde_json::{Value, json};

pub(crate) fn build_comment_payload(tool_call: &ToolCall, event: &AgyEvent) -> Option<Value> {
    let arguments = &tool_call.arguments;
    let find_argument = |name: &str| arguments.get(name).and_then(Value::as_str);
    let path = find_argument("Path").filter(|path| !path.is_empty())?;
    let (tool_name, tool_input) = if tool_call.name == "write_file" {
        let content = find_argument("Content")?;
        ("Write", json!({"file_path": path, "content": content}))
    } else if let Some(edits) = arguments.get("Edits").and_then(Value::as_array) {
        let mapped: Vec<Value> = edits
            .iter()
            .filter_map(|edit| edit.get("Replacement")?.as_str())
            .map(|replacement| json!({"new_string": replacement}))
            .collect();
        ("MultiEdit", json!({"file_path": path, "edits": mapped}))
    } else {
        let replacement = find_argument("Replacement")?;
        (
            "Edit",
            json!({"file_path": path, "new_string": replacement}),
        )
    };
    Some(json!({
        "hook_event_name": "PostToolUse",
        "tool_name": tool_name,
        "session_id": event.session_id.0,
        "cwd": event.working_directory,
        "tool_input": tool_input,
    }))
}
