use crate::wiring::model::HookManifest;
use crate::wiring::util::{collect_events, collect_matchers};
use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::path::Path;

pub(crate) fn render_settings(
    env: &IndexMap<String, String>,
    hooks: &[HookManifest],
    binary_directory: &Path,
) -> String {
    let entries = || hooks.iter().flat_map(|hook| &hook.claude);
    let mut events = Map::new();
    for event in collect_events(entries()) {
        let mut groups = Vec::new();
        for matcher in collect_matchers(entries(), event) {
            let commands = hooks
                .iter()
                .flat_map(|hook| hook.collect_claude_commands(binary_directory, event, matcher))
                .collect();
            let matcher_field = matcher.map(|matcher| ("matcher".to_owned(), Value::from(matcher)));
            let group = matcher_field
                .into_iter()
                .chain([("hooks".to_owned(), Value::Array(commands))]);
            groups.push(Value::Object(Map::from_iter(group)));
        }
        events.insert(event.to_owned(), Value::Array(groups));
    }
    let environment: Map<String, Value> = env
        .iter()
        .map(|(key, value)| (key.clone(), Value::from(value.as_str())))
        .collect();
    let settings = Value::Object(Map::from_iter([
        ("env".to_owned(), Value::Object(environment)),
        ("hooks".to_owned(), Value::Object(events)),
    ]));
    format!("{settings:#}\n")
}
