use crate::api::SessionMarkerRepository;
use crate::model::SessionMarkerError;
use conf_hooks_core::git::api::GitClient;
use conf_hooks_core::git::model::GitEnvironment;
use conf_hooks_core::model::SafeId;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct RecordDirtyBaselineUseCase {
    marker_repository: Arc<dyn SessionMarkerRepository>,
    git_client: Arc<dyn GitClient>,
}

impl RecordDirtyBaselineUseCase {
    pub(crate) fn new(
        marker_repository: Arc<dyn SessionMarkerRepository>,
        git_client: Arc<dyn GitClient>,
    ) -> Self {
        Self {
            marker_repository,
            git_client,
        }
    }

    pub(crate) fn invoke(
        &self,
        scratch: &Path,
        session: &SafeId,
        directory: &Path,
    ) -> Result<(), SessionMarkerError> {
        if self.marker_repository.has_dirty_baseline(scratch, session) {
            return Ok(());
        }
        let arguments = ["status", "--porcelain=v1", "-uall", "-z"];
        let status = self
            .git_client
            .run(directory, GitEnvironment::Inherited, &arguments);
        let Ok(output) = status else {
            return Ok(());
        };
        if !output.is_success() {
            return Ok(());
        }
        self.marker_repository
            .save_dirty_baseline(scratch, session, &output.stdout)
    }
}
