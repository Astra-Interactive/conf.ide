use crate::reference::api::ReferenceRepository;
use crate::reference::model::ReferenceError;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) struct CheckReferencesUseCase {
    reference_repository: Arc<dyn ReferenceRepository>,
}

impl CheckReferencesUseCase {
    pub(crate) fn new(reference_repository: Arc<dyn ReferenceRepository>) -> Self {
        Self {
            reference_repository,
        }
    }

    pub(crate) fn invoke(
        &self,
        root: &Path,
        extra_paths: &[PathBuf],
    ) -> Result<Vec<String>, ReferenceError> {
        let corpus = self.reference_repository.load_corpus(root, extra_paths)?;
        if corpus.documents.is_empty() {
            return Err(ReferenceError::NoDocuments {
                path: corpus.documents_directory,
            });
        }
        corpus.collect_reference_problems()
    }
}
