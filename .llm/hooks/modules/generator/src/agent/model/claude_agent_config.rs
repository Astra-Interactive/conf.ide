use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClaudeAgentConfig {
    pub(crate) model: String,
    pub(crate) effort: Option<String>,
    pub(crate) color: String,
    #[serde(rename = "omitClaudeMd")]
    pub(crate) omit_claude_md: Option<bool>,
    pub(crate) tools: Vec<String>,
}
