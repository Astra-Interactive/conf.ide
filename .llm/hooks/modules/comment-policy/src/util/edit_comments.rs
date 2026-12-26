use crate::model::CommentedFile;
use serde_json::{Map, Value};

const SOURCE_EXTENSIONS: [&str; 3] = [".kt", ".kts", ".rs"];
const PATCHED_FILE_PREFIXES: [&str; 2] = ["*** Update File: ", "*** Add File: "];
const PATCH_KEYS: [&str; 3] = ["command", "patch", "input"];
const ADDED_KEYS: [&str; 2] = ["content", "new_string"];

fn is_source_path(path: &str) -> bool {
    SOURCE_EXTENSIONS
        .iter()
        .any(|extension| path.ends_with(extension))
}

fn is_shell_space(symbol: char) -> bool {
    symbol.is_whitespace() && symbol != '\u{85}'
}

fn is_awk_space(symbol: char) -> bool {
    matches!(symbol, '\t'..='\r' | ' ' | '\u{a0}')
}

fn opens_comment(code: &str) -> bool {
    code.starts_with("//") || code.starts_with("/**")
}

fn is_edited_comment(line: &str) -> bool {
    let code = line.trim_start_matches(is_shell_space);
    let star_tail = code.strip_prefix('*');
    opens_comment(code) || star_tail.is_some_and(|tail| tail.starts_with(is_shell_space))
}

fn is_patched_comment(line: &str) -> bool {
    let code = line.trim_start_matches(is_awk_space);
    let star_tail = code.strip_prefix('*');
    opens_comment(code) || star_tail.is_some_and(|tail| tail.starts_with(is_awk_space))
}

fn find_present<'a>(input: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter()
        .filter_map(|key| input.get(*key))
        .find(|value| !matches!(value, Value::Null | Value::Bool(false)))
}

fn find_edit_text(edit: &Value) -> Option<&str> {
    if !matches!(edit, Value::Null | Value::Object(_)) {
        return None;
    }
    match edit.get("new_string") {
        Some(Value::Array(_) | Value::Object(_)) => None,
        text => Some(text.and_then(Value::as_str).unwrap_or_default()),
    }
}

fn find_joined_edits(edits: Option<&Value>) -> Option<String> {
    let edits: Vec<&Value> = match edits {
        None | Some(Value::Null | Value::Bool(false)) => Vec::new(),
        Some(Value::Array(edits)) => edits.iter().collect(),
        Some(Value::Object(edits)) => edits.values().collect(),
        Some(_) => return None,
    };
    let texts: Option<Vec<&str>> = edits.into_iter().map(find_edit_text).collect();
    Some(texts?.join("\n"))
}

fn find_added_text(input: &Map<String, Value>) -> Option<String> {
    match find_present(input, &ADDED_KEYS) {
        Some(added) => added.as_str().map(str::to_owned),
        None => find_joined_edits(input.get("edits")),
    }
}

pub(crate) fn find_edit_comments(path: &str, input: Option<&Value>) -> Option<CommentedFile> {
    if !is_source_path(path) {
        return None;
    }
    let fields = input.and_then(Value::as_object)?;
    let text = find_added_text(fields)?;
    let added = text.replace('\0', "");
    let comment_lines = added
        .trim_end_matches('\n')
        .split('\n')
        .filter(|line| is_edited_comment(line))
        .count();
    (comment_lines > 0).then(|| CommentedFile {
        path: path.to_owned(),
        comment_lines,
    })
}

fn compute_awk_bucket(path: &str) -> u32 {
    let hash = path.bytes().fold(0_u32, |hash, byte| {
        let signed = i32::from(byte.cast_signed());
        hash.wrapping_mul(31).wrapping_add_signed(signed)
    });
    hash % 50
}

pub(crate) fn count_patch_comments(input: Option<&Value>) -> Vec<CommentedFile> {
    let patch = input
        .and_then(Value::as_object)
        .and_then(|input| find_present(input, &PATCH_KEYS))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .replace('\0', "");
    let mut commented_lines: Vec<&str> = Vec::new();
    let mut path = "";
    for line in patch.trim_end_matches('\n').split('\n') {
        let mut prefixes = PATCHED_FILE_PREFIXES.iter();
        if let Some(patched) = prefixes.find_map(|prefix| line.strip_prefix(prefix)) {
            path = patched;
            continue;
        }
        let added = line.strip_prefix('+').filter(|_| is_source_path(path));
        if added.is_some_and(is_patched_comment) {
            commented_lines.push(path);
        }
    }
    let mut paths: Vec<&str> = Vec::new();
    for commented in &commented_lines {
        if !paths.contains(commented) {
            paths.push(commented);
        }
    }
    paths.reverse();
    paths.sort_by_key(|path| compute_awk_bucket(path));
    let files = paths.into_iter().map(|path| CommentedFile {
        path: path.to_owned(),
        comment_lines: commented_lines.iter().filter(|line| **line == path).count(),
    });
    files.collect()
}
