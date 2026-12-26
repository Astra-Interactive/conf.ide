use crate::wiring::model::HookManifest;
use crate::wiring::util::{collect_events, collect_matchers};
use serde_json::{Map, Value};
use std::path::Path;

const HOOK_SET: &str = "conf-ide";

pub(crate) fn render_antigravity_hooks(hooks: &[HookManifest], binary_directory: &Path) -> String {
    let entries = || hooks.iter().flat_map(|hook| &hook.antigravity);
    let mut events = Map::new();
    for event in collect_events(entries()) {
        let mut items = Vec::new();
        for matcher in collect_matchers(entries(), event) {
            let commands: Vec<Value> = hooks
                .iter()
                .flat_map(|hook| {
                    hook.collect_antigravity_commands(binary_directory, event, matcher)
                })
                .collect();
            let Some(matcher) = matcher else {
                items.extend(commands);
                continue;
            };
            items.push(Value::Object(Map::from_iter([
                ("matcher".to_owned(), Value::from(matcher)),
                ("hooks".to_owned(), Value::Array(commands)),
            ])));
        }
        events.insert(event.to_owned(), Value::Array(items));
    }
    let hook_sets = Value::Object(Map::from_iter([(
        HOOK_SET.to_owned(),
        Value::Object(events),
    )]));
    format!("{hook_sets:#}\n")
}
