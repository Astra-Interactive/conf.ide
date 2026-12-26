use crate::caller::model::Caller;
use crate::gh::usecase::InspectGhUseCase;
use crate::git::usecase::{
    InspectCommitUseCase, InspectGitUseCase, InspectOwnershipUseCase, InspectPushUseCase,
};
use crate::hook::GitGuardHook;
use crate::model::{DenialReason, HomeDirectory};
use crate::shell::expander::ScriptExpander;
use crate::test::caller::fake::FakeCallerRepository;
use crate::test::gh::fake::FakeGhAliasRepository;
use crate::test::git::fake::FakeGitRepository;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{HookCall, HookOutcome};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

fn build_pushing_caller() -> Caller {
    Caller {
        may_commit: true,
        may_push: true,
        description: "pr-creator".to_owned(),
    }
}

fn build_hook(git: Arc<FakeGitRepository>, caller: Caller) -> GitGuardHook {
    let caller_repo = Arc::new(FakeCallerRepository::new(caller));
    let gh = Arc::new(FakeGhAliasRepository::new());
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home.clone());
    let inspect_git = InspectGitUseCase::new(git.clone(), home);
    let inspect_gh = InspectGhUseCase::new(gh);
    let inspect_commit = InspectCommitUseCase::new(git.clone(), caller_repo.clone());
    let inspect_push = InspectPushUseCase::new(git.clone(), caller_repo);
    let inspect_ownership = InspectOwnershipUseCase::new(git.clone());
    GitGuardHook::new(
        "/work".to_owned(),
        expander,
        inspect_git,
        inspect_gh,
        inspect_commit,
        inspect_push,
        inspect_ownership,
    )
}

fn build_call(command: &str, cwd: &str) -> HookCall {
    HookCall {
        working_directory: PathBuf::from(cwd),
        payload: json!({
            "hook_event_name": "PreToolUse",
            "tool_name": "Bash",
            "cwd": cwd,
            "agent_type": "pr-creator",
            "tool_input": { "command": command }
        }),
        arguments: Vec::new(),
    }
}

#[test]
fn given_git_push_when_decide_then_passes() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    assert_eq!(outcome, HookOutcome::Pass);
}

#[test]
fn given_git_dash_c_push_when_decide_then_passes_and_queries_directory() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git.clone(), build_pushing_caller());

    let call = build_call("git -C /abs/dir push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    assert_eq!(outcome, HookOutcome::Pass);
    assert!(git.count_queries("/abs/dir") > 0);
}

#[test]
fn given_cd_and_push_when_decide_then_passes_and_queries_target_dir() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git.clone(), build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    assert_eq!(outcome, HookOutcome::Pass);
    assert!(git.count_queries("/abs/dir") > 0);
    assert_eq!(git.count_queries("/work"), 0);
}

#[test]
fn given_relative_sub_cd_push_when_decide_then_passes() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work/./sub".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd ./sub && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    assert_eq!(outcome, HookOutcome::Pass);
}

#[test]
fn given_relative_sibling_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work/../sibling".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd ../sibling && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_parent_link_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/link/../repo".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/link/../repo && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_semi_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir; git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_or_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir || git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_amp_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir & git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_newline_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir\ngit push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_grouped_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("(cd /abs/dir) && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_cd_dash_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd - && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_relative_non_safe_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd subdir && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_absolute_cd_path_binary_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("/usr/bin/cd /abs/dir && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_variable_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd $DIR && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_redirected_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir >/tmp/x && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_cd_out_redirect_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir>/tmp/out && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_cd_in_redirect_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir</tmp/in && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_cd_amp_redirect_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call(
        "cd /abs/dir&>/tmp/out && git push -u origin feat/x",
        "/work",
    );
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_cd_backslash_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /tmp/work\\ && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_chained_echo_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call(
        "cd /abs/dir && echo hi && git push -u origin feat/x",
        "/work",
    );
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_trailing_semicolon_cd_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin feat/x;", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_push_redirect_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin feat/x >/tmp/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_push_herestring_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin feat/x <<< hi", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_standalone_push_redirect_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("git push -u origin feat/x >/tmp/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_main_push_redirect_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("git push -u origin main>/dev/null", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_trailing_newline_push_when_decide_then_passes() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("git push -u origin feat/x\n", "/work");
    let outcome = hook.decide(&call);
    assert_eq!(outcome, HookOutcome::Pass);
}

#[test]
fn given_cd_and_trailing_newline_push_when_decide_then_passes() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin feat/x\n", "/work");
    let outcome = hook.decide(&call);
    assert_eq!(outcome, HookOutcome::Pass);
}

#[test]
fn given_cd_and_trailing_semi_newline_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin feat/x;\n", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_amp_trailing_newline_push_when_decide_then_blocks_push_not_alone() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/work".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("git push -u origin feat/x &\n", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::PushNotAlone.to_string()));
}

#[test]
fn given_protected_branch_push_when_decide_then_blocks_protected_branch() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push -u origin main", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    let expected_reason = DenialReason::ProtectedBranch {
        name: "main".to_owned(),
    };
    assert!(reason.contains(&expected_reason.to_string()));
}

#[test]
fn given_forced_push_when_decide_then_blocks_forced_push() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let hook = build_hook(git, build_pushing_caller());

    let call = build_call("cd /abs/dir && git push --force origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    assert!(reason.contains(&DenialReason::ForcedPush.to_string()));
}

#[test]
fn given_non_pushing_caller_when_decide_then_blocks_push_outside_agent() {
    let mut dirs = BTreeMap::new();
    dirs.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let git = Arc::new(FakeGitRepository::new(dirs));
    let caller = Caller {
        may_commit: true,
        may_push: false,
        description: "non-pushing agent".to_owned(),
    };
    let hook = build_hook(git, caller);

    let call = build_call("cd /abs/dir && git push -u origin feat/x", "/work");
    let outcome = hook.decide(&call);
    let HookOutcome::Block { reason } = outcome else {
        panic!("expected block");
    };
    let expected_reason = DenialReason::PushOutsideAgent {
        agents: "pr-creator, linter-rollout".to_owned(),
        caller: "non-pushing agent".to_owned(),
    };
    assert!(reason.contains(&expected_reason.to_string()));
}
