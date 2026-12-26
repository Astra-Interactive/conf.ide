use crate::model::SourceLanguage;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SourceFile {
    pub(crate) path: PathBuf,
    pub(crate) language: SourceLanguage,
    pub(crate) content: String,
}
