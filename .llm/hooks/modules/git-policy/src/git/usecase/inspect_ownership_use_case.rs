use crate::git::api::GitRepository;
use crate::git::model::TrackingRef;
use crate::git::util::{find_author_email, is_protected_branch};
use crate::model::{Denial, DenialReason, OwnershipRequest};
use std::sync::Arc;

pub(crate) struct InspectOwnershipUseCase {
    git_repository: Arc<dyn GitRepository>,
}

impl InspectOwnershipUseCase {
    pub(crate) fn new(git_repository: Arc<dyn GitRepository>) -> Self {
        Self { git_repository }
    }

    fn load_lines(
        &self,
        request: &OwnershipRequest,
        command: &str,
        arguments: &[&str],
        is_absent_allowed: bool,
    ) -> Result<Vec<String>, Denial> {
        self.git_repository
            .load_lines(&request.directory, arguments, is_absent_allowed)
            .map_err(|error| error.into_denial(&request.piece, command))
    }

    fn load_tracking(
        &self,
        request: &OwnershipRequest,
        command: &str,
    ) -> Result<Vec<TrackingRef>, Denial> {
        let prefix = format!("refs/remotes/{}/", request.remote);
        let format = "--format=%(objectname) %(refname)";
        let lookup = ["for-each-ref", format, prefix.as_str()];
        let lines = self.load_lines(request, command, &lookup, false)?;
        let tracking = lines.iter().filter_map(|line| {
            let (commit, reference) = line.split_once(' ')?;
            let name = reference.strip_prefix(&prefix)?;
            Some(TrackingRef {
                name: name.to_owned(),
                commit: commit.to_owned(),
            })
        });
        Ok(tracking.collect())
    }

    fn load_own_emails(
        &self,
        request: &OwnershipRequest,
        command: &str,
    ) -> Result<Vec<String>, Denial> {
        let mut emails = Vec::new();
        for key in ["user.email", "guard.email"] {
            let lookup = ["config", "--get-all", key];
            let lines = self.load_lines(request, command, &lookup, true)?;
            emails.extend(lines.iter().map(|email| email.to_lowercase()));
        }
        Ok(emails)
    }

    fn load_author_email(
        &self,
        request: &OwnershipRequest,
        command: &str,
        commit: &str,
    ) -> Result<String, Denial> {
        let lookup = ["cat-file", "commit", commit];
        let lines = self.load_lines(request, command, &lookup, false)?;
        Ok(find_author_email(&lines).unwrap_or_default())
    }

    fn load_first_commit(
        &self,
        request: &OwnershipRequest,
        command: &str,
        tip: &str,
        bases: &[&str],
    ) -> Result<Option<String>, Denial> {
        if bases.is_empty() {
            return Ok(None);
        }
        let lookup: Vec<&str> = ["rev-list", "--reverse", "--first-parent", tip, "--not"]
            .into_iter()
            .chain(bases.iter().copied())
            .collect();
        let commits = self.load_lines(request, command, &lookup, false)?;
        Ok(commits.into_iter().next())
    }

    pub(crate) fn invoke(&self, request: &OwnershipRequest, command: &str) -> Result<(), Denial> {
        let tracking = self.load_tracking(request, command)?;
        let bases: Vec<&str> = tracking
            .iter()
            .filter(|reference| is_protected_branch(&reference.name, &request.heads))
            .map(|reference| reference.commit.as_str())
            .collect();
        let own_emails = self.load_own_emails(request, command)?;
        for name in &request.names {
            let Some(tip) = tracking.iter().find(|reference| reference.name == *name) else {
                continue;
            };
            let tip_author = self.load_author_email(request, command, &tip.commit)?;
            if own_emails.contains(&tip_author) {
                continue;
            }
            let remote = request.remote.clone();
            let first = self.load_first_commit(request, command, &tip.commit, &bases)?;
            let Some(first) = first else {
                let name = name.clone();
                let reason = if bases.is_empty() {
                    DenialReason::NoProtectedBase { name, remote }
                } else {
                    DenialReason::NoOwnCommits { name, remote }
                };
                return Err(reason.into_denial(&request.piece));
            };
            let first_author = self.load_author_email(request, command, &first)?;
            if !own_emails.contains(&first_author) {
                let name = name.clone();
                let reason = DenialReason::ForeignBranch { name, remote };
                return Err(reason.into_denial(&request.piece));
            }
        }
        Ok(())
    }
}
