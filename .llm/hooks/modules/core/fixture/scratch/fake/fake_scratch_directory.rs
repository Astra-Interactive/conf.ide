use crate::scratch::api::ScratchDirectory;
use crate::scratch::model::ScratchError;
use std::path::{Path, PathBuf};

pub struct FakeScratchDirectory {
    path: PathBuf,
}

impl FakeScratchDirectory {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ScratchDirectory for FakeScratchDirectory {
    fn open(&self, _directory: &Path) -> Result<PathBuf, ScratchError> {
        Ok(self.path.clone())
    }
}
