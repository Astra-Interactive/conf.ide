use crate::document::model::{Document, DocumentGroup, IndexPointer};
use crate::model::GenerationError;
use indexmap::IndexMap;
use regex::Regex;

const POINTER_PATTERN: &str = concat!(
    r"^- \[.*?\]\(\.llm/docs/(?:(?:navigation|rules|architecture)/)?",
    r"([^/]+\.md)\) — (.+)$",
);
const LINK_PATTERN: &str = r"\]\((\.llm/docs/[^)\s]+\.md)\)";

pub(crate) fn collect_index_pointers(
    index: &str,
) -> Result<IndexMap<String, IndexPointer>, GenerationError> {
    let pattern = Regex::new(POINTER_PATTERN).map_err(|error| GenerationError::Pattern {
        source: Box::new(error),
    })?;
    Ok(index
        .lines()
        .filter_map(|line| pattern.captures(line))
        .map(|captures| {
            let pointer = IndexPointer {
                line: captures[0].to_owned(),
                condition: captures[2].to_owned(),
            };
            (captures[1].to_owned(), pointer)
        })
        .collect())
}

pub(crate) fn collect_unlinked_paths(
    index: &str,
    documents: &[Document],
) -> Result<Vec<String>, GenerationError> {
    let pattern = Regex::new(LINK_PATTERN).map_err(|error| GenerationError::Pattern {
        source: Box::new(error),
    })?;
    let linked: Vec<&str> = pattern
        .captures_iter(index)
        .filter_map(|captures| captures.get(1))
        .map(|link| link.as_str())
        .collect();
    let mut unlinked: Vec<String> = documents
        .iter()
        .filter(|document| !linked.contains(&document.path.as_str()))
        .map(|document| document.path.clone())
        .collect();
    unlinked.sort();
    Ok(unlinked)
}

pub(crate) fn collect_rule_clashes(documents: &[Document]) -> Vec<String> {
    let names: Vec<&str> = documents
        .iter()
        .filter(|document| document.paths.is_some())
        .map(|document| document.name.as_str())
        .collect();
    let group_files = DocumentGroup::ALL.map(DocumentGroup::format_file_name);
    let mut clashes: Vec<String> = names
        .iter()
        .filter(|name| {
            group_files.iter().any(|file| file == *name)
                || names.iter().filter(|other| other == name).count() > 1
        })
        .map(|name| (*name).to_owned())
        .collect();
    clashes.sort();
    clashes.dedup();
    clashes
}
