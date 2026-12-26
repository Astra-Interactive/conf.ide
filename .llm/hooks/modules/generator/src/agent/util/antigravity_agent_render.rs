use crate::agent::model::{AgentSource, ShellAllowlists};
use crate::agent::util::compose_instructions;
use crate::output::util::{format_marker, quote_text};
use crate::wiring::model::AgentHarness;

pub(crate) fn render_antigravity_agent(
    source: &AgentSource,
    harness: &AgentHarness,
    shell_allowlists: &ShellAllowlists,
) -> String {
    let config = &source.config;
    let marker = format_marker(&format!(".llm/agents/{}/AGENT.md", config.name), "it");
    let mut lines = vec![
        "---".to_owned(),
        format!("name: {}", config.name),
        format!("description: {}", quote_text(&config.description)),
        format!("model: {}", config.antigravity.model),
        "mainAgent: false".to_owned(),
        "subagent: true".to_owned(),
    ];
    lines.extend(config.antigravity.collect_tool_lines());
    lines.push("---".to_owned());
    lines.push(format!("<!-- {marker} -->"));
    let scope = &config.antigravity.scope;
    let instructions = compose_instructions(source, harness, scope, shell_allowlists);
    format!("{}\n\n{instructions}", lines.join("\n"))
}
