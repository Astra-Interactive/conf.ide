#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HookOutcome {
    Pass,
    Block { reason: String },
    Context { event_name: String, text: String },
    Output { text: String },
    Failure { reason: Option<String> },
}
