use crate::model::ShellWord;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ShellPart {
    pub(crate) text: String,
    pub(crate) words: Vec<ShellWord>,
    pub(crate) is_followed_by_and: bool,
}
