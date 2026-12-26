use crate::agent::model::{
    AgentGuards, AntigravityAgentConfig, ClaudeAgentConfig, CodexAgentConfig,
};
use indexmap::IndexMap;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AgentConfig {
    pub(crate) name: String,
    pub(crate) description: String,
    #[serde(default)]
    pub(crate) skills: Vec<String>,
    pub(crate) guards: Option<AgentGuards>,
    #[serde(default)]
    pub(crate) mcp: IndexMap<String, Vec<String>>,
    pub(crate) claude: ClaudeAgentConfig,
    pub(crate) codex: CodexAgentConfig,
    pub(crate) antigravity: AntigravityAgentConfig,
}
