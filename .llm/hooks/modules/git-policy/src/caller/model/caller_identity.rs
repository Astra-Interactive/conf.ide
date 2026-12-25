use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CallerIdentity {
    pub(crate) agent_type: Option<String>,
    pub(crate) directory: PathBuf,
    pub(crate) session: Option<String>,
}
