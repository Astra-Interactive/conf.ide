#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum CommitVerdict {
    Refused { line: String },
    Requested,
}
