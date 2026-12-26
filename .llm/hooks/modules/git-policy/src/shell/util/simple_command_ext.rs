use crate::shell::model::SimpleCommand;

const EXPLICIT_PREFIXES: [&str; 2] = ["/", "./"];
const FORBIDDEN_CHARS: [char; 15] = [
    '$', '`', '{', '}', '*', '?', '[', ']', '~', '^', '<', '>', '&', '|', '\\',
];

impl SimpleCommand {
    pub(crate) fn is_plain(&self) -> bool {
        let is_unchanged = self.assigned.is_empty() && !self.is_wrapped && !self.has_tokenize_error;
        let has_no_io = !self.has_redirection && self.herestrings.is_empty();
        is_unchanged && has_no_io
    }

    pub(crate) fn is_safe_push_cd(&self) -> bool {
        let [first, target] = self.words.as_slice() else {
            return false;
        };
        if first != "cd" || !self.is_plain() {
            return false;
        }
        let has_prefix = EXPLICIT_PREFIXES
            .iter()
            .any(|prefix| target.starts_with(prefix));
        let has_parent = target.split('/').any(|segment| segment == "..");
        has_prefix && !has_parent && !target.contains(FORBIDDEN_CHARS)
    }
}
