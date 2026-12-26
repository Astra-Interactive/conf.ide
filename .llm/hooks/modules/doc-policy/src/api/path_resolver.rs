use std::path::{Path, PathBuf};

pub(crate) trait PathResolver: Send + Sync {
    fn resolve_real_path(&self, path: &Path) -> PathBuf;
    fn has_entry(&self, path: &Path) -> bool;
    fn is_regular_file(&self, path: &Path) -> bool;
}
