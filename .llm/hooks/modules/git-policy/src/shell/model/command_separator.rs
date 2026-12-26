#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CommandSeparator {
    And,
    Newline,
    Other,
}
