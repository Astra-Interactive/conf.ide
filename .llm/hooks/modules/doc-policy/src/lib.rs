pub(crate) mod api {
    pub(crate) use document_marker_repository::DocumentMarkerRepository;
    pub(crate) use governing_document_repository::GoverningDocumentRepository;
    pub(crate) use path_resolver::PathResolver;
    mod document_marker_repository;
    mod governing_document_repository;
    mod path_resolver;
}

pub mod di {
    pub use doc_policy_module::DocPolicyModule;
    mod doc_policy_module;
}

pub(crate) mod file {
    pub(crate) use document_config::DocumentConfig;
    pub(crate) use file_document_marker_repository::FileDocumentMarkerRepository;
    pub(crate) use file_governing_document_repository::FileGoverningDocumentRepository;
    pub(crate) use file_path_resolver::FilePathResolver;
    mod document_config;
    mod file_document_marker_repository;
    mod file_governing_document_repository;
    mod file_path_resolver;
}

pub(crate) mod hook {
    pub(crate) use doc_gate_hook::DocGateHook;
    mod doc_gate_hook;
}

pub(crate) mod model {
    pub(crate) use doc_marker_error::DocMarkerError;
    pub(crate) use glob_error::GlobError;
    pub(crate) use governed_file::GovernedFile;
    pub(crate) use governing_document::GoverningDocument;
    pub(crate) use match_mode::MatchMode;
    pub(crate) use target_file::TargetFile;
    mod doc_marker_error;
    mod glob_error;
    mod governed_file;
    mod governing_document;
    mod match_mode;
    mod target_file;
}

pub(crate) mod usecase {
    pub(crate) use find_governing_documents_use_case::FindGoverningDocumentsUseCase;
    pub(crate) use mark_documents_use_case::MarkDocumentsUseCase;
    mod find_governing_documents_use_case;
    mod mark_documents_use_case;
}

pub(crate) mod util {
    pub(crate) use glob_compile::compile_glob;
    pub(crate) use relative_path_search::find_relative_path;
    mod glob_compile;
    mod relative_path_search;
}
