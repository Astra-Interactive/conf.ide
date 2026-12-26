use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GoverningDocument {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) globs: Vec<String>,
}
