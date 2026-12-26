use crate::file::FileNoteRepository;
use crate::model::{AgyEvent, AgyReply, SessionId, SiblingOutput, SiblingRun, ThreadKind};
use crate::test::fake::FakeSiblingRunner;
use crate::usecase::{RecordPromptUseCase, ReviewToolResultUseCase};
use conf_hooks_core::fixture::scratch::fake::FakeScratchDirectory;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

fn build_event(session_id: &str, tool_name: &str, path: &str, content: &str) -> AgyEvent {
    AgyEvent {
        session_id: SessionId(session_id.to_owned()),
        project_directory: "/repo".to_owned(),
        working_directory: "/repo".to_owned(),
        thread: ThreadKind::Main,
        payload: json!({
            "toolCall": {
                "name": tool_name,
                "args": {
                    "Path": path,
                    "Content": content,
                    "Replacement": content
                }
            }
        }),
    }
}

fn build_prompt_event(session_id: &str, input: &str) -> AgyEvent {
    AgyEvent {
        session_id: SessionId(session_id.to_owned()),
        project_directory: "/repo".to_owned(),
        working_directory: "/repo".to_owned(),
        thread: ThreadKind::Main,
        payload: json!({"invocationNum": 1, "lastUserInput": input}),
    }
}

fn build_context_run(text: &str) -> SiblingRun {
    SiblingRun::Finished(SiblingOutput {
        exit_code: Some(0),
        stdout: json!({"hookSpecificOutput": {"additionalContext": text}}).to_string(),
        stderr: "".to_owned(),
    })
}

fn create_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn given_write_and_edit_on_same_util_file_when_reviewed_then_util_guard_invoked_and_deduplicated_on_pre_invocation()
 {
    let dir = create_temp_dir("agy_test_review_1");
    let mut responses = BTreeMap::new();
    responses.insert(
        "comment-guard".to_owned(),
        vec![build_context_run(""), build_context_run("")],
    );
    responses.insert(
        "util-guard".to_owned(),
        vec![
            build_context_run("util-guard: v1"),
            build_context_run("util-guard: v2"),
        ],
    );

    let runner = Arc::new(FakeSiblingRunner::new(responses));
    let repo = Arc::new(FileNoteRepository);
    let scratch = Arc::new(FakeScratchDirectory::new(dir.clone()));

    let review_case = ReviewToolResultUseCase::new(runner.clone(), repo.clone(), scratch.clone());
    let record_case = RecordPromptUseCase::new(runner.clone(), repo.clone(), scratch.clone());

    let event_write = build_event(
        "sess-1",
        "write_file",
        "/repo/src/foo/util/bar.rs",
        "fn foo() {}",
    );
    assert_eq!(AgyReply::Empty, review_case.invoke(&event_write).unwrap());

    let event_edit = build_event(
        "sess-1",
        "edit_file",
        "/repo/src/foo/util/bar.rs",
        "fn bar() {}",
    );
    assert_eq!(AgyReply::Empty, review_case.invoke(&event_edit).unwrap());

    assert_eq!(2, runner.count_calls("util-guard"));
    assert_eq!(2, runner.count_calls("comment-guard"));

    let prompt_event = build_prompt_event("sess-1", "fix bug");
    let reply = record_case.invoke(&prompt_event).unwrap();
    match reply {
        AgyReply::Inject { note } => {
            assert_eq!("util-guard: v2", note);
        }
        _ => panic!("Expected Inject reply"),
    }

    let reply_second = record_case.invoke(&prompt_event).unwrap();
    assert_eq!(AgyReply::Empty, reply_second);

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn given_edits_on_two_util_files_and_comment_warning_when_reviewed_then_both_util_notes_and_comment_note_injected()
 {
    let dir = create_temp_dir("agy_test_review_2");
    let mut responses = BTreeMap::new();
    responses.insert(
        "comment-guard".to_owned(),
        vec![build_context_run("comment warning")],
    );
    responses.insert(
        "util-guard".to_owned(),
        vec![
            build_context_run("util warning a"),
            build_context_run("util warning b"),
        ],
    );

    let runner = Arc::new(FakeSiblingRunner::new(responses));
    let repo = Arc::new(FileNoteRepository);
    let scratch = Arc::new(FakeScratchDirectory::new(dir.clone()));

    let review_case = ReviewToolResultUseCase::new(runner.clone(), repo.clone(), scratch.clone());
    let record_case = RecordPromptUseCase::new(runner.clone(), repo.clone(), scratch.clone());

    let event_a = build_event(
        "sess-2",
        "write_file",
        "/repo/src/foo/util/a.rs",
        "fn a() {}",
    );
    assert_eq!(AgyReply::Empty, review_case.invoke(&event_a).unwrap());

    let event_b = build_event(
        "sess-2",
        "write_file",
        "/repo/src/foo/util/b.rs",
        "fn b() {}",
    );
    assert_eq!(AgyReply::Empty, review_case.invoke(&event_b).unwrap());

    let prompt_event = build_prompt_event("sess-2", "do work");
    let reply = record_case.invoke(&prompt_event).unwrap();
    match reply {
        AgyReply::Inject { note } => {
            assert!(note.contains("comment warning"));
            assert!(note.contains("util warning a"));
            assert!(note.contains("util warning b"));
        }
        _ => panic!("Expected Inject reply"),
    }

    fs::remove_dir_all(&dir).unwrap();
}
