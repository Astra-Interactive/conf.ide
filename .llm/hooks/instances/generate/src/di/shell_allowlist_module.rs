use conf_hooks_generator::agent::model::ShellAllowlists;
use conf_hooks_readonly_policy::util::format_allowlist;

pub(crate) struct ShellAllowlistModule {
    pub(crate) shell_allowlists: ShellAllowlists,
}

impl ShellAllowlistModule {
    pub(crate) fn new() -> Self {
        Self {
            shell_allowlists: ShellAllowlists {
                research: format_allowlist("research"),
                gradle: format_allowlist("gradle"),
                cargo: format_allowlist("cargo"),
                docker: format_allowlist("docker"),
                docs: format_allowlist("docs"),
            },
        }
    }
}
