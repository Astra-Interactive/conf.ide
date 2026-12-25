use crate::api::DocumentMarkerRepository;
use crate::model::DocMarkerError;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::Path;

pub(crate) struct FileDocumentMarkerRepository;

impl DocumentMarkerRepository for FileDocumentMarkerRepository {
    fn add_marker(&self, state: &Path, name: &str) -> Result<bool, DocMarkerError> {
        let path = state.join(name);
        if path.exists() {
            return Ok(false);
        }
        let created = fs::create_dir_all(state).and_then(|()| File::create(&path));
        match created {
            Ok(_) => Ok(true),
            Err(error) => Err(DocMarkerError::Write {
                path,
                source: error.into(),
            }),
        }
    }

    fn delete_markers(&self, state: &Path) -> Result<(), DocMarkerError> {
        let deleted = fs::symlink_metadata(state).and_then(|metadata| {
            if metadata.is_dir() {
                return fs::remove_dir_all(state);
            }
            fs::remove_file(state)
        });
        match deleted {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(DocMarkerError::Delete {
                path: state.to_path_buf(),
                source: error.into(),
            }),
        }
    }
}
