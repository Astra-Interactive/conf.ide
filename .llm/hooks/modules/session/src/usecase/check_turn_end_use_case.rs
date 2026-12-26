use crate::api::{SessionMarkerRepository, TranscriptRepository};
use crate::model::{SessionMarkerError, TurnEnd, TurnRequest};
use crate::util::{StrExt, split_status_paths};
use conf_hooks_core::clock::api::Clock;
use conf_hooks_core::git::api::GitClient;
use conf_hooks_core::git::model::GitEnvironment;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(crate) struct CheckTurnEndUseCase {
    marker_repository: Arc<dyn SessionMarkerRepository>,
    transcript_repository: Arc<dyn TranscriptRepository>,
    git_client: Arc<dyn GitClient>,
    clock: Arc<dyn Clock>,
}

impl CheckTurnEndUseCase {
    pub(crate) fn new(
        marker_repository: Arc<dyn SessionMarkerRepository>,
        transcript_repository: Arc<dyn TranscriptRepository>,
        git_client: Arc<dyn GitClient>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            marker_repository,
            transcript_repository,
            git_client,
            clock,
        }
    }

    fn check_live_no_commit(&self, scratch: &Path) -> Result<bool, SessionMarkerError> {
        let Some(written_at) = self.marker_repository.find_no_commit_time(scratch) else {
            return Ok(false);
        };
        let age = self.clock.now().duration_since(written_at);
        let is_live = age.map_or(true, |age| {
            age.as_secs() <= Self::NO_COMMIT_LIFETIME.as_secs()
        });
        if is_live {
            return Ok(true);
        }
        self.marker_repository.delete_no_commit(scratch)?;
        Ok(false)
    }

    fn is_exempt(&self, request: &TurnRequest) -> bool {
        let scratch = request.scratch.as_path();
        let session = &request.session;
        if self.marker_repository.has_asked(scratch, session) {
            return true;
        }
        if !self.marker_repository.has_dirty_baseline(scratch, session) {
            return true;
        }
        let block_count = self.marker_repository.count_stop_blocks(scratch, session);
        block_count >= Self::MAX_BLOCKS
    }

    fn is_question_or_unreadable(&self, request: &TurnRequest) -> bool {
        let message = request.last_message.clone().or_else(|| {
            let transcript = request.transcript.as_deref()?;
            self.transcript_repository
                .find_last_assistant_text(transcript)
        });
        message.is_none_or(|text| text.trim_unicode_end().ends_with('?'))
    }

    fn format_files(names: &[String]) -> String {
        let shown = names.iter().take(Self::LISTED_FILES);
        let listed = shown.map(String::as_str).collect::<Vec<_>>().join(", ");
        if names.len() <= Self::LISTED_FILES {
            return listed;
        }
        format!("{listed}, and {} more", names.len() - Self::LISTED_FILES)
    }

    fn check_changes(&self, request: &TurnRequest) -> TurnEnd {
        if self.is_exempt(request) || self.is_question_or_unreadable(request) {
            return TurnEnd::Allowed;
        }
        let scratch = request.scratch.as_path();
        let session = &request.session;
        let baseline = match self.marker_repository.load_dirty_baseline(scratch, session) {
            Ok(baseline) => baseline,
            Err(error) => {
                return TurnEnd::Failed {
                    reason: error.to_string(),
                };
            }
        };
        let arguments = ["status", "--porcelain=v1", "-uall", "-z"];
        let status = self
            .git_client
            .run(&request.directory, GitEnvironment::Inherited, &arguments);
        let Ok(output) = status else {
            return TurnEnd::Allowed;
        };
        if !output.is_success() {
            return TurnEnd::Allowed;
        }
        let mut seen: HashSet<&[u8]> = split_status_paths(&baseline).into_iter().collect();
        let names: Vec<String> = split_status_paths(&output.stdout)
            .into_iter()
            .filter(|path| seen.insert(path))
            .map(|path| String::from_utf8_lossy(path).into_owned())
            .collect();
        if names.is_empty() {
            return TurnEnd::Allowed;
        }
        let moment = self.clock.now();
        let added = self
            .marker_repository
            .add_stop_block(scratch, session, moment, names.len());
        match added {
            Ok(()) => TurnEnd::Blocked {
                listed_files: Self::format_files(&names),
                warning: None,
            },
            Err(error) => TurnEnd::Failed {
                reason: error.to_string(),
            },
        }
    }

    pub(crate) fn invoke(&self, request: &TurnRequest) -> TurnEnd {
        match self.check_live_no_commit(&request.scratch) {
            Ok(true) => TurnEnd::Allowed,
            Ok(false) => self.check_changes(request),
            Err(error) => self.check_changes(request).with_failure(error.to_string()),
        }
    }

    const NO_COMMIT_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);
    const MAX_BLOCKS: usize = 3;
    const LISTED_FILES: usize = 50;
}
