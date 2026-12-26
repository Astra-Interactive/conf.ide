use crate::api::TranscriptRepository;
use crate::model::ThreadKind;
use crate::util::StrExt;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::Path;

pub(crate) struct FileTranscriptRepository;

impl FileTranscriptRepository {
    fn find_type(entry: &Value) -> Option<&str> {
        entry.get("type").and_then(Value::as_str)
    }

    fn is_turn_boundary(entry: &Value) -> bool {
        match Self::find_type(entry) {
            Some("USER_INPUT") => true,
            Some("PLANNER_RESPONSE") => entry.get("content").is_some_and(Value::is_string),
            Some(_) | None => false,
        }
    }

    fn find_response_in(path: &Path) -> Option<String> {
        if !path.is_file() {
            return None;
        }
        let bytes = fs::read(path).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let entry = text
            .split_unicode_lines()
            .rev()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(Self::is_turn_boundary)?;
        let field = entry.get("content")?;
        let content = field.as_str()?;
        let is_response = Self::find_type(&entry) == Some("PLANNER_RESPONSE");
        is_response.then(|| content.to_owned())
    }
}

impl TranscriptRepository for FileTranscriptRepository {
    fn find_thread_kind(&self, path: &str) -> ThreadKind {
        let Ok(transcript) = File::open(path) else {
            return ThreadKind::Unknown;
        };
        let mut head = Vec::new();
        let read = BufReader::new(transcript).read_until(b'\n', &mut head);
        if read.is_err() {
            return ThreadKind::Unknown;
        }
        let text = String::from_utf8_lossy(&head);
        let first_line = text.split('\r').next().unwrap_or_default();
        let Ok(entry) = serde_json::from_str::<Value>(first_line) else {
            return ThreadKind::Unknown;
        };
        let source = entry.get("source").and_then(Value::as_str);
        if source == Some("SYSTEM") && Self::find_type(&entry) == Some("SYSTEM_MESSAGE") {
            return ThreadKind::Subagent;
        }
        ThreadKind::Main
    }

    fn find_last_response(&self, path: &str) -> Option<String> {
        let base = Path::new(path);
        let full = base.with_file_name("transcript_full.jsonl");
        Self::find_response_in(&full).or_else(|| Self::find_response_in(base))
    }
}
