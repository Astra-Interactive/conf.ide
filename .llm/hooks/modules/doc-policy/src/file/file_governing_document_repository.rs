use crate::api::GoverningDocumentRepository;
use crate::file::DocumentConfig;
use crate::model::GoverningDocument;
use conf_hooks_core::installation::api::Installation;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) struct FileGoverningDocumentRepository {
    installation: Arc<dyn Installation>,
}

impl FileGoverningDocumentRepository {
    pub(crate) fn new(installation: Arc<dyn Installation>) -> Self {
        Self { installation }
    }

    fn find_document(path: PathBuf) -> Option<GoverningDocument> {
        let name = path.file_name()?.to_string_lossy().into_owned();
        if !name.ends_with(".md") {
            return None;
        }
        let text = fs::read_to_string(path.with_extension("yml")).ok()?;
        let config: DocumentConfig = serde_saphyr::from_str(&text).ok()?;
        if config.paths.is_empty() {
            return None;
        }
        Some(GoverningDocument {
            name,
            path,
            globs: config.paths,
        })
    }
}

impl GoverningDocumentRepository for FileGoverningDocumentRepository {
    fn find_documents(&self) -> Vec<GoverningDocument> {
        let Some(root) = self.installation.find_source_root() else {
            return Vec::new();
        };
        let Ok(entries) = fs::read_dir(root.join(".llm/docs/architecture")) else {
            return Vec::new();
        };
        let paths: BTreeSet<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        paths.into_iter().filter_map(Self::find_document).collect()
    }
}
