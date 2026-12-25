use crate::api::SessionMarkerRepository;
use crate::model::SessionMarkerError;
use chrono::{DateTime, Local};
use conf_hooks_core::model::SafeId;
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::SystemTime;

pub(crate) struct FileSessionMarkerRepository;

impl FileSessionMarkerRepository {
    fn resolve_session_path(scratch: &Path, kind: &str, session: &SafeId) -> PathBuf {
        scratch.join(format!("{kind}-{session}"))
    }

    fn resolve_window_path(scratch: &Path, agent: &SafeId, session: &SafeId) -> PathBuf {
        scratch.join(format!("window-{agent}-{session}"))
    }

    fn delete_file(path: PathBuf) -> Result<(), SessionMarkerError> {
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(SessionMarkerError::Delete {
                path,
                source: error.into(),
            }),
        }
    }

    fn write_file(path: PathBuf, content: &[u8]) -> Result<(), SessionMarkerError> {
        match fs::write(&path, content) {
            Ok(()) => Ok(()),
            Err(error) => Err(SessionMarkerError::Write {
                path,
                source: error.into(),
            }),
        }
    }

    const NO_COMMIT: &str = "no-commit";
}

impl SessionMarkerRepository for FileSessionMarkerRepository {
    fn save_asked(&self, scratch: &Path, session: &SafeId) -> Result<(), SessionMarkerError> {
        let path = Self::resolve_session_path(scratch, "asked", session);
        match File::create(&path) {
            Ok(_) => Ok(()),
            Err(error) => Err(SessionMarkerError::Write {
                path,
                source: error.into(),
            }),
        }
    }

    fn has_asked(&self, scratch: &Path, session: &SafeId) -> bool {
        Self::resolve_session_path(scratch, "asked", session).exists()
    }

    fn delete_turn_markers(
        &self,
        scratch: &Path,
        session: &SafeId,
    ) -> Result<(), SessionMarkerError> {
        let asked = Self::delete_file(Self::resolve_session_path(scratch, "asked", session));
        let blocks = Self::delete_file(Self::resolve_session_path(scratch, "stop-blocks", session));
        asked.and(blocks)
    }

    fn has_dirty_baseline(&self, scratch: &Path, session: &SafeId) -> bool {
        Self::resolve_session_path(scratch, "dirty", session).exists()
    }

    fn save_dirty_baseline(
        &self,
        scratch: &Path,
        session: &SafeId,
        status: &[u8],
    ) -> Result<(), SessionMarkerError> {
        let baseline = Self::resolve_session_path(scratch, "dirty", session);
        let draft = scratch.join(format!("dirty-{session}.{}", process::id()));
        Self::write_file(draft.clone(), status)?;
        if baseline.exists() {
            return Self::delete_file(draft);
        }
        match fs::rename(&draft, &baseline) {
            Ok(()) => Ok(()),
            Err(error) => {
                Self::delete_file(draft)?;
                Err(SessionMarkerError::Write {
                    path: baseline,
                    source: error.into(),
                })
            }
        }
    }

    fn load_dirty_baseline(
        &self,
        scratch: &Path,
        session: &SafeId,
    ) -> Result<Vec<u8>, SessionMarkerError> {
        let path = Self::resolve_session_path(scratch, "dirty", session);
        fs::read(&path).map_err(|error| SessionMarkerError::Read {
            path,
            source: error.into(),
        })
    }

    fn find_no_commit_time(&self, scratch: &Path) -> Option<SystemTime> {
        let path = scratch.join(Self::NO_COMMIT);
        if !path.exists() {
            return None;
        }
        let metadata = fs::symlink_metadata(&path).ok()?;
        metadata.modified().ok()
    }

    fn save_no_commit(&self, scratch: &Path, reason: &str) -> Result<(), SessionMarkerError> {
        Self::write_file(scratch.join(Self::NO_COMMIT), reason.as_bytes())
    }

    fn delete_no_commit(&self, scratch: &Path) -> Result<(), SessionMarkerError> {
        Self::delete_file(scratch.join(Self::NO_COMMIT))
    }

    fn count_stop_blocks(&self, scratch: &Path, session: &SafeId) -> usize {
        let path = Self::resolve_session_path(scratch, "stop-blocks", session);
        fs::read(path).map_or(0, |content| {
            content.iter().filter(|byte| **byte == b'\n').count()
        })
    }

    fn add_stop_block(
        &self,
        scratch: &Path,
        session: &SafeId,
        moment: SystemTime,
        file_count: usize,
    ) -> Result<(), SessionMarkerError> {
        let path = Self::resolve_session_path(scratch, "stop-blocks", session);
        let local_moment = DateTime::<Local>::from(moment);
        let stamp = local_moment.format("%Y-%m-%dT%H:%M:%S");
        let line = format!("{stamp} {file_count} file(s)\n");
        let opened = OpenOptions::new().append(true).create(true).open(&path);
        opened
            .and_then(|mut blocks| blocks.write_all(line.as_bytes()))
            .map_err(|error| SessionMarkerError::Write {
                path,
                source: error.into(),
            })
    }

    fn open_window(
        &self,
        scratch: &Path,
        agent: &SafeId,
        session: &SafeId,
        moment: SystemTime,
    ) -> Result<(), SessionMarkerError> {
        let path = Self::resolve_window_path(scratch, agent, session);
        let times = FileTimes::new().set_accessed(moment).set_modified(moment);
        let opened = OpenOptions::new().append(true).create(true).open(&path);
        opened
            .and_then(|window| window.set_times(times))
            .map_err(|error| SessionMarkerError::Write {
                path,
                source: error.into(),
            })
    }

    fn close_window(
        &self,
        scratch: &Path,
        agent: &SafeId,
        session: &SafeId,
    ) -> Result<(), SessionMarkerError> {
        Self::delete_file(Self::resolve_window_path(scratch, agent, session))
    }
}
