use crate::agent::model::{ShellAllowlists, ShellMode};

pub(crate) fn select_allowlist(allowlists: &ShellAllowlists, mode: ShellMode) -> &str {
    match mode {
        ShellMode::Research => &allowlists.research,
        ShellMode::Gradle => &allowlists.gradle,
        ShellMode::Cargo => &allowlists.cargo,
        ShellMode::Docker => &allowlists.docker,
        ShellMode::Docs => &allowlists.docs,
    }
}
