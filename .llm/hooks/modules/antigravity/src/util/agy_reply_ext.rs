use crate::model::AgyReply;
use serde_json::Value;

impl AgyReply {
    pub(crate) fn to_protocol_text(&self) -> String {
        let quote = |text: &str| Value::from(text).to_string();
        match self {
            AgyReply::Empty => "{}".to_owned(),
            AgyReply::Allow => r#"{"decision": "allow"}"#.to_owned(),
            AgyReply::Deny { reason } => {
                format!(r#"{{"decision": "deny", "reason": {}}}"#, quote(reason))
            }
            AgyReply::Continue { reason } => {
                format!(r#"{{"decision": "continue", "reason": {}}}"#, quote(reason))
            }
            AgyReply::Inject { note } => format!(
                r#"{{"injectSteps": [{{"systemMessage": {{"systemMessage": {}}}}}]}}"#,
                quote(note)
            ),
        }
    }
}
