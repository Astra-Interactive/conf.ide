#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum TurnEnd {
    Allowed,
    Blocked {
        listed_files: String,
        warning: Option<String>,
    },
    Failed {
        reason: String,
    },
}
