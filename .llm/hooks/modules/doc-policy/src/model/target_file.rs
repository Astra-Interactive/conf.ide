use crate::model::MatchMode;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TargetFile {
    pub(crate) path: PathBuf,
    pub(crate) working_directory: PathBuf,
    pub(crate) mode: MatchMode,
}
