use crate::file::{
    FileDocumentMarkerRepository, FileGoverningDocumentRepository, FilePathResolver,
};
use crate::hook::DocGateHook;
use crate::usecase::{FindGoverningDocumentsUseCase, MarkDocumentsUseCase};
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::env;
use std::path::PathBuf;
use std::sync::Arc;

pub struct DocPolicyModule {
    pub doc_gate_hook: Arc<dyn Hook>,
}

impl DocPolicyModule {
    pub fn new(core_module: &CoreModule) -> Self {
        let marker_repository = Arc::new(FileDocumentMarkerRepository);
        let path_resolver = Arc::new(FilePathResolver);
        let installation = Arc::clone(&core_module.installation);
        let document_repository = FileGoverningDocumentRepository::new(installation);
        let find_governing_documents_use_case = FindGoverningDocumentsUseCase::new(
            Arc::new(document_repository),
            path_resolver.clone(),
            env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from),
        );
        let doc_gate_hook = DocGateHook::new(
            find_governing_documents_use_case,
            MarkDocumentsUseCase::new(marker_repository.clone()),
            marker_repository,
            path_resolver,
            Arc::clone(&core_module.scratch_directory),
        );
        Self {
            doc_gate_hook: Arc::new(doc_gate_hook),
        }
    }
}
