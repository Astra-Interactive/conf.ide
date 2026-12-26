use crate::model::NoteError;
use conf_hooks_core::model::SafeId;
use std::path::Path;

pub(crate) trait NoteRepository: Send + Sync {
    fn has_prompt(&self, scratch: &Path, session: &SafeId, prompt: &str) -> bool;
    fn save_prompt(&self, scratch: &Path, session: &SafeId, prompt: &str) -> Result<(), NoteError>;
    fn find_notes(&self, scratch: &Path, session: &SafeId) -> Option<String>;
    fn delete_notes(&self, scratch: &Path, session: &SafeId) -> Result<(), NoteError>;
    fn add_comment_note(
        &self,
        scratch: &Path,
        session: &SafeId,
        note: &str,
    ) -> Result<(), NoteError>;
    fn add_util_note(
        &self,
        scratch: &Path,
        session: &SafeId,
        file_path: &str,
        note: &str,
    ) -> Result<(), NoteError>;
}
