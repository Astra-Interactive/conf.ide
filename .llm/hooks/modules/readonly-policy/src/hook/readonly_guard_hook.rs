use crate::model::{ShellPart, ShellWord};
use crate::scanner::CommandScanner;
use crate::util::{
    has_forbidden_syntax, is_free_form_command, is_readonly_call, is_readonly_gradle,
};
use conf_hooks_core::git::api::GitClient;
use conf_hooks_core::git::model::{GitEnvironment, GitOutput};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct ReadonlyGuardHook {
    git_client: Arc<dyn GitClient>,
}

impl ReadonlyGuardHook {
    pub(crate) fn new(git_client: Arc<dyn GitClient>) -> Self {
        Self { git_client }
    }

    fn find_top_level(&self, directory: &str) -> Option<String> {
        let output = self.git_client.run(
            Path::new(directory),
            GitEnvironment::WithoutRepository,
            &["rev-parse", "--show-toplevel"],
        );
        let output = output.ok().filter(GitOutput::is_success)?;
        Some(output.to_stdout_text())
    }

    fn is_build_root(&self, mode: &str, directory: &str) -> bool {
        if !directory.starts_with('/') {
            return false;
        }
        let Some(top_level) = self.find_top_level(directory) else {
            return false;
        };
        if top_level == directory {
            return true;
        }
        let rest = directory.strip_prefix(&top_level);
        let is_inside = rest.is_some_and(|rest| rest.starts_with('/'));
        let mut names = directory.split('/').skip(1);
        let has_plain_names = names.all(|name| !matches!(name, "" | "." | ".."));
        let has_symlink = Path::new(directory).ancestors().any(Path::is_symlink);
        if !is_inside || !has_plain_names || has_symlink {
            return false;
        }
        match mode {
            "cargo" => Path::new(directory).join("Cargo.toml").is_file(),
            "gradle" => fs::metadata(Path::new(directory).join("gradlew")).is_ok_and(|metadata| {
                metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
            }),
            _ => false,
        }
    }

    fn is_allowed_command(
        &self,
        mode: &str,
        start_directory: Option<&str>,
        name: &str,
        arguments: &[&str],
    ) -> bool {
        let wrapper_parent = name.strip_suffix("/gradlew");
        if let Some(root) = wrapper_parent.filter(|parent| parent.starts_with('/')) {
            let Some(directory) = start_directory.filter(|_| mode == "gradle") else {
                return false;
            };
            let top_level = self.find_top_level(directory);
            let is_own_tree = top_level.is_some_and(|top_level| top_level == root);
            return is_own_tree && is_readonly_gradle(arguments);
        }
        match name {
            "./gradlew" => mode == "gradle" && is_readonly_gradle(arguments),
            "cargo" | "docker" => mode == name && is_readonly_call(name, arguments),
            _ => is_readonly_call(name, arguments),
        }
    }

    fn find_refused_text<'a>(
        &self,
        mode: &str,
        call_directory: &str,
        command: &'a str,
        parts: &'a [ShellPart],
    ) -> Option<&'a str> {
        if has_forbidden_syntax(command) {
            return Some(command);
        }
        let mut has_moved = false;
        for part in parts {
            let words = part.resolve_command_words();
            let Some((program, operands)) = words.split_first() else {
                continue;
            };
            if !program.is_static() {
                return Some(&part.text);
            }
            let name = program.value.as_str();
            if is_free_form_command(name) {
                continue;
            }
            if !operands.iter().all(ShellWord::is_static) {
                return Some(&part.text);
            }
            let arguments: Vec<&str> = operands.iter().map(|word| word.value.as_str()).collect();
            let is_allowed = if name == "cd" {
                has_moved = true;
                let roots = arguments.as_slice();
                let is_rooted = matches!(roots, [root] if self.is_build_root(mode, root));
                part.is_followed_by_and && is_rooted
            } else {
                let start_directory = (!has_moved).then_some(call_directory);
                self.is_allowed_command(mode, start_directory, name, &arguments)
            };
            if !is_allowed {
                return Some(&part.text);
            }
        }
        None
    }
}

impl Hook for ReadonlyGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "readonly-guard",
            failure_policy: FailurePolicy::Block,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let Some(command) = call.find_text("/tool_input/command") else {
            return HookOutcome::Pass;
        };
        let argument = call.arguments.first().filter(|mode| !mode.is_empty());
        let mode = argument.map_or_else(|| "research".into(), |mode| mode.to_string_lossy());
        let call_directory = call.find_text("/cwd").unwrap_or_else(|| ".".to_owned());
        let parts = CommandScanner::new(&command).scan();
        let refused = match parts.as_deref() {
            Some(parts) => self.find_refused_text(&mode, &call_directory, &command, parts),
            None => Some(command.as_str()),
        };
        match refused {
            Some(text) => HookOutcome::Block {
                reason: format!(
                    "BLOCKED by readonly-guard ({mode}): '{text}'. This agent only inspects; it does not change files, git state or servers."
                ),
            },
            None => HookOutcome::Pass,
        }
    }
}
