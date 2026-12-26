use crate::wiring::model::{HookEntry, HookFailure};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HookManifest {
    pub(crate) name: String,
    #[serde(rename = "onFailure")]
    pub(crate) on_failure: HookFailure,
    #[serde(default)]
    pub(crate) claude: Vec<HookEntry>,
    #[serde(default)]
    pub(crate) antigravity: Vec<HookEntry>,
    #[serde(default)]
    pub(crate) codex: Vec<HookEntry>,
}
