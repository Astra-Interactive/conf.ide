use crate::reference::model::ReferencedDocument;
use regex::Regex;

impl ReferencedDocument {
    fn find_missing_items(
        &self,
        number_pattern: &Regex,
        section: &str,
        rest: &str,
    ) -> Option<String> {
        let items = self.0.get(section)?;
        let number = number_pattern.captures(rest)?;
        let digits = number.get(1)?;
        let first: u32 = digits.as_str().parse().ok()?;
        let last = number
            .get(2)
            .and_then(|digits| digits.as_str().parse().ok())
            .unwrap_or(first);
        let missing: Vec<String> = (first..=last)
            .filter(|item| !items.contains(item))
            .map(|item| item.to_string())
            .collect();
        (!items.is_empty() && !missing.is_empty()).then(|| missing.join(", "))
    }

    pub(crate) fn find_section_problem(
        &self,
        number_pattern: &Regex,
        tail: &str,
    ) -> Option<String> {
        let section = self
            .0
            .keys()
            .filter(|name| tail.starts_with(name.as_str()))
            .max_by_key(|name| name.len());
        let Some(section) = section else {
            let word = tail
                .split(' ')
                .next()
                .unwrap_or_default()
                .trim_matches(['.', ',', ';', ':', ')']);
            let is_capitalized = word.chars().next().is_some_and(char::is_uppercase);
            let is_section_word = self
                .0
                .keys()
                .any(|name| name.split_whitespace().next() == Some(word));
            let start: String = tail.chars().take(40).collect();
            return (is_capitalized && is_section_word)
                .then(|| format!(" has no section that starts \"{start}\""));
        };
        let rest = tail.strip_prefix(section.as_str())?;
        let missing = self.find_missing_items(number_pattern, section, rest)?;
        Some(format!(", {section} has no item {missing}"))
    }
}
