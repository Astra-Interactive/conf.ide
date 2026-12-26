use crate::model::SourceFile;
use std::path::Path;

pub(crate) trait SourceFileRepository: Send + Sync {
    fn read_text(&self, path: &Path) -> Option<String>;
    fn load_directory_sources(&self, directory: &Path) -> Vec<SourceFile>;
}
