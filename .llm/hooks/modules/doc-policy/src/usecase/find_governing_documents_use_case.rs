use crate::api::{GoverningDocumentRepository, PathResolver};
use crate::model::{GlobError, GovernedFile, GoverningDocument, MatchMode, TargetFile};
use crate::util::{compile_glob, find_relative_path};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) struct FindGoverningDocumentsUseCase {
    document_repository: Arc<dyn GoverningDocumentRepository>,
    path_resolver: Arc<dyn PathResolver>,
    project_directory: Option<PathBuf>,
}

impl FindGoverningDocumentsUseCase {
    pub(crate) fn new(
        document_repository: Arc<dyn GoverningDocumentRepository>,
        path_resolver: Arc<dyn PathResolver>,
        project_directory: Option<PathBuf>,
    ) -> Self {
        Self {
            document_repository,
            path_resolver,
            project_directory,
        }
    }

    fn find_project_path(&self, real: &Path, working_directory: &Path) -> Option<String> {
        let roots = [self.project_directory.as_deref(), Some(working_directory)];
        roots
            .into_iter()
            .flatten()
            .filter(|root| !root.as_os_str().is_empty())
            .find_map(|root| {
                let base = self.path_resolver.resolve_real_path(root);
                find_relative_path(real, &base)
            })
    }

    fn match_globs(document: &GoverningDocument, relative: &str) -> Result<bool, GlobError> {
        let mut matches = document
            .globs
            .iter()
            .map(|glob| compile_glob(glob).map(|pattern| pattern.is_match(relative)));
        let decisive = matches.find(|matched| !matches!(matched, Ok(false)));
        decisive.unwrap_or(Ok(false))
    }

    fn is_governing(
        &self,
        document: &GoverningDocument,
        real: &Path,
        relative: Option<&str>,
        mode: MatchMode,
    ) -> bool {
        let matched = relative.map_or(Ok(false), |relative| Self::match_globs(document, relative));
        let Ok(is_matched) = matched else {
            return false;
        };
        if is_matched {
            return true;
        }
        mode == MatchMode::Read && self.path_resolver.resolve_real_path(&document.path) == real
    }

    pub(crate) fn invoke(&self, target: &TargetFile) -> Option<GovernedFile> {
        let joined = target.working_directory.join(&target.path);
        let real = self.path_resolver.resolve_real_path(&joined);
        let relative = self.find_project_path(&real, &target.working_directory);
        let documents: Vec<String> = self
            .document_repository
            .load_documents()
            .into_iter()
            .filter(|document| self.is_governing(document, &real, relative.as_deref(), target.mode))
            .map(|document| document.name)
            .collect();
        if documents.is_empty() {
            return None;
        }
        let display_path = relative.or_else(|| {
            let name = real.file_name()?;
            Some(name.to_string_lossy().into_owned())
        });
        Some(GovernedFile {
            display_path: display_path.unwrap_or_default(),
            documents,
        })
    }
}
