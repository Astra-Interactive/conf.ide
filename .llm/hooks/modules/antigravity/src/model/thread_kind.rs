#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ThreadKind {
    Main,
    Subagent,
    Unknown,
}
