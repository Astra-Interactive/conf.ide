use crate::output::model::{GeneratedFile, GeneratedLink, GeneratedSkill, OutputPlan, Ownership};
use crate::output::util::{format_description, format_marker, quote_text};
use crate::skill::model::{ClaudeSkillConfig, SkillSource};

impl SkillSource {
    fn render_skill(&self) -> String {
        let config = &self.config;
        let marker = format_marker(&format!(".llm/skills/{}/SKILL.md", self.directory), "it");
        let mut lines = vec![
            "---".to_owned(),
            format!("# {marker}"),
            format!("name: {}", config.name),
            format!("description: {}", format_description(&config.description)),
        ];
        let claude_lines = config.claude.as_ref().map(ClaudeSkillConfig::collect_lines);
        lines.extend(claude_lines.unwrap_or_default());
        lines.extend(
            config
                .version
                .as_ref()
                .map(|version| format!("version: {version}")),
        );
        lines.extend(
            config
                .license
                .as_ref()
                .map(|license| format!("license: {license}")),
        );
        if !config.metadata.is_empty() {
            lines.push("metadata:".to_owned());
            lines.extend(
                config
                    .metadata
                    .iter()
                    .map(|(key, value)| format!("  {key}: {}", quote_text(value))),
            );
        }
        lines.push("---".to_owned());
        format!("{}\n\n{}", lines.join("\n"), self.body)
    }

    pub(crate) fn compose_output(&self) -> GeneratedSkill {
        let directory = format!("{}/{}", OutputPlan::CLAUDE_SKILLS, self.directory);
        let links = self
            .supporting_entries
            .iter()
            .map(|entry| GeneratedLink {
                path: format!("{directory}/{entry}"),
                target: format!("../../../.llm/skills/{}/{entry}", self.directory),
            })
            .collect();
        GeneratedSkill {
            directory: self.directory.clone(),
            file: GeneratedFile {
                path: format!("{directory}/SKILL.md"),
                content: self.render_skill(),
                ownership: Ownership::Marked,
            },
            links,
        }
    }
}
