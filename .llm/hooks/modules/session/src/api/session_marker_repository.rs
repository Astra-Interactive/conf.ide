use crate::model::SessionMarkerError;
use conf_hooks_core::model::SafeId;
use std::path::Path;
use std::time::SystemTime;

pub(crate) trait SessionMarkerRepository: Send + Sync {
    fn save_asked(&self, scratch: &Path, session: &SafeId) -> Result<(), SessionMarkerError>;
    fn has_asked(&self, scratch: &Path, session: &SafeId) -> bool;
    fn delete_turn_markers(
        &self,
        scratch: &Path,
        session: &SafeId,
    ) -> Result<(), SessionMarkerError>;
    fn has_dirty_baseline(&self, scratch: &Path, session: &SafeId) -> bool;
    fn save_dirty_baseline(
        &self,
        scratch: &Path,
        session: &SafeId,
        status: &[u8],
    ) -> Result<(), SessionMarkerError>;
    fn load_dirty_baseline(
        &self,
        scratch: &Path,
        session: &SafeId,
    ) -> Result<Vec<u8>, SessionMarkerError>;
    fn find_no_commit_time(&self, scratch: &Path) -> Option<SystemTime>;
    fn save_no_commit(&self, scratch: &Path, reason: &str) -> Result<(), SessionMarkerError>;
    fn delete_no_commit(&self, scratch: &Path) -> Result<(), SessionMarkerError>;
    fn count_stop_blocks(&self, scratch: &Path, session: &SafeId) -> usize;
    fn add_stop_block(
        &self,
        scratch: &Path,
        session: &SafeId,
        moment: SystemTime,
        file_count: usize,
    ) -> Result<(), SessionMarkerError>;
    fn open_window(
        &self,
        scratch: &Path,
        agent: &SafeId,
        session: &SafeId,
        moment: SystemTime,
    ) -> Result<(), SessionMarkerError>;
    fn close_window(
        &self,
        scratch: &Path,
        agent: &SafeId,
        session: &SafeId,
    ) -> Result<(), SessionMarkerError>;
}
