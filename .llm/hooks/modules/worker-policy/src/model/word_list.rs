#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct WordList {
    pub(crate) words: Vec<String>,
    pub(crate) here_strings: Vec<String>,
}
