use crate::caller::api::CallerRepository;
use crate::caller::model::{Caller, CallerIdentity};
use crate::git::api::GitRepository;
use crate::git::util::scan_for_amend;
use crate::model::{CommitRequest, Denial, DenialReason};
use std::sync::Arc;

pub(crate) struct InspectCommitUseCase {
    git_repository: Arc<dyn GitRepository>,
    caller_repository: Arc<dyn CallerRepository>,
}

impl InspectCommitUseCase {
    pub(crate) fn new(
        git_repository: Arc<dyn GitRepository>,
        caller_repository: Arc<dyn CallerRepository>,
    ) -> Self {
        Self {
            git_repository,
            caller_repository,
        }
    }

    pub(crate) fn invoke(
        &self,
        request: &CommitRequest,
        command: &str,
        identity: &CallerIdentity,
    ) -> Result<(), Denial> {
        let piece = &request.piece;
        let scanned = scan_for_amend(&request.arguments);
        let is_amend = scanned.map_err(|reason| reason.into_denial(piece))?;
        if command.to_ascii_lowercase().contains("co-authored-by") {
            return Err(DenialReason::CoAuthor.into_denial(piece));
        }
        if is_amend {
            let containing = ["branch", "-r", "--contains", "HEAD"];
            let branches = self
                .git_repository
                .load_output(&request.directory, &containing)
                .map_err(|error| error.into_denial(piece, command))?;
            if !branches.is_empty() {
                return Err(DenialReason::AmendPushed.into_denial(piece));
            }
        }
        let caller = self.caller_repository.load_caller(identity);
        if !caller.may_commit {
            let reason = DenialReason::CommitOutsideAgent {
                agents: Caller::COMMITTING.join(", "),
                caller: caller.description,
            };
            return Err(reason.into_denial(piece));
        }
        Ok(())
    }
}
