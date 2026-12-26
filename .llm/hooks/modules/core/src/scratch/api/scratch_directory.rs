use crate::scratch::model::ScratchError;
use std::path::{Path, PathBuf};

pub trait ScratchDirectory: Send + Sync {
    fn open(&self, directory: &Path) -> Result<PathBuf, ScratchError>;
}
