use crate::skill::model::SkillConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SkillSource {
    pub(crate) directory: String,
    pub(crate) config: SkillConfig,
    pub(crate) body: String,
    pub(crate) supporting_entries: Vec<String>,
}
