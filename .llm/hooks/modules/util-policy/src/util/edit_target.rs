use crate::model::TargetEdit;
use serde_json::{Map, Value};

const PATCH_KEYS: [&str; 3] = ["command", "patch", "input"];
const PATCHED_FILE_PREFIXES: [&str; 2] = ["*** Update File: ", "*** Add File: "];
const MOVE_FILE_PREFIX: &str = "*** Move to: ";
const FALLBACK_KEYS: [&str; 2] = ["content", "new_string"];

fn find_present<'a>(input: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter()
        .filter_map(|key| input.get(*key))
        .find(|value| !matches!(value, Value::Null | Value::Bool(false)))
}

fn find_joined_edits(edits: Option<&Value>) -> Option<String> {
    let entries = edits.and_then(Value::as_array)?;
    let texts: Vec<&str> = entries
        .iter()
        .filter_map(|entry| entry.get("new_string").and_then(Value::as_str))
        .collect();
    (!texts.is_empty()).then(|| texts.join("\n"))
}

fn find_fallback_content(input: &Map<String, Value>) -> Option<String> {
    match find_present(input, &FALLBACK_KEYS).and_then(Value::as_str) {
        Some(text) => Some(text.replace('\0', "")),
        None => find_joined_edits(input.get("edits")),
    }
}

fn save_patch_entry(targets: &mut Vec<TargetEdit>, path: &str, lines: &[String]) {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return;
    }
    let fallback_content = (!lines.is_empty()).then(|| lines.join("\n"));
    if let Some(existing) = targets.iter_mut().find(|entry| entry.path == trimmed) {
        existing.fallback_content = fallback_content;
        return;
    }
    targets.push(TargetEdit {
        path: trimmed.to_owned(),
        fallback_content,
    });
}

fn collect_patch_targets(input: Option<&Value>) -> Vec<TargetEdit> {
    let patch = input
        .and_then(Value::as_object)
        .and_then(|fields| find_present(fields, &PATCH_KEYS))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .replace('\0', "");
    let mut targets = Vec::new();
    let mut current_path = String::new();
    let mut lines: Vec<String> = Vec::new();
    for line in patch.lines() {
        let header = PATCHED_FILE_PREFIXES
            .iter()
            .find_map(|prefix| line.strip_prefix(prefix));
        if let Some(path) = header {
            save_patch_entry(&mut targets, &current_path, &lines);
            current_path = path.trim().to_owned();
            lines.clear();
        } else if let Some(moved) = line.strip_prefix(MOVE_FILE_PREFIX) {
            current_path = moved.trim().to_owned();
        } else if line.starts_with("*** Delete File: ") || line == "*** End Patch" {
            save_patch_entry(&mut targets, &current_path, &lines);
            current_path.clear();
            lines.clear();
        } else if !current_path.is_empty() {
            let body = line.strip_prefix('+').or_else(|| line.strip_prefix(' '));
            lines.extend(body.map(str::to_owned));
        }
    }
    save_patch_entry(&mut targets, &current_path, &lines);
    targets
}

pub(crate) fn collect_edit_targets(
    tool_name: Option<&str>,
    input: Option<&Value>,
) -> Vec<TargetEdit> {
    if tool_name == Some("apply_patch") {
        return collect_patch_targets(input);
    }
    let Some(fields) = input.and_then(Value::as_object) else {
        return Vec::new();
    };
    let Some(path) = fields.get("file_path").and_then(Value::as_str) else {
        return Vec::new();
    };
    let trimmed = path.replace('\0', "");
    if trimmed.is_empty() {
        return Vec::new();
    }
    vec![TargetEdit {
        path: trimmed,
        fallback_content: find_fallback_content(fields),
    }]
}
