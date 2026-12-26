use crate::model::{SessionId, ThreadKind};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct AgyEvent {
    pub(crate) payload: Value,
    pub(crate) session_id: SessionId,
    pub(crate) working_directory: String,
    pub(crate) project_directory: String,
    pub(crate) thread: ThreadKind,
}
