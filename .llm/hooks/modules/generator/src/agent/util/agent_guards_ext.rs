use crate::agent::model::{AgentGuards, EditGuard, ShellMode};
use crate::wiring::model::HookFailure;
use std::path::Path;

const EDIT_GUARD_PROGRAM: &str = "block-edits";
const SHELL_GUARD_PROGRAM: &str = "readonly-guard";

impl AgentGuards {
    pub(crate) fn collect_programs(self) -> Vec<&'static str> {
        let edit_program = (self.edits == Some(EditGuard::Blocked)).then_some(EDIT_GUARD_PROGRAM);
        let shell_program = self.shell.map(|_| SHELL_GUARD_PROGRAM);
        edit_program.into_iter().chain(shell_program).collect()
    }

    pub(crate) fn collect_hooks(self, binary_directory: &Path) -> Vec<String> {
        let edit_hook = (self.edits == Some(EditGuard::Blocked)).then(|| {
            HookFailure::Block.format_agent_hook(
                binary_directory,
                "Write|Edit|MultiEdit",
                EDIT_GUARD_PROGRAM,
                &[],
            )
        });
        let shell_hook = self.shell.map(|mode| {
            let argument = match mode {
                ShellMode::Research => "research",
                ShellMode::Gradle => "gradle",
                ShellMode::Cargo => "cargo",
                ShellMode::Docker => "docker",
                ShellMode::Docs => "docs",
            };
            let arguments = [argument.to_owned()];
            HookFailure::Block.format_agent_hook(
                binary_directory,
                "Bash",
                SHELL_GUARD_PROGRAM,
                &arguments,
            )
        });
        edit_hook.into_iter().chain(shell_hook).collect()
    }
}
