use crate::output::model::{GeneratedFile, GeneratedLink, GeneratedSkill};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct OutputPlan {
    pub(crate) files: Vec<GeneratedFile>,
    pub(crate) skills: Vec<GeneratedSkill>,
    pub(crate) links: Vec<GeneratedLink>,
    pub(crate) swept_directories: Vec<String>,
}

impl OutputPlan {
    pub(crate) const CLAUDE_AGENTS: &str = ".claude/agents";
    pub(crate) const CLAUDE_RULES: &str = ".claude/rules";
    pub(crate) const CLAUDE_SKILLS: &str = ".claude/skills";
    pub(crate) const CLAUDE_SETTINGS: &str = ".claude/settings.json";
    pub(crate) const CODEX_AGENTS: &str = ".codex/agents";
    pub(crate) const ANTIGRAVITY_AGENTS: &str = ".agents/agents";
    pub(crate) const ANTIGRAVITY_RULES: &str = ".agents/rules";
    pub(crate) const ANTIGRAVITY_SKILLS: &str = ".agents/skills";
    pub(crate) const ANTIGRAVITY_HOOKS: &str = ".agents/hooks.json";
}
