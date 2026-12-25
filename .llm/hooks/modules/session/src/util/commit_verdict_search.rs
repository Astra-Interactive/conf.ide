use crate::model::{CommitVerdict, VerdictError};
use crate::util::StrExt;
use regex::RegexBuilder;

const REFUSAL: &str = concat!(
    r"не[\s\x1C-\x1F]+((надо|нужно)[\s\x1C-\x1F]+)?(за)?коммит",
    r"|don[’']?t comm[iıİ]t|do not comm[iıİ]t|w[iıİ]thout comm[iıİ]t(t[iıİ]ng)?",
    r"|no comm[iıİ]ts?([\s\x1C-\x1F]|$)",
);
const REQUEST: &str = concat!(
    r"(^|(?-i:[^\p{L}\p{N}_]))",
    r"(закоммить|закоммитить|comm[iıİ]t ([iıİ]t|now|th[iıİ]s|the))",
);

pub(crate) fn find_commit_verdict(prompt: &str) -> Result<Option<CommitVerdict>, VerdictError> {
    let compile = |pattern: &str| {
        let built = RegexBuilder::new(pattern).case_insensitive(true).build();
        built.map_err(|error| VerdictError::Pattern {
            source: error.into(),
        })
    };
    let refusal = compile(REFUSAL)?;
    let request = compile(REQUEST)?;
    let verdict = prompt.split_unicode_lines().rev().find_map(|line| {
        if refusal.is_match(line) {
            return Some(CommitVerdict::Refused {
                line: line.trim_unicode().to_owned(),
            });
        }
        request.is_match(line).then_some(CommitVerdict::Requested)
    });
    Ok(verdict)
}
