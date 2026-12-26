use crate::agent::model::{AgentGuards, ShellAllowlists};
use crate::agent::util::{render_antigravity_agent, render_claude_agent, render_codex_agent};
use crate::document::util::{
    collect_index_pointers, collect_rule_clashes, collect_unlinked_paths, render_group_rules,
    render_own_rules,
};
use crate::install::api::BinaryInstaller;
use crate::model::{GenerationError, GenerationReport, RootOrigin};
use crate::output::api::OutputRepository;
use crate::output::model::{GeneratedFile, GeneratedLink, OutputPlan, Ownership};
use crate::skill::model::SkillSource;
use crate::source::api::SourceRepository;
use crate::source::model::SourceTree;
use crate::wiring::util::{render_antigravity_hooks, render_settings};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct GenerateOutputsUseCase {
    source_repository: Arc<dyn SourceRepository>,
    output_repository: Arc<dyn OutputRepository>,
    binary_installer: Arc<dyn BinaryInstaller>,
    shell_allowlists: ShellAllowlists,
}

impl GenerateOutputsUseCase {
    pub(crate) fn new(
        source_repository: Arc<dyn SourceRepository>,
        output_repository: Arc<dyn OutputRepository>,
        binary_installer: Arc<dyn BinaryInstaller>,
        shell_allowlists: ShellAllowlists,
    ) -> Self {
        Self {
            source_repository,
            output_repository,
            binary_installer,
            shell_allowlists,
        }
    }

    fn collect_agent_files(
        &self,
        tree: &SourceTree,
        binary_directory: &Path,
    ) -> Result<Vec<GeneratedFile>, GenerationError> {
        let mut files = Vec::new();
        for agent in &tree.agents {
            let name = &agent.config.name;
            files.push(GeneratedFile {
                path: format!("{}/{name}.md", OutputPlan::CLAUDE_AGENTS),
                content: render_claude_agent(agent, &tree.harness.claude, binary_directory),
                ownership: Ownership::Marked,
            });
            let content = render_codex_agent(agent, &tree.harness.codex, &self.shell_allowlists)?;
            files.push(GeneratedFile {
                path: format!("{}/{name}.toml", OutputPlan::CODEX_AGENTS),
                content,
                ownership: Ownership::Marked,
            });
            files.push(GeneratedFile {
                path: format!("{}/{name}.md", OutputPlan::ANTIGRAVITY_AGENTS),
                content: render_antigravity_agent(
                    agent,
                    &tree.harness.antigravity,
                    &self.shell_allowlists,
                ),
                ownership: Ownership::Marked,
            });
        }
        Ok(files)
    }

    fn create_plan(
        &self,
        tree: &SourceTree,
        binary_directory: &Path,
    ) -> Result<OutputPlan, GenerationError> {
        let unlinked = collect_unlinked_paths(&tree.index, &tree.documents)?;
        if !unlinked.is_empty() {
            return Err(GenerationError::UnlinkedDocuments { paths: unlinked });
        }
        let clashes = collect_rule_clashes(&tree.documents);
        if !clashes.is_empty() {
            return Err(GenerationError::RuleNameClash { names: clashes });
        }
        let pointers = collect_index_pointers(&tree.index)?;
        let mut files = render_own_rules(&tree.documents, &pointers);
        let group_rules = render_group_rules(&tree.documents, &pointers)?;
        files.extend(group_rules);
        let agent_files = self.collect_agent_files(tree, binary_directory)?;
        files.extend(agent_files);
        files.push(GeneratedFile {
            path: OutputPlan::CLAUDE_SETTINGS.to_owned(),
            content: render_settings(&tree.harness.claude.env, &tree.hooks, binary_directory),
            ownership: Ownership::Always,
        });
        files.push(GeneratedFile {
            path: OutputPlan::ANTIGRAVITY_HOOKS.to_owned(),
            content: render_antigravity_hooks(&tree.hooks, binary_directory),
            ownership: Ownership::Always,
        });
        Ok(OutputPlan {
            files,
            skills: tree
                .skills
                .iter()
                .map(SkillSource::compose_output)
                .collect(),
            links: vec![GeneratedLink {
                path: OutputPlan::ANTIGRAVITY_SKILLS.to_owned(),
                target: "../.claude/skills".to_owned(),
            }],
            swept_directories: [
                OutputPlan::CLAUDE_AGENTS,
                OutputPlan::CLAUDE_RULES,
                OutputPlan::CODEX_AGENTS,
                OutputPlan::ANTIGRAVITY_AGENTS,
                OutputPlan::ANTIGRAVITY_RULES,
            ]
            .map(str::to_owned)
            .to_vec(),
        })
    }

    fn collect_wired_programs(tree: &SourceTree) -> Vec<String> {
        let hooks = tree
            .hooks
            .iter()
            .filter(|hook| hook.is_wired())
            .map(|hook| hook.name.clone());
        let guards = tree
            .agents
            .iter()
            .filter_map(|agent| agent.config.guards)
            .flat_map(AgentGuards::collect_programs)
            .map(str::to_owned);
        let programs: BTreeSet<String> = hooks.chain(guards).collect();
        programs.into_iter().collect()
    }

    fn collect_missing_binaries(
        &self,
        tree: &SourceTree,
        root: &Path,
        origin: RootOrigin,
    ) -> Result<Vec<String>, GenerationError> {
        let is_bare_root = !self.binary_installer.has_binary_directory(root);
        if origin == RootOrigin::Argument && is_bare_root {
            return Ok(Vec::new());
        }
        let programs = Self::collect_wired_programs(tree);
        let missing = self
            .binary_installer
            .collect_missing_binaries(root, &programs)?;
        Ok(missing)
    }

    pub(crate) fn invoke(
        &self,
        root: &Path,
        origin: RootOrigin,
    ) -> Result<GenerationReport, GenerationError> {
        let tree = self.source_repository.load_source_tree(root)?;
        let full_plan = self.create_plan(&tree, &root.join(".llm/bin"))?;
        let missing_binaries = self.collect_missing_binaries(&tree, root, origin)?;
        let plan = if missing_binaries.is_empty() {
            full_plan
        } else {
            full_plan.withhold_wiring()
        };
        let changes = self.output_repository.save_outputs(root, &plan)?;
        let has_outdated_binaries = self.binary_installer.detect_outdated_binaries(root)?;
        Ok(GenerationReport {
            changes,
            unwired_codex_hooks: tree
                .hooks
                .iter()
                .filter(|hook| !hook.codex.is_empty())
                .map(|hook| hook.name.clone())
                .collect(),
            has_outdated_binaries,
            missing_binaries,
        })
    }
}
