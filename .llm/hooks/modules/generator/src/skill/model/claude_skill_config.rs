use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClaudeSkillConfig {
    #[serde(rename = "argument-hint")]
    pub(crate) argument_hint: Option<String>,
    #[serde(rename = "disable-model-invocation")]
    pub(crate) disable_model_invocation: Option<bool>,
}
