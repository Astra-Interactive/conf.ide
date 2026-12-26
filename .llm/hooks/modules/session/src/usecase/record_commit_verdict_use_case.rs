use crate::api::SessionMarkerRepository;
use crate::model::{CommitVerdict, VerdictError};
use crate::util::find_commit_verdict;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct RecordCommitVerdictUseCase {
    marker_repository: Arc<dyn SessionMarkerRepository>,
}

impl RecordCommitVerdictUseCase {
    pub(crate) fn new(marker_repository: Arc<dyn SessionMarkerRepository>) -> Self {
        Self { marker_repository }
    }

    pub(crate) fn invoke(&self, scratch: &Path, prompt: &str) -> Result<(), VerdictError> {
        match find_commit_verdict(prompt)? {
            None => Ok(()),
            Some(CommitVerdict::Refused { line }) => {
                let reason = format!("user: {line}\n");
                Ok(self.marker_repository.save_no_commit(scratch, &reason)?)
            }
            Some(CommitVerdict::Requested) => {
                Ok(self.marker_repository.delete_no_commit(scratch)?)
            }
        }
    }
}
