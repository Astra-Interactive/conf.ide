use crate::caller::model::{Caller, CallerIdentity};
use crate::git::usecase::InspectPushUseCase;
use crate::model::{DenialReason, Inspection, PushRequest};
use crate::test::caller::fake::FakeCallerRepository;
use crate::test::git::fake::FakeGitRepository;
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

#[test]
fn given_not_alone_push_when_invoked_then_returns_push_not_alone_denial() {
    let mut directories = BTreeMap::new();
    directories.insert("/work".to_owned(), AtomicUsize::new(0));
    let repository = Arc::new(FakeGitRepository::new(directories));
    let caller_repo = Arc::new(FakeCallerRepository::new(build_pushing_caller()));
    let use_case = InspectPushUseCase::new(repository.clone(), caller_repo);

    let request = PushRequest {
        piece: "git push -u origin feat/x".to_owned(),
        arguments: vec!["-u".to_owned(), "origin".to_owned(), "feat/x".to_owned()],
        directory: "/work".to_owned(),
        is_alone: false,
    };
    let identity = CallerIdentity {
        agent_type: Some("pr-creator".to_owned()),
        directory: PathBuf::from("/work"),
        session: None,
    };

    let result = use_case.invoke(&request, "git push -u origin feat/x", &identity);
    assert!(result.is_err());
    let denial = result.unwrap_err();
    assert_eq!(denial.reason, DenialReason::PushNotAlone);
    let msg = denial.to_message();
    assert!(msg.contains("git -C <dir> push"));
    assert!(msg.contains("cd <dir> && git push"));
}

#[test]
fn given_alone_push_when_invoked_then_returns_ownership_inspection() {
    let mut directories = BTreeMap::new();
    directories.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let repository = Arc::new(FakeGitRepository::new(directories));
    let caller_repo = Arc::new(FakeCallerRepository::new(build_pushing_caller()));
    let use_case = InspectPushUseCase::new(repository.clone(), caller_repo);

    let request = PushRequest {
        piece: "git push -u origin feat/x".to_owned(),
        arguments: vec!["-u".to_owned(), "origin".to_owned(), "feat/x".to_owned()],
        directory: "/abs/dir".to_owned(),
        is_alone: true,
    };
    let identity = CallerIdentity {
        agent_type: Some("pr-creator".to_owned()),
        directory: PathBuf::from("/abs/dir"),
        session: None,
    };

    let result = use_case.invoke(&request, "git push -u origin feat/x", &identity);
    assert!(result.is_ok());
    let inspections = result.unwrap();
    assert_eq!(inspections.len(), 1);
    assert!(matches!(inspections[0], Inspection::Ownership(_)));
    assert!(repository.count_queries("/abs/dir") > 0);
}

#[test]
fn given_protected_branch_when_invoked_then_returns_protected_branch_denial() {
    let mut directories = BTreeMap::new();
    directories.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let repository = Arc::new(FakeGitRepository::new(directories));
    let caller_repo = Arc::new(FakeCallerRepository::new(build_pushing_caller()));
    let use_case = InspectPushUseCase::new(repository.clone(), caller_repo);

    let request = PushRequest {
        piece: "git push -u origin main".to_owned(),
        arguments: vec!["-u".to_owned(), "origin".to_owned(), "main".to_owned()],
        directory: "/abs/dir".to_owned(),
        is_alone: true,
    };
    let identity = CallerIdentity {
        agent_type: Some("pr-creator".to_owned()),
        directory: PathBuf::from("/abs/dir"),
        session: None,
    };

    let result = use_case.invoke(&request, "git push -u origin main", &identity);
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().reason,
        DenialReason::ProtectedBranch {
            name: "main".to_owned()
        }
    );
}

#[test]
fn given_forced_push_when_invoked_then_returns_forced_push_denial() {
    let mut directories = BTreeMap::new();
    directories.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let repository = Arc::new(FakeGitRepository::new(directories));
    let caller_repo = Arc::new(FakeCallerRepository::new(build_pushing_caller()));
    let use_case = InspectPushUseCase::new(repository.clone(), caller_repo);

    let request = PushRequest {
        piece: "git push --force origin feat/x".to_owned(),
        arguments: vec![
            "--force".to_owned(),
            "origin".to_owned(),
            "feat/x".to_owned(),
        ],
        directory: "/abs/dir".to_owned(),
        is_alone: true,
    };
    let identity = CallerIdentity {
        agent_type: Some("pr-creator".to_owned()),
        directory: PathBuf::from("/abs/dir"),
        session: None,
    };

    let result = use_case.invoke(&request, "git push --force origin feat/x", &identity);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().reason, DenialReason::ForcedPush);
}

#[test]
fn given_non_pushing_caller_when_invoked_then_returns_push_outside_agent_denial() {
    let mut directories = BTreeMap::new();
    directories.insert("/abs/dir".to_owned(), AtomicUsize::new(0));
    let repository = Arc::new(FakeGitRepository::new(directories));
    let caller = Caller {
        may_commit: true,
        may_push: false,
        description: "some agent".to_owned(),
    };
    let caller_repo = Arc::new(FakeCallerRepository::new(caller));
    let use_case = InspectPushUseCase::new(repository.clone(), caller_repo);

    let request = PushRequest {
        piece: "git push -u origin feat/x".to_owned(),
        arguments: vec!["-u".to_owned(), "origin".to_owned(), "feat/x".to_owned()],
        directory: "/abs/dir".to_owned(),
        is_alone: true,
    };
    let identity = CallerIdentity {
        agent_type: Some("pr-creator".to_owned()),
        directory: PathBuf::from("/abs/dir"),
        session: None,
    };

    let result = use_case.invoke(&request, "git push -u origin feat/x", &identity);
    assert!(result.is_err());
    let denial = result.unwrap_err();
    assert!(matches!(
        denial.reason,
        DenialReason::PushOutsideAgent { .. }
    ));
}
