use crate::reference::model::{ReferenceCorpus, ReferenceError};
use std::path::{Path, PathBuf};

pub(crate) trait ReferenceRepository: Send + Sync {
    fn load_corpus(
        &self,
        root: &Path,
        extra_paths: &[PathBuf],
    ) -> Result<ReferenceCorpus, ReferenceError>;
}
