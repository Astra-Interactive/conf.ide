use crate::agent::model::AgentConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AgentSource {
    pub(crate) config: AgentConfig,
    pub(crate) body: String,
}
