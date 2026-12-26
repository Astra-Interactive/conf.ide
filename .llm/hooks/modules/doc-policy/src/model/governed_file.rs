#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GovernedFile {
    pub(crate) display_path: String,
    pub(crate) documents: Vec<String>,
}
