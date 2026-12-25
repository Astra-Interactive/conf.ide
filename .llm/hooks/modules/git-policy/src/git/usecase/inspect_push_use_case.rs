use crate::caller::api::CallerRepository;
use crate::caller::model::{Caller, CallerIdentity};
use crate::git::api::GitRepository;
use crate::git::model::PushArguments;
use crate::git::util::{
    collect_mapped_destinations, find_branch_name, is_protected_branch, parse_push_arguments,
};
use crate::model::{Denial, DenialReason, Inspection, OwnershipRequest, PushRequest};
use crate::util::StrExt;
use std::sync::Arc;

pub(crate) struct InspectPushUseCase {
    git_repository: Arc<dyn GitRepository>,
    caller_repository: Arc<dyn CallerRepository>,
}

impl InspectPushUseCase {
    pub(crate) fn new(
        git_repository: Arc<dyn GitRepository>,
        caller_repository: Arc<dyn CallerRepository>,
    ) -> Self {
        Self {
            git_repository,
            caller_repository,
        }
    }

    fn load_output(
        &self,
        request: &PushRequest,
        command: &str,
        arguments: &[&str],
    ) -> Result<String, Denial> {
        self.git_repository
            .load_output(&request.directory, arguments)
            .map_err(|error| error.into_denial(&request.piece, command))
    }

    fn load_default_heads(
        &self,
        request: &PushRequest,
        command: &str,
        remote: &str,
    ) -> Result<Vec<String>, Denial> {
        let mut heads = Vec::new();
        let fallback = (remote != "origin").then_some("origin");
        for name in std::iter::once(remote).chain(fallback) {
            let prefix = format!("refs/remotes/{name}/");
            let reference = format!("{prefix}HEAD");
            let lookup = ["symbolic-ref", "--quiet", reference.as_str()];
            let head = self.load_output(request, command, &lookup)?;
            if let Some(branch) = head.strip_prefix(&prefix) {
                heads.push(branch.to_owned());
            }
        }
        Ok(heads)
    }

    fn load_configured_refspecs(
        &self,
        request: &PushRequest,
        command: &str,
        remote: &str,
    ) -> Result<Vec<String>, Denial> {
        let key = format!("remote.{remote}.push");
        let lookup = ["config", "--get-all", key.as_str()];
        let text = self.load_output(request, command, &lookup)?;
        let words = text.split_spaces();
        let configured: Vec<String> = words.into_iter().map(str::to_owned).collect();
        let deny = |reason: DenialReason| Err(reason.into_denial(&request.piece));
        let remote = remote.to_owned();
        if configured.iter().any(|spec| spec.starts_with('+')) {
            return deny(DenialReason::ConfiguredForce { remote });
        }
        let is_matching = |spec: &String| spec.trim_start_matches('+').starts_with(':');
        if configured.iter().any(is_matching) {
            return deny(DenialReason::ConfiguredMatching { remote });
        }
        let mirror = format!("remote.{remote}.mirror");
        let lookup = ["config", "--bool", "--get", mirror.as_str()];
        if self.load_output(request, command, &lookup)? == "true" {
            return deny(DenialReason::ConfiguredMirror { remote });
        }
        Ok(configured)
    }

    fn resolve_destinations(
        &self,
        request: &PushRequest,
        command: &str,
        spec: &str,
        configured: &[String],
        is_upstream: bool,
    ) -> Result<Vec<String>, Denial> {
        let mut source = spec.to_owned();
        if spec == "HEAD" || spec == "@" {
            let lookup = ["symbolic-ref", "--quiet", "HEAD"];
            let head = self.load_output(request, command, &lookup)?;
            if !head.is_empty() {
                source = head;
            }
        }
        let lookup = ["rev-parse", "--symbolic-full-name", source.as_str()];
        let full_name = self.load_output(request, command, &lookup)?;
        let source_ref = if full_name.is_empty() {
            source.clone()
        } else {
            full_name
        };
        let mut destinations = collect_mapped_destinations(&source, &source_ref, configured);
        if is_upstream && source_ref.starts_with("refs/heads/") {
            let format = "--format=%(upstream:remoteref)";
            let lookup = ["for-each-ref", format, source_ref.as_str()];
            destinations.push(self.load_output(request, command, &lookup)?);
        }
        destinations.push(source_ref);
        Ok(destinations)
    }

    fn load_destinations(
        &self,
        request: &PushRequest,
        command: &str,
        arguments: &PushArguments,
    ) -> Result<Vec<String>, Denial> {
        let configured = self.load_configured_refspecs(request, command, &arguments.remote)?;
        let lookup = ["config", "--get", "push.default"];
        let default_mode = self.load_output(request, command, &lookup)?;
        let is_upstream = matches!(default_mode.as_str(), "upstream" | "tracking");
        let mut destinations = Vec::new();
        for spec in &arguments.refspecs {
            match spec.split_once(':') {
                Some((_, target)) => destinations.push(target.to_owned()),
                None if arguments.is_delete => destinations.push(spec.clone()),
                None => destinations.extend(self.resolve_destinations(
                    request,
                    command,
                    spec,
                    &configured,
                    is_upstream,
                )?),
            }
        }
        Ok(destinations)
    }

    fn check_remote(
        &self,
        request: &PushRequest,
        command: &str,
        remote: &str,
    ) -> Result<(), Denial> {
        let key = format!("remote.{remote}.url");
        let lookup = ["config", "--get", key.as_str()];
        let urls = self
            .git_repository
            .load_lines(&request.directory, &lookup, true)
            .map_err(|error| error.into_denial(&request.piece, command))?;
        if urls.is_empty() {
            let reason = DenialReason::UnknownRemote {
                remote: remote.to_owned(),
            };
            return Err(reason.into_denial(&request.piece));
        }
        Ok(())
    }

    pub(crate) fn invoke(
        &self,
        request: &PushRequest,
        command: &str,
        identity: &CallerIdentity,
    ) -> Result<Vec<Inspection>, Denial> {
        let piece = &request.piece;
        if !request.is_alone {
            return Err(DenialReason::PushNotAlone.into_denial(piece));
        }
        if !self.git_repository.is_directory(&request.directory) {
            return Err(DenialReason::MissingDirectory.into_denial(piece));
        }
        let parsed = parse_push_arguments(&request.arguments);
        let arguments = parsed.map_err(|reason| reason.into_denial(piece))?;
        let heads = self.load_default_heads(request, command, &arguments.remote)?;
        let destinations = self.load_destinations(request, command, &arguments)?;
        let mut names: Vec<String> = Vec::new();
        let branches = destinations
            .iter()
            .filter_map(|destination| find_branch_name(destination));
        for name in branches {
            if !name.is_empty() && !names.iter().any(|known| known == name) {
                names.push(name.to_owned());
            }
        }
        let mut pushed = names.iter();
        if let Some(name) = pushed.find(|name| is_protected_branch(name, &heads)) {
            let reason = DenialReason::ProtectedBranch { name: name.clone() };
            return Err(reason.into_denial(piece));
        }
        let caller = self.caller_repository.load_caller(identity);
        if !caller.may_push {
            let reason = DenialReason::PushOutsideAgent {
                agents: Caller::PUSHING.join(", "),
                caller: caller.description,
            };
            return Err(reason.into_denial(piece));
        }
        self.check_remote(request, command, &arguments.remote)?;
        Ok(vec![Inspection::Ownership(OwnershipRequest {
            piece: piece.clone(),
            directory: request.directory.clone(),
            remote: arguments.remote,
            names,
            heads,
        })])
    }
}
