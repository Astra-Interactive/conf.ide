use crate::agent::model::CodexAgentConfig;
use crate::output::util::quote_text;

impl CodexAgentConfig {
    pub(crate) fn collect_model_lines(&self) -> Vec<String> {
        let model = self
            .model
            .as_deref()
            .map(|model| format!("model = {}", quote_text(model)));
        let effort = self
            .effort
            .as_deref()
            .map(|effort| format!("model_reasoning_effort = {}", quote_text(effort)));
        model.into_iter().chain(effort).collect()
    }
}
