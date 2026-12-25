use crate::wiring::model::HookEntry;

const EVENT_ORDER: [&str; 6] = [
    "SessionStart",
    "UserPromptSubmit",
    "PreInvocation",
    "PreToolUse",
    "PostToolUse",
    "Stop",
];

pub(crate) fn collect_events<'entry>(
    entries: impl Iterator<Item = &'entry HookEntry>,
) -> Vec<&'entry str> {
    let mut events: Vec<&str> = Vec::new();
    for entry in entries {
        if !events.contains(&entry.event.as_str()) {
            events.push(&entry.event);
        }
    }
    events.sort_by_key(|event| {
        EVENT_ORDER
            .iter()
            .position(|known| known == event)
            .unwrap_or(EVENT_ORDER.len())
    });
    events
}

pub(crate) fn collect_matchers<'entry>(
    entries: impl Iterator<Item = &'entry HookEntry>,
    event: &str,
) -> Vec<Option<&'entry str>> {
    let mut matchers = Vec::new();
    for entry in entries.filter(|entry| entry.event == event) {
        if !matchers.contains(&entry.matcher.as_deref()) {
            matchers.push(entry.matcher.as_deref());
        }
    }
    matchers
}
