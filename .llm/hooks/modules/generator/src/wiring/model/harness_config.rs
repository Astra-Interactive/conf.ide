use indexmap::IndexMap;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HarnessConfig {
    pub(crate) claude: ClaudeHarness,
    pub(crate) codex: AgentHarness,
    pub(crate) antigravity: AgentHarness,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClaudeHarness {
    pub(crate) env: IndexMap<String, String>,
    #[serde(default, rename = "mcpAliases")]
    pub(crate) mcp_aliases: IndexMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AgentHarness {
    #[serde(rename = "editTool")]
    pub(crate) edit_tool: String,
    #[serde(rename = "guardsIntro")]
    pub(crate) guards_intro: String,
}
