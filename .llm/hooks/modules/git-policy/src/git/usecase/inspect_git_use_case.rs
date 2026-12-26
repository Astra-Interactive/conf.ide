use crate::git::api::GitRepository;
use crate::git::model::GlobalOptions;
use crate::git::util::{
    collect_rebase_scripts, find_trigger_script, has_command_line_alias, is_staging_everything,
    scan_global_options,
};
use crate::model::{
    CommitRequest, Denial, DenialReason, HomeDirectory, Inspection, Invocation, PushRequest, Script,
};
use crate::shell::tokenizer::ShlexTokenizer;
use crate::shell::util::{has_push_or_merge, quote_words};
use crate::util::StrExt;
use std::sync::Arc;

pub(crate) struct InspectGitUseCase {
    git_repository: Arc<dyn GitRepository>,
    home: HomeDirectory,
}

impl InspectGitUseCase {
    pub(crate) fn new(git_repository: Arc<dyn GitRepository>, home: HomeDirectory) -> Self {
        Self {
            git_repository,
            home,
        }
    }

    fn create_scripts(
        invocation: &Invocation,
        directory: &str,
        texts: impl IntoIterator<Item = String>,
    ) -> Vec<Inspection> {
        texts
            .into_iter()
            .map(|text| {
                Inspection::Script(Script {
                    text,
                    directory: directory.to_owned(),
                    level: invocation.level + 1,
                })
            })
            .collect()
    }

    fn expand_alias(
        &self,
        invocation: &Invocation,
        options: GlobalOptions,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let index = options.subcommand_index;
        let key = format!("alias.{}", invocation.words[index]);
        let arguments = &invocation.words[index + 1..];
        let lookup = ["config", "--get", key.as_str()];
        let alias = self
            .git_repository
            .load_output(&options.repository, &lookup)
            .map_err(|error| error.into_denial(&invocation.piece, command))?;
        if alias.is_empty() {
            return Ok(Vec::new());
        }
        if invocation.level >= 3 {
            return Err(DenialReason::AliasTooDeep.into_denial(&invocation.piece));
        }
        if let Some(shell) = alias.strip_prefix('!') {
            let mut parts = vec![shell.to_owned()];
            if !arguments.is_empty() {
                parts.push(quote_words(arguments));
            }
            let script = parts.join(" ");
            return Ok(Self::create_scripts(
                invocation,
                &options.repository,
                [script],
            ));
        }
        let expanded = ShlexTokenizer::split(&alias).unwrap_or_else(|_| {
            let words = alias.split_spaces();
            words.into_iter().map(str::to_owned).collect()
        });
        let words = std::iter::once("git".to_owned())
            .chain(expanded)
            .chain(arguments.iter().cloned())
            .collect();
        Ok(vec![Inspection::Git(Invocation {
            words,
            directory: options.repository,
            level: invocation.level + 1,
            overrides: options.overrides,
            assigned: Vec::new(),
            ..invocation.clone()
        })])
    }

    fn inspect_subcommand(
        &self,
        invocation: &Invocation,
        options: GlobalOptions,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let piece = &invocation.piece;
        let index = options.subcommand_index;
        let subcommand = invocation.words[index].as_str();
        let arguments = &invocation.words[index + 1..];
        let is_shallow = invocation.level < 3;
        match subcommand {
            "add" if is_staging_everything(arguments) => {
                Err(DenialReason::AddEverything.into_denial(piece))
            }
            "add" => Ok(Vec::new()),
            "commit" => Ok(vec![Inspection::Commit(CommitRequest {
                piece: piece.clone(),
                arguments: arguments.to_vec(),
                directory: options.repository,
            })]),
            "push" if !options.overrides.is_empty() => {
                Err(DenialReason::PushGlobalOption.into_denial(piece))
            }
            "push" => Ok(vec![Inspection::Push(PushRequest {
                piece: piece.clone(),
                arguments: arguments.to_vec(),
                directory: options.repository,
                is_alone: invocation.is_alone,
            })]),
            "rebase" if is_shallow => Ok(Self::create_scripts(
                invocation,
                &options.repository,
                collect_rebase_scripts(arguments),
            )),
            "submodule" | "bisect" if is_shallow => Ok(Self::create_scripts(
                invocation,
                &options.repository,
                find_trigger_script(subcommand, arguments),
            )),
            "send-pack" | "http-push" => {
                let reason = DenialReason::PushPlumbing {
                    subcommand: subcommand.to_owned(),
                };
                Err(reason.into_denial(piece))
            }
            _ => self.expand_alias(invocation, options, command),
        }
    }

    pub(crate) fn invoke(
        &self,
        invocation: &Invocation,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let piece = &invocation.piece;
        let mut assigned = invocation.assigned.iter();
        if assigned.any(|name| name.starts_with("GIT_CONFIG")) {
            return Err(DenialReason::EnvironmentConfig.into_denial(piece));
        }
        let options = scan_global_options(invocation, &self.home);
        let Some(subcommand) = invocation.words.get(options.subcommand_index) else {
            if !invocation.is_alone && has_push_or_merge(command) {
                return Err(DenialReason::SubcommandFromInput.into_denial(piece));
            }
            return Ok(Vec::new());
        };
        if subcommand.starts_with(['$', '`']) {
            if has_push_or_merge(command) {
                return Err(DenialReason::RuntimeSubcommand.into_denial(piece));
            }
            return Ok(Vec::new());
        }
        if has_command_line_alias(&options.overrides) {
            return Err(DenialReason::CommandLineAlias.into_denial(piece));
        }
        self.inspect_subcommand(invocation, options, command)
    }
}
