use crate::gh::api::GhAliasRepository;
use crate::gh::util::{check_gh_api, collect_command_words};
use crate::model::{Denial, DenialReason, Inspection, Invocation, Script};
use crate::shell::tokenizer::ShlexTokenizer;
use crate::shell::util::quote_words;
use std::sync::Arc;

pub(crate) struct InspectGhUseCase {
    gh_alias_repository: Arc<dyn GhAliasRepository>,
}

impl InspectGhUseCase {
    pub(crate) fn new(gh_alias_repository: Arc<dyn GhAliasRepository>) -> Self {
        Self {
            gh_alias_repository,
        }
    }

    fn expand_alias(
        &self,
        invocation: &Invocation,
        name: &str,
        rest: &[String],
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let found = self
            .gh_alias_repository
            .find_expansion(name)
            .map_err(|error| {
                let reason = DenialReason::CheckFailed {
                    exception: "OSError".to_owned(),
                    message: error.to_string(),
                };
                reason.into_denial(command)
            })?;
        let Some(expansion) = found else {
            return Ok(Vec::new());
        };
        let level = invocation.level + 1;
        if let Some(shell) = expansion.strip_prefix('!') {
            let mut parts = vec![shell.to_owned()];
            if !rest.is_empty() {
                parts.push(quote_words(rest));
            }
            return Ok(vec![Inspection::Script(Script {
                text: parts.join(" "),
                directory: invocation.directory.clone(),
                level,
            })]);
        }
        let expanded = ShlexTokenizer::split(&expansion).map_err(|error| {
            let reason = DenialReason::CheckFailed {
                exception: "ValueError".to_owned(),
                message: error.to_string(),
            };
            reason.into_denial(command)
        })?;
        let words = std::iter::once("gh".to_owned())
            .chain(expanded)
            .chain(rest.iter().cloned())
            .collect();
        Ok(vec![Inspection::Gh(Invocation {
            words,
            level,
            ..invocation.clone()
        })])
    }

    pub(crate) fn invoke(
        &self,
        invocation: &Invocation,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let deny = |reason: DenialReason| Err(reason.into_denial(&invocation.piece));
        let arguments = invocation.words.get(1..).unwrap_or_default();
        let path = collect_command_words(arguments);
        let mut words = path.iter();
        if words.any(|word| word.name.starts_with(['$', '`'])) {
            return deny(DenialReason::RuntimeGhCommand);
        }
        let Some(first) = path.first() else {
            return Ok(Vec::new());
        };
        let rest = arguments.get(first.index + 1..).unwrap_or_default();
        let second = path.get(1).map_or("", |word| word.name.as_str());
        match (first.name.as_str(), second) {
            ("pr", "merge") => deny(DenialReason::PullRequestMerge),
            ("repo", "sync") => deny(DenialReason::RepositorySync),
            ("alias", "set" | "import") => deny(DenialReason::GhAliasDefinition),
            ("api", _) => {
                check_gh_api(rest).map_err(|reason| reason.into_denial(&invocation.piece))?;
                Ok(Vec::new())
            }
            (name, _) if !Self::COMMANDS.contains(&name) && invocation.level < 3 => {
                self.expand_alias(invocation, name, rest, command)
            }
            _ => Ok(Vec::new()),
        }
    }

    const COMMANDS: [&str; 31] = [
        "agent-task",
        "alias",
        "api",
        "attestation",
        "auth",
        "browse",
        "cache",
        "codespace",
        "completion",
        "config",
        "copilot",
        "extension",
        "gist",
        "gpg-key",
        "help",
        "issue",
        "label",
        "org",
        "pr",
        "preview",
        "project",
        "release",
        "repo",
        "ruleset",
        "run",
        "search",
        "secret",
        "ssh-key",
        "status",
        "variable",
        "workflow",
    ];
}
