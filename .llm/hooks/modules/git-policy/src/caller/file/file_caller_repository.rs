use crate::caller::api::CallerRepository;
use crate::caller::model::{Caller, CallerIdentity};
use crate::caller::util::{resolve_agent_caller, resolve_window_caller};
use conf_hooks_core::clock::api::Clock;
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(crate) struct FileCallerRepository {
    scratch_directory: Arc<dyn ScratchDirectory>,
    clock: Arc<dyn Clock>,
}

impl FileCallerRepository {
    pub(crate) fn new(scratch_directory: Arc<dyn ScratchDirectory>, clock: Arc<dyn Clock>) -> Self {
        Self {
            scratch_directory,
            clock,
        }
    }

    fn is_open(&self, marker: &Path) -> bool {
        let Ok(modified) = fs::metadata(marker).and_then(|metadata| metadata.modified()) else {
            return false;
        };
        let age = self.clock.now().duration_since(modified);
        !age.is_ok_and(|age| age >= Self::WINDOW_LIFETIME)
    }

    fn collect_open_windows(&self, identity: &CallerIdentity) -> Vec<&'static str> {
        let Some(session) = &identity.session else {
            return Vec::new();
        };
        let Ok(scratch) = self.scratch_directory.open(&identity.directory) else {
            return Vec::new();
        };
        let pushing_only = Caller::PUSHING
            .into_iter()
            .filter(|name| !Caller::COMMITTING.contains(name));
        Caller::COMMITTING
            .into_iter()
            .chain(pushing_only)
            .filter(|name| self.is_open(&scratch.join(format!("window-{name}-{session}"))))
            .collect()
    }

    const WINDOW_LIFETIME: Duration = Duration::from_hours(2);
}

impl CallerRepository for FileCallerRepository {
    fn load_caller(&self, identity: &CallerIdentity) -> Caller {
        if let Some(agent) = &identity.agent_type {
            return resolve_agent_caller(agent);
        }
        resolve_window_caller(&self.collect_open_windows(identity))
    }
}
