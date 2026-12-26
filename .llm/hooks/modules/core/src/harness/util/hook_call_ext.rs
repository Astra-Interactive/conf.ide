use crate::harness::model::HookCall;
use crate::model::SafeId;
use serde_json::Value;

impl HookCall {
    pub fn find_text(&self, pointer: &str) -> Option<String> {
        let text = match self.payload.pointer(pointer)? {
            Value::Null | Value::Bool(false) => return None,
            Value::String(text) => text.replace('\0', ""),
            other => format!("{other:#}"),
        };
        let trimmed = text.trim_end_matches('\n');
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    pub fn find_string(&self, pointer: &str) -> Option<&str> {
        self.payload.pointer(pointer)?.as_str()
    }

    pub fn find_session(&self) -> Option<SafeId> {
        let session = self.find_text("/session_id")?;
        Some(SafeId::from(session.as_str()))
    }

    pub fn is_absent_or(&self, pointer: &str, expected: &str) -> bool {
        self.find_text(pointer).is_none_or(|text| text == expected)
    }
}
