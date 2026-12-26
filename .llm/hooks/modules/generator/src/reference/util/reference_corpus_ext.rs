use crate::reference::model::{ReferenceCorpus, ReferenceError, ReferencedDocument};
use crate::reference::util::{find_reference_problem, parse_pattern};
use std::collections::BTreeMap;

const REFERENCE_PATTERN: &str = r"`(?P<doc>[a-z0-9][a-z0-9.-]*\.md)`(?P<comma>,\s+)?";
const NUMBER_PATTERN: &str = r"^\s+(\d+)(?:[–-](\d+))?";
const HEADING_PATTERN: &str = r"^#{2,4}\s+(.*?)\s*$";
const ITEM_PATTERN: &str = r"^(\d+)\.\s";

impl ReferenceCorpus {
    fn collect_documents(&self) -> Result<BTreeMap<String, ReferencedDocument>, ReferenceError> {
        let heading_pattern = parse_pattern(HEADING_PATTERN)?;
        let item_pattern = parse_pattern(ITEM_PATTERN)?;
        let mut known = BTreeMap::new();
        for document in &self.documents {
            let Some(name) = document.path.file_name() else {
                continue;
            };
            let referenced = known
                .entry(name.to_string_lossy().into_owned())
                .or_insert_with(|| ReferencedDocument(BTreeMap::new()));
            let mut current = None;
            for line in document.text.lines() {
                if let Some(heading) = heading_pattern.captures(line) {
                    let title = heading[1].replace('`', "");
                    referenced.0.entry(title.clone()).or_default();
                    current = Some(title);
                    continue;
                }
                let item: Option<u32> = item_pattern
                    .captures(line)
                    .and_then(|captures| captures[1].parse().ok());
                if let (Some(item), Some(title)) = (item, &current) {
                    referenced.0.entry(title.clone()).or_default().insert(item);
                }
            }
        }
        Ok(known)
    }

    pub(crate) fn collect_reference_problems(&self) -> Result<Vec<String>, ReferenceError> {
        let reference_pattern = parse_pattern(REFERENCE_PATTERN)?;
        let number_pattern = parse_pattern(NUMBER_PATTERN)?;
        let known = self.collect_documents()?;
        let mut problems = Vec::new();
        for file in &self.scanned_files {
            let found = reference_pattern
                .captures_iter(&file.text)
                .filter_map(|captures| {
                    find_reference_problem(self, file, &captures, &known, &number_pattern)
                });
            problems.extend(found);
        }
        Ok(problems)
    }
}
