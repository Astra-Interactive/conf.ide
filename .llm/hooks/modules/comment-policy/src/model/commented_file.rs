#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CommentedFile {
    pub(crate) path: String,
    pub(crate) comment_lines: usize,
}
