pub(crate) mod api {
    pub(crate) use source_file_repository::SourceFileRepository;
    mod source_file_repository;
}

pub mod di {
    pub use util_policy_module::UtilPolicyModule;
    mod util_policy_module;
}

pub(crate) mod file {
    pub(crate) use file_source_file_repository::FileSourceFileRepository;
    mod file_source_file_repository;
}

pub(crate) mod hook {
    pub(crate) use util_guard_hook::UtilGuardHook;
    mod util_guard_hook;
}

pub(crate) mod model {
    pub(crate) use branch_tally::BranchTally;
    pub(crate) use function_metrics::FunctionMetrics;
    pub(crate) use function_signature::FunctionSignature;
    pub(crate) use function_span::FunctionSpan;
    pub(crate) use source_file::SourceFile;
    pub(crate) use source_language::SourceLanguage;
    pub(crate) use target_edit::TargetEdit;
    pub(crate) use token::Token;
    pub(crate) use token_kind::TokenKind;
    pub(crate) use util_finding::UtilFinding;
    mod branch_tally;
    mod function_metrics;
    mod function_signature;
    mod function_span;
    mod source_file;
    mod source_language;
    mod target_edit;
    mod token;
    mod token_kind;
    mod util_finding;
}

pub(crate) mod scanner {
    pub(crate) use complexity_scanner::ComplexityScanner;
    pub(crate) use token_scanner::TokenScanner;
    mod complexity_scanner;
    mod token_scanner;
}

pub(crate) mod usecase {
    pub(crate) use check_util_files_use_case::CheckUtilFilesUseCase;
    mod check_util_files_use_case;
}

pub(crate) mod util {
    pub(crate) use control_keyword::is_control_keyword;
    pub(crate) use edit_target::collect_edit_targets;
    pub(crate) use path_filter::{
        find_source_language, find_util_language, is_core_util_path, resolve_target_path,
    };
    pub(crate) use warning_format::format_util_warning;
    mod control_keyword;
    mod edit_target;
    mod path_filter;
    mod token_kind_ext;
    mod util_finding_ext;
    mod warning_format;
}

#[cfg(test)]
#[path = "../test"]
mod test {
    pub(crate) mod fake {
        pub(crate) use fake_source_file_repository::FakeSourceFileRepository;
        mod fake_source_file_repository;
    }

    mod hook {
        mod util_guard_hook_test;
    }

    mod scanner {
        mod complexity_scanner_test;
    }

    mod usecase {
        mod check_util_files_use_case_test;
    }

    mod util {
        mod edit_target_test;
        mod path_filter_test;
    }
}
