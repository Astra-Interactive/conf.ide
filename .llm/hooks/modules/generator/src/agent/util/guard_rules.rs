use crate::agent::model::{AgentSource, EditGuard, ShellAllowlists};
use crate::agent::util::select_allowlist;
use crate::wiring::model::AgentHarness;

pub(crate) fn compose_instructions(
    source: &AgentSource,
    harness: &AgentHarness,
    scope: &[String],
    shell_allowlists: &ShellAllowlists,
) -> String {
    let config = &source.config;
    let mut guard_lines = Vec::new();
    if config.guards.and_then(|guards| guards.edits) == Some(EditGuard::Blocked) {
        guard_lines.push(format!(
            "- You do not create, edit, delete or move files. {} is off limits; you report, and another agent applies.",
            harness.edit_tool
        ));
    }
    if let Some(mode) = config.guards.and_then(|guards| guards.shell) {
        let allowlist = select_allowlist(shell_allowlists, mode);
        guard_lines.push(format!(
            "- The shell is for inspection only. Allowed commands: {allowlist}"
        ));
    }
    let servers = config
        .mcp
        .iter()
        .map(|(server, tools)| format!("{server} ({})", tools.join(", ")));
    let scope_parts: Vec<String> = scope.iter().cloned().chain(servers).collect();
    if !scope_parts.is_empty() {
        guard_lines.push(format!(
            "- Tool scope: {}. Use nothing outside this scope, even when the harness offers more.",
            scope_parts.join(", ")
        ));
    }
    if !config.skills.is_empty() {
        guard_lines.push(format!(
            "- Skills to use: {} (installed under .agents/skills).",
            config.skills.join(", ")
        ));
    }
    let instructions = format!("{}\n", source.body.trim());
    if guard_lines.is_empty() {
        return instructions;
    }
    format!(
        "{}\n\n{}\n\n{instructions}",
        harness.guards_intro,
        guard_lines.join("\n")
    )
}
