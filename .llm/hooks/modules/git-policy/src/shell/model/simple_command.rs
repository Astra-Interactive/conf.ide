#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SimpleCommand {
    pub(crate) words: Vec<String>,
    pub(crate) assigned: Vec<String>,
    pub(crate) is_wrapped: bool,
    pub(crate) has_redirection: bool,
    pub(crate) has_tokenize_error: bool,
    pub(crate) herestrings: Vec<String>,
}
