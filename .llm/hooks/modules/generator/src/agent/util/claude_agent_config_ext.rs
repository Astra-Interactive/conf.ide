use crate::agent::model::ClaudeAgentConfig;

impl ClaudeAgentConfig {
    pub(crate) fn collect_model_lines(&self) -> Vec<String> {
        let effort = self
            .effort
            .as_ref()
            .map(|effort| format!("effort: {effort}"));
        let omitted = self
            .omit_claude_md
            .map(|is_omitted| format!("omitClaudeMd: {is_omitted}"));
        [Some(format!("model: {}", self.model)), effort, omitted]
            .into_iter()
            .flatten()
            .chain([format!("color: {}", self.color)])
            .collect()
    }
}
