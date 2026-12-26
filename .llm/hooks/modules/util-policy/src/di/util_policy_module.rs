use crate::file::FileSourceFileRepository;
use crate::hook::UtilGuardHook;
use crate::usecase::CheckUtilFilesUseCase;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct UtilPolicyModule {
    pub util_guard_hook: Arc<dyn Hook>,
}

impl UtilPolicyModule {
    pub fn new() -> Self {
        let source_file_repository = Arc::new(FileSourceFileRepository);
        let check_util_files_use_case = CheckUtilFilesUseCase::new(source_file_repository);
        let util_guard_hook = UtilGuardHook::new(check_util_files_use_case);
        Self {
            util_guard_hook: Arc::new(util_guard_hook),
        }
    }
}

impl Default for UtilPolicyModule {
    fn default() -> Self {
        Self::new()
    }
}
