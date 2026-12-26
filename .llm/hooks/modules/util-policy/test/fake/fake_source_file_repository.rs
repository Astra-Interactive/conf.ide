use crate::api::SourceFileRepository;
use crate::model::SourceFile;
use crate::util::find_source_language;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) struct FakeSourceFileRepository {
    files: BTreeMap<PathBuf, String>,
}

impl FakeSourceFileRepository {
    pub(crate) fn new(files: BTreeMap<PathBuf, String>) -> Self {
        Self { files }
    }
}

impl SourceFileRepository for FakeSourceFileRepository {
    fn read_text(&self, path: &Path) -> Option<String> {
        self.files.get(path).cloned()
    }

    fn load_directory_sources(&self, directory: &Path) -> Vec<SourceFile> {
        self.files
            .iter()
            .filter(|(path, _)| path.parent() == Some(directory))
            .filter_map(|(path, content)| {
                let path_str = path.to_str()?;
                let language = find_source_language(path_str)?;
                Some(SourceFile {
                    path: path.clone(),
                    language,
                    content: content.clone(),
                })
            })
            .collect()
    }
}
