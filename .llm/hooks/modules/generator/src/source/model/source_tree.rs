use crate::agent::model::AgentSource;
use crate::document::model::Document;
use crate::skill::model::SkillSource;
use crate::wiring::model::{HarnessConfig, HookManifest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceTree {
    pub(crate) agents: Vec<AgentSource>,
    pub(crate) skills: Vec<SkillSource>,
    pub(crate) documents: Vec<Document>,
    pub(crate) index: String,
    pub(crate) harness: HarnessConfig,
    pub(crate) hooks: Vec<HookManifest>,
}
