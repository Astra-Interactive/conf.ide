use crate::agent::model::AntigravityAgentConfig;

impl AntigravityAgentConfig {
    pub(crate) fn collect_tool_lines(&self) -> Vec<String> {
        let inherit = self.inherit_mcp.then(|| "inheritMcp: true".to_owned());
        let heading = (!self.tools.is_empty()).then(|| "tools:".to_owned());
        let tools = self.tools.iter().map(|tool| format!("  - {tool}"));
        inherit.into_iter().chain(heading).chain(tools).collect()
    }
}
