use crate::api::TranscriptRepository;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(crate) struct FileTranscriptRepository;

impl FileTranscriptRepository {
    fn find_block_text(block: &Value) -> Option<&str> {
        match block.get("text") {
            None => Some(""),
            Some(text) => text.as_str(),
        }
    }

    fn find_entry_text(entry: &Value) -> Option<String> {
        match entry.pointer("/message/content")? {
            Value::String(text) => Some(text.clone()),
            Value::Array(blocks) => blocks
                .iter()
                .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
                .map(Self::find_block_text)
                .collect(),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => None,
        }
    }

    fn is_assistant_entry(entry: &Value) -> bool {
        entry.get("type").and_then(Value::as_str) == Some("assistant")
    }
}

impl TranscriptRepository for FileTranscriptRepository {
    fn find_last_assistant_text(&self, path: &Path) -> Option<String> {
        let bytes = fs::read(path).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let entry = text
            .rsplit(['\n', '\r'])
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(Self::is_assistant_entry)?;
        Self::find_entry_text(&entry)
    }
}
