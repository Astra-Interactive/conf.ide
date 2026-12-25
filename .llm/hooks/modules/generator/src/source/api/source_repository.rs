use crate::source::model::{SourceError, SourceTree};
use std::path::Path;

pub(crate) trait SourceRepository: Send + Sync {
    fn load_source_tree(&self, root: &Path) -> Result<SourceTree, SourceError>;
}
