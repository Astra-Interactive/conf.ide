use crate::reference::model::{ReferenceCorpus, ReferencedDocument, TextFile};
use regex::{Captures, Regex};
use std::collections::BTreeMap;

pub(crate) fn find_reference_problem(
    corpus: &ReferenceCorpus,
    file: &TextFile,
    captures: &Captures<'_>,
    known: &BTreeMap<String, ReferencedDocument>,
    number_pattern: &Regex,
) -> Option<String> {
    let found = captures.get(0)?;
    let name = captures.name("doc")?;
    let document = name.as_str();
    let line = file.text[..found.start()].matches('\n').count() + 1;
    let place = format!("{}:{line}: `{document}`", file.path.display());
    let Some(referenced) = known.get(document) else {
        let is_document = file.path.starts_with(&corpus.documents_directory);
        let is_strict = is_document || file.path.iter().any(|part| part == "skills");
        let is_kotlin = document.ends_with(".kt.md");
        let is_language = is_kotlin || document.ends_with(".rs.md");
        let is_rule_name = is_language || document.starts_with("arch-");
        return (is_strict && is_rule_name)
            .then(|| format!("{place} is not a document of .llm/docs"));
    };
    captures.name("comma")?;
    let window: String = file.text[found.end()..]
        .chars()
        .take(120)
        .filter(|letter| *letter != '`')
        .collect();
    let tail = window.split_whitespace().collect::<Vec<_>>().join(" ");
    let problem = referenced.find_section_problem(number_pattern, &tail)?;
    Some(format!("{place}{problem}"))
}
