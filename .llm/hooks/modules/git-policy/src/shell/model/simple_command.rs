#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SimpleCommand {
    pub(crate) words: Vec<String>,
    pub(crate) assigned: Vec<String>,
    pub(crate) is_wrapped: bool,
    pub(crate) herestrings: Vec<String>,
}
