use crate::agent::model::{AgentConfig, AgentSource};
use crate::output::util::{format_description, format_marker};
use crate::wiring::model::ClaudeHarness;
use std::path::Path;

fn collect_claude_tools(config: &AgentConfig, harness: &ClaudeHarness) -> Vec<String> {
    let mcp_tools = config.mcp.iter().flat_map(|(server, tools)| {
        let alias = harness.mcp_aliases.get(server).unwrap_or(server);
        tools
            .iter()
            .map(move |tool| format!("mcp__{alias}__{tool}"))
    });
    config
        .claude
        .tools
        .iter()
        .cloned()
        .chain(mcp_tools)
        .collect()
}

pub(crate) fn render_claude_agent(
    source: &AgentSource,
    harness: &ClaudeHarness,
    binary_directory: &Path,
) -> String {
    let config = &source.config;
    let marker = format_marker(&format!(".llm/agents/{}/AGENT.md", config.name), "it");
    let tools = collect_claude_tools(config, harness);
    let mut lines = vec![
        "---".to_owned(),
        format!("# {marker}"),
        format!("name: {}", config.name),
        format!("description: {}", format_description(&config.description)),
    ];
    if !tools.is_empty() {
        lines.push(format!("tools: {}", tools.join(", ")));
    }
    lines.extend(config.claude.collect_model_lines());
    if !config.skills.is_empty() {
        lines.push(format!("skills: [{}]", config.skills.join(", ")));
    }
    let hooks = config
        .guards
        .map(|guards| guards.collect_hooks(binary_directory))
        .unwrap_or_default();
    if !hooks.is_empty() {
        lines.push("hooks:".to_owned());
        lines.push("  PreToolUse:".to_owned());
        lines.extend(hooks);
    }
    lines.push("---".to_owned());
    format!("{}\n\n{}", lines.join("\n"), source.body)
}
