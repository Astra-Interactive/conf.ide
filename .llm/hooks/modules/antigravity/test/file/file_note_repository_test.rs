use crate::api::NoteRepository;
use crate::file::FileNoteRepository;
use conf_hooks_core::model::SafeId;
use std::fs;

#[test]
fn given_duplicate_util_notes_for_same_file_when_loaded_then_deduplicated_to_latest() {
    let dir = std::env::temp_dir().join("agy_test_note_repo_1");
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    let repo = FileNoteRepository;
    let session = SafeId::from("session-1");
    let file_path = "src/foo/util/bar.rs";

    repo.add_util_note(&dir, &session, file_path, "first note")
        .unwrap();
    repo.add_util_note(&dir, &session, file_path, "latest note")
        .unwrap();

    let notes = repo.find_notes(&dir, &session);
    assert_eq!(Some("latest note".to_owned()), notes);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn given_util_notes_for_different_files_and_comment_note_when_loaded_then_combines_all_and_clears_on_delete()
 {
    let dir = std::env::temp_dir().join("agy_test_note_repo_2");
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    let repo = FileNoteRepository;
    let session = SafeId::from("session-2");

    repo.add_comment_note(&dir, &session, "comment note")
        .unwrap();
    repo.add_util_note(&dir, &session, "src/a.rs", "util note a")
        .unwrap();
    repo.add_util_note(&dir, &session, "src/b.rs", "util note b")
        .unwrap();

    let notes = repo.find_notes(&dir, &session).unwrap();
    assert!(notes.contains("comment note"));
    assert!(notes.contains("util note a"));
    assert!(notes.contains("util note b"));

    repo.delete_notes(&dir, &session).unwrap();
    assert_eq!(None, repo.find_notes(&dir, &session));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn given_interleaved_util_notes_and_malformed_line_when_loaded_then_keeps_latest_per_file() {
    let dir = std::env::temp_dir().join("agy_test_note_repo_3");
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    let repo = FileNoteRepository;
    let session = SafeId::from("session-3");

    repo.add_util_note(&dir, &session, "src/a.rs", "a1")
        .unwrap();
    repo.add_util_note(&dir, &session, "src/b.rs", "b1")
        .unwrap();
    repo.add_util_note(&dir, &session, "src/a.rs", "a2")
        .unwrap();

    let note_path = dir.join("agy-util-note-session-3");
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&note_path)
        .unwrap();
    std::io::Write::write_all(&mut file, b"not-json\n").unwrap();

    let notes = repo.find_notes(&dir, &session);
    assert_eq!(Some("a2\nb1".to_owned()), notes);
    fs::remove_dir_all(&dir).unwrap();
}
