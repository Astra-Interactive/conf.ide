use crate::api::DirectoryProbe;
use std::path::Path;

pub(crate) struct FileDirectoryProbe;

impl DirectoryProbe for FileDirectoryProbe {
    fn is_directory(&self, path: &str) -> bool {
        Path::new(path).is_dir()
    }
}
