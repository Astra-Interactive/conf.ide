use crate::skill::model::ClaudeSkillConfig;
use indexmap::IndexMap;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SkillConfig {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) version: Option<String>,
    pub(crate) license: Option<String>,
    #[serde(default)]
    pub(crate) metadata: IndexMap<String, String>,
    pub(crate) claude: Option<ClaudeSkillConfig>,
}
