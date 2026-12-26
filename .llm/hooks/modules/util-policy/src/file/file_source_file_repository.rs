use crate::api::SourceFileRepository;
use crate::model::SourceFile;
use crate::util::find_source_language;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) struct FileSourceFileRepository;

impl FileSourceFileRepository {
    fn load_source_file(path: PathBuf) -> Option<SourceFile> {
        if !path.is_file() {
            return None;
        }
        let path_text = path.to_string_lossy();
        let language = find_source_language(&path_text)?;
        let content = fs::read_to_string(&path).ok()?;
        Some(SourceFile {
            path,
            language,
            content,
        })
    }
}

impl SourceFileRepository for FileSourceFileRepository {
    fn read_text(&self, path: &Path) -> Option<String> {
        fs::read_to_string(path).ok()
    }

    fn load_directory_sources(&self, directory: &Path) -> Vec<SourceFile> {
        let Ok(entries) = fs::read_dir(directory) else {
            return Vec::new();
        };
        let paths: BTreeSet<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        paths
            .into_iter()
            .filter_map(Self::load_source_file)
            .collect()
    }
}
