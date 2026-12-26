use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ReferenceCorpus {
    pub(crate) documents_directory: PathBuf,
    pub(crate) documents: Vec<TextFile>,
    pub(crate) scanned_files: Vec<TextFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TextFile {
    pub(crate) path: PathBuf,
    pub(crate) text: String,
}
