use std::path::PathBuf;

pub trait Installation: Send + Sync {
    fn find_binary_directory(&self) -> Option<PathBuf>;
    fn find_source_root(&self) -> Option<PathBuf>;
}
