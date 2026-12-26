use crate::wiring::model::HookManifest;
use serde_json::Value;
use std::path::Path;

impl HookManifest {
    pub(crate) fn is_wired(&self) -> bool {
        !self.claude.is_empty() || !self.antigravity.is_empty()
    }

    pub(crate) fn collect_claude_commands(
        &self,
        binary_directory: &Path,
        event: &str,
        matcher: Option<&str>,
    ) -> Vec<Value> {
        self.claude
            .iter()
            .filter(|entry| entry.is_wired_to(event, matcher))
            .map(|entry| {
                let command = self.on_failure.format_claude_command(
                    binary_directory,
                    &self.name,
                    &entry.args,
                );
                entry.to_command_value(command)
            })
            .collect()
    }

    pub(crate) fn collect_antigravity_commands(
        &self,
        binary_directory: &Path,
        event: &str,
        matcher: Option<&str>,
    ) -> Vec<Value> {
        self.antigravity
            .iter()
            .filter(|entry| entry.is_wired_to(event, matcher))
            .map(|entry| {
                let command = self.on_failure.format_antigravity_command(
                    binary_directory,
                    &self.name,
                    &entry.args,
                );
                entry.to_command_value(command)
            })
            .collect()
    }
}
