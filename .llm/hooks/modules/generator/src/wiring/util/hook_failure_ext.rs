use crate::wiring::model::HookFailure;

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

    pub(crate) fn format_claude_command(self, name: &str, arguments: &[String]) -> String {
        let program = format!("\"$CLAUDE_PROJECT_DIR/.llm/bin/{name}\"");
        self.format_command_line(program, arguments)
    }

    pub(crate) fn format_agent_hook(
        self,
        matcher: &str,
        name: &str,
        arguments: &[String],
    ) -> String {
        let command = self
            .format_claude_command(name, arguments)
            .replace('\'', "''");
        format!(
            "    - matcher: \"{matcher}\"\n      hooks:\n        - type: command\n          command: '{command}'"
        )
    }

    pub(crate) fn format_antigravity_command(self, name: &str, arguments: &[String]) -> String {
        self.format_command_line(format!("../.llm/bin/{name}"), arguments)
    }
}
