use crate::output::model::OutputPlan;
use std::path::Path;

impl OutputPlan {
    pub(crate) fn withhold_wiring(self) -> Self {
        let wiring = [
            Self::CLAUDE_SETTINGS,
            Self::ANTIGRAVITY_HOOKS,
            Self::CLAUDE_AGENTS,
            Self::CODEX_AGENTS,
            Self::ANTIGRAVITY_AGENTS,
        ];
        let is_wiring = |path: &str| wiring.iter().any(|kept| Path::new(path).starts_with(kept));
        let files = self
            .files
            .into_iter()
            .filter(|file| !is_wiring(&file.path))
            .collect();
        let swept_directories = self
            .swept_directories
            .into_iter()
            .filter(|directory| !is_wiring(directory))
            .collect();
        Self {
            files,
            swept_directories,
            ..self
        }
    }
}
