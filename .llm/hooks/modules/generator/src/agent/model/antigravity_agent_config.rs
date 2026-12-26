use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AntigravityAgentConfig {
    pub(crate) model: String,
    pub(crate) tools: Vec<String>,
    #[serde(rename = "inheritMcp")]
    pub(crate) inherit_mcp: bool,
    pub(crate) scope: Vec<String>,
}
