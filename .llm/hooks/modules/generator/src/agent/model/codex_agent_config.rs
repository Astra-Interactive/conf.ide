use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CodexAgentConfig {
    pub(crate) model: Option<String>,
    pub(crate) effort: Option<String>,
    pub(crate) shell: bool,
    pub(crate) scope: Vec<String>,
}
