use crate::api::NoteRepository;
use crate::model::NoteError;
use crate::util::StrExt;
use conf_hooks_core::model::SafeId;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(crate) struct FileNoteRepository;

impl FileNoteRepository {
    fn resolve_note_path(scratch: &Path, session: &SafeId) -> PathBuf {
        scratch.join(format!("agy-comment-note-{session}"))
    }

    fn resolve_prompt_path(scratch: &Path, session: &SafeId) -> PathBuf {
        scratch.join(format!("agy-last-prompt-{session}"))
    }

    fn format_digest(prompt: &str) -> String {
        format!("{:x}", Sha256::digest(prompt))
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

    fn find_comment_note(&self, scratch: &Path, session: &SafeId) -> Option<String> {
        let stored = fs::read(Self::resolve_note_path(scratch, session)).ok()?;
        let text = String::from_utf8_lossy(&stored).normalize_newlines();
        Some(text.trim_unicode().to_owned())
    }

    fn delete_comment_note(&self, scratch: &Path, session: &SafeId) -> Result<(), NoteError> {
        let path = Self::resolve_note_path(scratch, session);
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(NoteError::Delete {
                path,
                source: error.into(),
            }),
        }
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
}
