#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
pub(crate) enum DenialReason {
    #[error(
        "stage explicit paths with git add <paths>; never git add -A, --all or . (git-commits skill)."
    )]
    AddEverything,
    #[error("never git commit -a or --all; stage explicit paths first (git-commits skill).")]
    CommitEverything,
    #[error("no --author: the author is whoever git config resolves to (git-commits skill).")]
    Author,
    #[error("no Co-authored-by trailer (git-commits skill).")]
    CoAuthor,
    #[error(
        "HEAD is already on a remote branch; amending it rewrites pushed history (git-commits skill)."
    )]
    AmendPushed,
    #[error(
        "git commit runs only in a committing agent ({agents}); everyone else leaves the commit to pr-creator (git-commits skill, subagents.md). This call came from {caller}."
    )]
    CommitOutsideAgent { agents: String, caller: String },
    #[error(
        "git {arguments} failed ({detail}), so the push cannot be checked; the user pushes (git-commits skill)."
    )]
    LookupFailed { arguments: String, detail: String },
    #[error(
        "no push to {remote}: name a configured remote (git remote -v), not a URL or an unknown name; the branch check reads its remote-tracking refs (git-commits skill)."
    )]
    UnknownRemote { remote: String },
    #[error(
        "no push to {name}: the last commit on {remote}/{name} is not yours (git config user.email, guard.email) and {remote}/{name} has no first-parent commits of its own past the protected branches, so who started the branch cannot be told; the user pushes (git-commits skill)."
    )]
    NoOwnCommits { name: String, remote: String },
    #[error(
        "no push to {name}: the last commit on {remote}/{name} is not yours (git config user.email, guard.email) and no remote-tracking ref of a protected branch of {remote} marks where it starts, so who started the branch cannot be told; the user pushes (git-commits skill)."
    )]
    NoProtectedBase { name: String, remote: String },
    #[error(
        "no push to {name}: {remote}/{name} is someone else's branch, neither its last commit nor the first commit on its first-parent line after the protected branches is yours (git config user.email, guard.email). If refs/remotes/{remote}/{name} is stale, run git fetch {remote} and push again; otherwise the user pushes (git-commits skill)."
    )]
    ForeignBranch { name: String, remote: String },
    #[error(
        "remote.{remote}.push forces the push; no forced push; the user runs it (git-commits skill, pull-request skill)."
    )]
    ConfiguredForce { remote: String },
    #[error(
        "remote.{remote}.push holds a matching refspec, which pushes every branch the remote has (git-commits skill)."
    )]
    ConfiguredMatching { remote: String },
    #[error("remote.{remote}.mirror makes every push a forced mirror (git-commits skill).")]
    ConfiguredMirror { remote: String },
    #[error(
        "git push runs as a Bash call of its own, a plain git push (or git -C <dir> push, or cd <dir> && git push with a literal / or ./ path without ..) with nothing before or after it and no wrapper, alias script, variable or substitution: git push -u origin <branch> (git-commits skill)."
    )]
    PushNotAlone,
    #[error(
        "git push from a directory that does not exist when the command is checked; push from the repository itself (git-commits skill)."
    )]
    MissingDirectory,
    #[error(
        "the arguments of git push are written out literally: no variable, substitution or brace (git-commits skill)."
    )]
    DynamicArgument,
    #[error("no forced push; the user runs it (git-commits skill, pull-request skill).")]
    ForcedPush,
    #[error(
        "no git push {option}: it runs a command of its own on the remote side (git-commits skill)."
    )]
    RemoteProgram { option: String },
    #[error(
        "no git push {option}: it can update or delete a protected branch or someone else's; push one named feature branch (git-commits skill)."
    )]
    EveryBranch { option: String },
    #[error("name the remote and the branch: git push -u origin <branch> (git-commits skill).")]
    UnnamedBranch,
    #[error(
        "the remote and the refspec of git push are written out literally: no variable, substitution, brace, wildcard or revision expression (git-commits skill)."
    )]
    DynamicRefspec,
    #[error("a : refspec pushes every matching branch; name the branch (git-commits skill).")]
    MatchingRefspec,
    #[error(
        "no push to {name}: main, master, dev, develop, release, release/* and the remote's default branch change only through a pull request the user merges; push a feature branch (git-commits skill)."
    )]
    ProtectedBranch { name: String },
    #[error(
        "git push runs only in a pushing agent ({agents}); otherwise the user pushes (git-commits skill). This call came from {caller}."
    )]
    PushOutsideAgent { agents: String, caller: String },
    #[error(
        "no gh api graphql call that merges or moves a ref, or whose query comes from a file or a variable (git-commits skill)."
    )]
    GraphqlWrite,
    #[error(
        "no gh api call that moves a branch, merges or commits a file: a branch changes only by a push of a feature branch, and the user merges (git-commits skill)."
    )]
    ApiWrite,
    #[error("a gh command built at run time cannot be checked (git-commits skill).")]
    RuntimeGhCommand,
    #[error(
        "no gh pr merge: merging updates the base branch; the user merges (git-commits skill)."
    )]
    PullRequestMerge,
    #[error(
        "no gh repo sync: it moves a branch, the default one unless --branch names another; the user runs it (git-commits skill)."
    )]
    RepositorySync,
    #[error(
        "no new gh alias: an alias can hide gh pr merge from this check; the user defines aliases (git-commits skill)."
    )]
    GhAliasDefinition,
    #[error(
        "no git config through the environment (GIT_CONFIG_*): it can define an alias or redirect a push past this check (git-commits skill)."
    )]
    EnvironmentConfig,
    #[error(
        "git whose subcommand comes from its input (xargs) cannot be checked next to a push; run git push as a plain command (git-commits skill)."
    )]
    SubcommandFromInput,
    #[error(
        "a git subcommand built at run time cannot be checked next to a push (git-commits skill)."
    )]
    RuntimeSubcommand,
    #[error(
        "no git alias or include defined on the command line (-c, --config-env): it hides the command from this check (git-commits skill)."
    )]
    CommandLineAlias,
    #[error(
        "no global option on git push other than -C (-c, --config-env, --git-dir, --work-tree, --namespace): it can force the push or change where it goes (git-commits skill)."
    )]
    PushGlobalOption,
    #[error(
        "no git {subcommand}: it is push plumbing; a pushing agent pushes with git push (git-commits skill)."
    )]
    PushPlumbing { subcommand: String },
    #[error(
        "git alias chain too deep to check; run the git command it stands for (git-commits skill)."
    )]
    AliasTooDeep,
    #[error(
        "a command whose name is built at run time, or that a wrapper option hides (env -S), cannot be checked next to a push or a merge; run git push as a plain command (git-commits skill)."
    )]
    RuntimeCommandName,
    #[error("shells nested too deep to check next to a push or a merge (git-commits skill).")]
    NestedTooDeep,
    #[error(
        "a shell that reads its script from a pipe cannot be checked next to a push or a merge; run git push as a plain command (git-commits skill)."
    )]
    PipedShell,
    #[error(
        "git-guard failed on this command ({exception}: {message}); split it into plain commands, or report the failure to the user."
    )]
    CheckFailed { exception: String, message: String },
}
