use crate::wiring::model::HookEntry;
use serde_json::{Map, Value};

impl HookEntry {
    pub(crate) fn is_wired_to(&self, event: &str, matcher: Option<&str>) -> bool {
        self.event == event && self.matcher.as_deref() == matcher
    }

    pub(crate) fn to_command_value(&self, command: String) -> Value {
        Value::Object(Map::from_iter([
            ("type".to_owned(), Value::from("command")),
            ("command".to_owned(), Value::from(command)),
            ("timeout".to_owned(), Value::from(self.timeout)),
        ]))
    }
}
