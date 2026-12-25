use crate::git::api::GitClient;
use crate::git::model::GitEnvironment;
use crate::scratch::api::ScratchDirectory;
use crate::scratch::model::ScratchError;
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{env, fs};

pub(crate) struct FileScratchDirectory {
    git_client: Arc<dyn GitClient>,
}

impl FileScratchDirectory {
    pub(crate) fn new(git_client: Arc<dyn GitClient>) -> Self {
        Self { git_client }
    }

    fn load_top_level(&self, directory: &Path) -> Result<Vec<u8>, ScratchError> {
        let arguments = ["rev-parse", "--show-toplevel"];
        let output = self
            .git_client
            .run(directory, GitEnvironment::Inherited, &arguments)?;
        let is_success = output.is_success();
        let mut top_level = output.stdout;
        while top_level.ends_with(b"\n") {
            top_level.pop();
        }
        if !is_success || top_level.is_empty() {
            return Err(ScratchError::OutsideRepository {
                directory: directory.to_path_buf(),
            });
        }
        Ok(top_level)
    }

    fn resolve_path(top_level: &[u8]) -> PathBuf {
        let base = env::var_os("TMPDIR")
            .filter(|directory| !directory.is_empty())
            .map_or_else(
                || Self::FALLBACK_BASE.to_owned(),
                |directory| directory.to_string_lossy().into_owned(),
            );
        let root = base.strip_suffix('/').unwrap_or(&base);
        let repository = Sha1::digest(top_level);
        PathBuf::from(format!("{root}/conf-ide/{repository:x}"))
    }

    const FALLBACK_BASE: &str = "/tmp";
}

impl ScratchDirectory for FileScratchDirectory {
    fn open(&self, directory: &Path) -> Result<PathBuf, ScratchError> {
        let path = Self::resolve_path(&self.load_top_level(directory)?);
        match fs::create_dir_all(&path) {
            Ok(()) => Ok(path),
            Err(error) => Err(ScratchError::Create {
                path,
                source: error.into(),
            }),
        }
    }
}
