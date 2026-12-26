use crate::wiring::model::HookFailure;
use std::path::Path;

impl HookFailure {
    fn format_command_line(self, program: String, arguments: &[String]) -> String {
        let words: Vec<String> = [program]
            .into_iter()
            .chain(arguments.iter().cloned())
            .collect();
        let command = words.join(" ");
        match self {
            Self::Block => format!("{command} || exit 2"),
            Self::Pass => command,
        }
    }

    pub(crate) fn format_claude_command(
        self,
        binary_directory: &Path,
        name: &str,
        arguments: &[String],
    ) -> String {
        let program = format!("\"{}\"", binary_directory.join(name).display());
        self.format_command_line(program, arguments)
    }

    pub(crate) fn format_agent_hook(
        self,
        binary_directory: &Path,
        matcher: &str,
        name: &str,
        arguments: &[String],
    ) -> String {
        let command = self
            .format_claude_command(binary_directory, name, arguments)
            .replace('\'', "''");
        format!(
            "    - matcher: \"{matcher}\"\n      hooks:\n        - type: command\n          command: '{command}'"
        )
    }

    pub(crate) fn format_antigravity_command(
        self,
        binary_directory: &Path,
        name: &str,
        arguments: &[String],
    ) -> String {
        let program = binary_directory.join(name).display().to_string();
        self.format_command_line(program, arguments)
    }
}
