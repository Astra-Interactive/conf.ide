use crate::model::ThreadKind;

pub(crate) trait TranscriptRepository: Send + Sync {
    fn find_thread_kind(&self, path: &str) -> ThreadKind;
    fn find_last_response(&self, path: &str) -> Option<String>;
}
