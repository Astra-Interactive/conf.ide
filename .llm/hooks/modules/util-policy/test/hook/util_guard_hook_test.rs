use crate::hook::UtilGuardHook;
use crate::test::fake::FakeSourceFileRepository;
use crate::usecase::CheckUtilFilesUseCase;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{HookCall, HookOutcome};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn given_complex_util_write_payload_when_decided_then_returns_context_warning_with_guidance() {
    let mut code = "pub(crate) fn complex_fn() {\n".to_owned();
    for index in 0..40 {
        code.push_str(&format!("    let x_{index} = {index};\n"));
    }
    code.push_str("}\n");
    let mut files = BTreeMap::new();
    files.insert(PathBuf::from("/repo/src/foo/util/bar.rs"), code);
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let hook = UtilGuardHook::new(use_case);

    let payload = json!({
        "tool_name": "Write",
        "tool_input": {
            "file_path": "src/foo/util/bar.rs",
            "content": "pub(crate) fn complex_fn() {}\n"
        }
    });
    let call = HookCall {
        working_directory: PathBuf::from("/repo"),
        payload,
        arguments: Vec::new(),
    };
    let outcome = hook.decide(&call);
    match outcome {
        HookOutcome::Context { event_name, text } => {
            assert_eq!("PostToolUse", event_name);
            assert!(text.contains("util-guard:"));
            assert!(text.contains("policy/"));
            assert!(text.contains("strategy/"));
            assert!(text.contains("pipeline/"));
            assert!(text.contains("codec/"));
            assert!(text.contains("decorator/"));
            assert!(text.contains("patterns.md"));
            assert!(text.contains("arch-domain.md"));
        }
        _ => panic!("Expected Context outcome"),
    }
}

#[test]
fn given_clean_util_write_payload_when_decided_then_returns_pass() {
    let files = BTreeMap::new();
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let hook = UtilGuardHook::new(use_case);

    let payload = json!({
        "tool_name": "Write",
        "tool_input": {
            "file_path": "src/foo/util/bar.rs",
            "content": "pub(crate) fn bar() {}\n"
        }
    });
    let call = HookCall {
        working_directory: PathBuf::from("/repo"),
        payload,
        arguments: Vec::new(),
    };
    let outcome = hook.decide(&call);
    assert_eq!(HookOutcome::Pass, outcome);
}

#[test]
fn given_apply_patch_payload_targeting_complex_util_file_when_decided_then_returns_context_warning()
{
    let mut code = "pub(crate) fn complex_fn() {\n".to_owned();
    for index in 0..40 {
        code.push_str(&format!("    let x_{index} = {index};\n"));
    }
    code.push_str("}\n");
    let mut files = BTreeMap::new();
    files.insert(PathBuf::from("/repo/src/foo/util/bar.rs"), code);
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let hook = UtilGuardHook::new(use_case);

    let patch_text = concat!(
        "*** Update File: src/foo/util/bar.rs\n",
        "+pub(crate) fn complex_fn() {}\n",
        "*** End Patch\n"
    );
    let payload = json!({
        "tool_name": "apply_patch",
        "tool_input": {
            "patch": patch_text
        }
    });
    let call = HookCall {
        working_directory: PathBuf::from("/repo"),
        payload,
        arguments: Vec::new(),
    };
    let outcome = hook.decide(&call);
    assert!(matches!(outcome, HookOutcome::Context { .. }));
}
