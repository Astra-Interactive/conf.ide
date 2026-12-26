use crate::api::NoteRepository;
use crate::model::NoteError;
use crate::util::StrExt;
use conf_hooks_core::model::SafeId;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(crate) struct FileNoteRepository;

impl FileNoteRepository {
    fn resolve_note_path(scratch: &Path, session: &SafeId) -> PathBuf {
        scratch.join(format!("agy-comment-note-{session}"))
    }

    fn resolve_util_note_path(scratch: &Path, session: &SafeId) -> PathBuf {
        scratch.join(format!("agy-util-note-{session}"))
    }

    fn resolve_prompt_path(scratch: &Path, session: &SafeId) -> PathBuf {
        scratch.join(format!("agy-last-prompt-{session}"))
    }

    fn format_digest(prompt: &str) -> String {
        format!("{:x}", Sha256::digest(prompt))
    }

    fn read_util_notes(path: &Path) -> Map<String, Value> {
        let Ok(stored) = fs::read_to_string(path) else {
            return Map::new();
        };
        let mut notes = Map::new();
        for line in stored.lines() {
            let Ok(entry) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let file_path = entry.get("file_path").and_then(Value::as_str);
            let note = entry.get("note").and_then(Value::as_str);
            if let (Some(file_path), Some(note)) = (file_path, note) {
                notes.insert(file_path.to_owned(), Value::String(note.to_owned()));
            }
        }
        notes
    }

    fn remove_file_if_present(path: PathBuf) -> Result<(), NoteError> {
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(NoteError::Delete {
                path,
                source: error.into(),
            }),
        }
    }
}

impl NoteRepository for FileNoteRepository {
    fn has_prompt(&self, scratch: &Path, session: &SafeId, prompt: &str) -> bool {
        let Ok(stored) = fs::read(Self::resolve_prompt_path(scratch, session)) else {
            return false;
        };
        String::from_utf8_lossy(&stored).trim_unicode() == Self::format_digest(prompt)
    }

    fn save_prompt(&self, scratch: &Path, session: &SafeId, prompt: &str) -> Result<(), NoteError> {
        let path = Self::resolve_prompt_path(scratch, session);
        match fs::write(&path, Self::format_digest(prompt)) {
            Ok(()) => Ok(()),
            Err(error) => Err(NoteError::Write {
                path,
                source: error.into(),
            }),
        }
    }

    fn find_notes(&self, scratch: &Path, session: &SafeId) -> Option<String> {
        let mut sections: Vec<String> = Vec::new();
        if let Ok(stored) = fs::read(Self::resolve_note_path(scratch, session)) {
            let normalized = String::from_utf8_lossy(&stored).normalize_newlines();
            let trimmed = normalized.trim_unicode();
            if !trimmed.is_empty() {
                sections.push(trimmed.to_owned());
            }
        }
        let util_notes = Self::read_util_notes(&Self::resolve_util_note_path(scratch, session));
        for note in util_notes.values().filter_map(Value::as_str) {
            let trimmed = note.trim_unicode();
            if !trimmed.is_empty() {
                sections.push(trimmed.to_owned());
            }
        }
        (!sections.is_empty()).then(|| sections.join("\n"))
    }

    fn delete_notes(&self, scratch: &Path, session: &SafeId) -> Result<(), NoteError> {
        Self::remove_file_if_present(Self::resolve_note_path(scratch, session))?;
        Self::remove_file_if_present(Self::resolve_util_note_path(scratch, session))
    }

    fn add_comment_note(
        &self,
        scratch: &Path,
        session: &SafeId,
        note: &str,
    ) -> Result<(), NoteError> {
        let path = Self::resolve_note_path(scratch, session);
        let line = format!("{note}\n");
        let opened = OpenOptions::new().append(true).create(true).open(&path);
        opened
            .and_then(|mut notes| notes.write_all(line.as_bytes()))
            .map_err(|error| NoteError::Write {
                path,
                source: error.into(),
            })
    }

    fn add_util_note(
        &self,
        scratch: &Path,
        session: &SafeId,
        file_path: &str,
        note: &str,
    ) -> Result<(), NoteError> {
        let path = Self::resolve_util_note_path(scratch, session);
        let record = json!({
            "file_path": file_path,
            "note": note,
        });
        let line = format!("{record}\n");
        let opened = OpenOptions::new().append(true).create(true).open(&path);
        opened
            .and_then(|mut notes| notes.write_all(line.as_bytes()))
            .map_err(|error| NoteError::Write {
                path,
                source: error.into(),
            })
    }
}
