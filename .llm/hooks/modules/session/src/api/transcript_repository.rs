use std::path::Path;

pub(crate) trait TranscriptRepository: Send + Sync {
    fn find_last_assistant_text(&self, path: &Path) -> Option<String>;
}
