#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum AgyReply {
    Empty,
    Allow,
    Deny { reason: String },
    Continue { reason: String },
    Inject { note: String },
}
