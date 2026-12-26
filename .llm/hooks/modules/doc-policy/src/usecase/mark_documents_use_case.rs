use crate::api::DocumentMarkerRepository;
use crate::model::DocMarkerError;
use conf_hooks_core::model::SafeId;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct MarkDocumentsUseCase {
    marker_repository: Arc<dyn DocumentMarkerRepository>,
}

impl MarkDocumentsUseCase {
    pub(crate) fn new(marker_repository: Arc<dyn DocumentMarkerRepository>) -> Self {
        Self { marker_repository }
    }

    pub(crate) fn invoke(
        &self,
        state: &Path,
        agent: &SafeId,
        documents: &[String],
    ) -> Result<Vec<String>, DocMarkerError> {
        documents
            .iter()
            .map(|document| {
                let name = format!("{agent}--{document}");
                let added = self.marker_repository.add_marker(state, &name)?;
                Ok(added.then(|| document.clone()))
            })
            .filter_map(Result::transpose)
            .collect()
    }
}
