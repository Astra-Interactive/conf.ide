#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Caller {
    pub(crate) may_commit: bool,
    pub(crate) may_push: bool,
    pub(crate) description: String,
}

impl Caller {
    pub(crate) const COMMITTING: [&str; 7] = [
        "pr-creator",
        "debugger",
        "detekt-rule-author",
        "rust-rule-author",
        "linter-rollout",
        "ansible-ops",
        "paper-plugin-config",
    ];
    pub(crate) const PUSHING: [&str; 2] = ["pr-creator", "linter-rollout"];
}
