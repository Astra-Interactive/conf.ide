use conf_hooks_core::model::SafeId;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TurnRequest {
    pub(crate) scratch: PathBuf,
    pub(crate) session: SafeId,
    pub(crate) directory: PathBuf,
    pub(crate) last_message: Option<String>,
    pub(crate) transcript: Option<PathBuf>,
}
