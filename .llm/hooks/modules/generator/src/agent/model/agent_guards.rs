use crate::agent::model::ShellMode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AgentGuards {
    pub(crate) edits: Option<EditGuard>,
    pub(crate) shell: Option<ShellMode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum EditGuard {
    Blocked,
}
