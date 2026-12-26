use crate::document::model::{Document, DocumentGroup, IndexPointer};
use crate::model::GenerationError;
use crate::output::model::{GeneratedFile, OutputPlan, Ownership};
use crate::output::util::{format_marker, quote_text};
use indexmap::IndexMap;

const GROUP_INTRO: &str = "Read the linked rule sources whose conditions match the task. Reuse unchanged instructions already read in this agent.";

fn expand_braces(pattern: &str) -> Vec<String> {
    let Some((head, suffix)) = pattern.split_once('}') else {
        return vec![pattern.to_owned()];
    };
    let Some((prefix, options)) = head.rsplit_once('{') else {
        return vec![pattern.to_owned()];
    };
    options
        .split(',')
        .flat_map(|option| expand_braces(&format!("{prefix}{option}{suffix}")))
        .collect()
}

fn render_claude_frontmatter(paths: &[String]) -> String {
    let items: String = paths
        .iter()
        .map(|path| format!("  - \"{path}\"\n"))
        .collect();
    format!("---\npaths:\n{items}---\n")
}

fn render_antigravity_frontmatter(paths: &[String], description: &str) -> String {
    let globs: Vec<String> = paths.iter().flat_map(|path| expand_braces(path)).collect();
    format!(
        "---\ntrigger: glob\nglobs: {}\ndescription: {}\n---\n",
        quote_text(&globs.join(", ")),
        quote_text(description)
    )
}

pub(crate) fn render_own_rules(
    documents: &[Document],
    pointers: &IndexMap<String, IndexPointer>,
) -> Vec<GeneratedFile> {
    let mut rules = Vec::new();
    for document in documents {
        let Some(paths) = &document.paths else {
            continue;
        };
        let description = pointers
            .get(&document.name)
            .map(|pointer| pointer.condition.clone())
            .unwrap_or_else(|| format!("Rules from {}", document.name));
        let content = format!(
            "# {}\n\n{}",
            format_marker(&document.path, "the document"),
            document.body
        );
        rules.push(GeneratedFile {
            path: format!("{}/{}", OutputPlan::CLAUDE_RULES, document.name),
            content: format!("{}{content}", render_claude_frontmatter(paths)),
            ownership: Ownership::Marked,
        });
        let frontmatter = render_antigravity_frontmatter(paths, &description);
        rules.push(GeneratedFile {
            path: format!("{}/{}", OutputPlan::ANTIGRAVITY_RULES, document.name),
            content: format!("{frontmatter}{content}"),
            ownership: Ownership::Marked,
        });
    }
    rules
}

fn compose_group_body(
    members: &[&Document],
    pointers: &IndexMap<String, IndexPointer>,
) -> Result<String, GenerationError> {
    let missing: Vec<String> = members
        .iter()
        .filter(|document| !pointers.contains_key(&document.name))
        .map(|document| document.name.clone())
        .collect();
    if !missing.is_empty() {
        return Err(GenerationError::MissingConditions { names: missing });
    }
    let lines: String = members
        .iter()
        .filter_map(|document| {
            let pointer = pointers.get(&document.name)?;
            let Some(paths) = &document.paths else {
                return Some(format!("{}\n", pointer.line));
            };
            let globs: Vec<String> = paths.iter().map(|path| format!("`{path}`")).collect();
            let line = pointer.line.trim_end_matches('.');
            Some(format!(
                "{line}; loads automatically on {}.\n",
                globs.join(", ")
            ))
        })
        .collect();
    let marker = format_marker("AGENTS.md", "the index");
    Ok(format!("# {marker}\n\n{GROUP_INTRO}\n{lines}"))
}

pub(crate) fn render_group_rules(
    documents: &[Document],
    pointers: &IndexMap<String, IndexPointer>,
) -> Result<Vec<GeneratedFile>, GenerationError> {
    let mut rules = Vec::new();
    for group in DocumentGroup::ALL {
        let file_name = group.format_file_name();
        let members = group.collect_members(documents);
        if members.is_empty() {
            return Err(GenerationError::EmptyGroup { group: file_name });
        }
        let body = compose_group_body(&members, pointers)?;
        let patterns = group.list_patterns();
        let frontmatter = render_claude_frontmatter(&patterns);
        rules.push(GeneratedFile {
            path: format!("{}/{file_name}", OutputPlan::CLAUDE_RULES),
            content: format!("{frontmatter}{body}"),
            ownership: Ownership::Marked,
        });
        let frontmatter = render_antigravity_frontmatter(&patterns, group.describe());
        rules.push(GeneratedFile {
            path: format!("{}/{file_name}", OutputPlan::ANTIGRAVITY_RULES),
            content: format!("{frontmatter}{body}"),
            ownership: Ownership::Marked,
        });
    }
    Ok(rules)
}
