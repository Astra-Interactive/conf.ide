use crate::reference::api::ReferenceRepository;
use crate::reference::model::{ReferenceCorpus, ReferenceError, TextFile};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) struct FileReferenceRepository;

impl FileReferenceRepository {
    fn load_text(path: PathBuf) -> Result<TextFile, ReferenceError> {
        let text = fs::read_to_string(&path).map_err(|error| ReferenceError::Read {
            path: path.clone(),
            source: Box::new(error),
        })?;
        Ok(TextFile { path, text })
    }

    fn list_children(directory: &Path) -> Result<Vec<PathBuf>, ReferenceError> {
        let to_error = |error: std::io::Error| ReferenceError::Read {
            path: directory.to_path_buf(),
            source: Box::new(error),
        };
        let mut children = Vec::new();
        for entry in fs::read_dir(directory).map_err(to_error)? {
            let child = entry.map_err(to_error)?.path();
            let is_markdown = child.extension().is_some_and(|extension| extension == "md");
            if child.is_dir() || is_markdown {
                children.push(child);
            }
        }
        Ok(children)
    }

    fn load_markdown(path: &Path) -> Result<Vec<TextFile>, ReferenceError> {
        let mut pending = vec![path.to_path_buf()];
        let mut found = Vec::new();
        while let Some(current) = pending.pop() {
            if current.is_dir() {
                pending.extend(Self::list_children(&current)?);
                continue;
            }
            found.push(current);
        }
        found.sort();
        found.into_iter().map(Self::load_text).collect()
    }
}

impl ReferenceRepository for FileReferenceRepository {
    fn load_corpus(
        &self,
        root: &Path,
        extra_paths: &[PathBuf],
    ) -> Result<ReferenceCorpus, ReferenceError> {
        let documents_directory = root.join(".llm/docs");
        let documents = if documents_directory.is_dir() {
            Self::load_markdown(&documents_directory)?
        } else {
            Vec::new()
        };
        let mut scanned_files = Vec::new();
        let default_paths = [
            ".llm/docs",
            ".llm/skills",
            ".llm/agents",
            "CLAUDE.md",
            "AGENTS.md",
        ];
        for path in default_paths.map(|path| root.join(path)) {
            if path.exists() {
                scanned_files.extend(Self::load_markdown(&path)?);
            }
        }
        for path in extra_paths {
            scanned_files.extend(Self::load_markdown(path)?);
        }
        Ok(ReferenceCorpus {
            documents_directory,
            documents,
            scanned_files,
        })
    }
}
