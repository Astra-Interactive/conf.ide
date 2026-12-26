#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Heredoc {
    pub(crate) word: String,
    pub(crate) strips_tabs: bool,
    pub(crate) is_quoted: bool,
}
