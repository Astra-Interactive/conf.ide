use crate::reference::model::ReferenceError;
use regex::Regex;

pub(crate) fn parse_pattern(pattern: &str) -> Result<Regex, ReferenceError> {
    Regex::new(pattern).map_err(|error| ReferenceError::Pattern {
        source: Box::new(error),
    })
}
