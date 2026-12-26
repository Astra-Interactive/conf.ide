use crate::agent::model::{AgentSource, ShellAllowlists};
use crate::agent::util::compose_instructions;
use crate::model::GenerationError;
use crate::output::util::{format_marker, quote_text};
use crate::wiring::model::AgentHarness;

pub(crate) fn render_codex_agent(
    source: &AgentSource,
    harness: &AgentHarness,
    shell_allowlists: &ShellAllowlists,
) -> Result<String, GenerationError> {
    let config = &source.config;
    let scope = &config.codex.scope;
    let instructions = compose_instructions(source, harness, scope, shell_allowlists);
    if instructions.contains("'''") {
        return Err(GenerationError::TripleQuote {
            name: config.name.clone(),
        });
    }
    let marker = format_marker(&format!(".llm/agents/{}/AGENT.md", config.name), "it");
    let mut lines = vec![
        format!("# {marker}"),
        format!("name = {}", quote_text(&config.name)),
        format!("description = {}", quote_text(&config.description)),
    ];
    lines.extend(config.codex.collect_model_lines());
    lines.push(format!("developer_instructions = '''\n{instructions}'''"));
    if !config.codex.shell {
        lines.push("\n[features]\nshell_tool = false".to_owned());
    }
    Ok(format!("{}\n", lines.join("\n")))
}
