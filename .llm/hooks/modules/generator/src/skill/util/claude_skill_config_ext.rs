use crate::output::util::quote_text;
use crate::skill::model::ClaudeSkillConfig;

impl ClaudeSkillConfig {
    pub(crate) fn collect_lines(&self) -> Vec<String> {
        let hint = self
            .argument_hint
            .as_deref()
            .map(|hint| format!("argument-hint: {}", quote_text(hint)));
        let invocation = self
            .disable_model_invocation
            .map(|is_disabled| format!("disable-model-invocation: {is_disabled}"));
        hint.into_iter().chain(invocation).collect()
    }
}
