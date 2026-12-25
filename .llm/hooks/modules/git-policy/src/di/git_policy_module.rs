use crate::caller::api::CallerRepository;
use crate::caller::file::FileCallerRepository;
use crate::gh::system::SystemGhAliasRepository;
use crate::gh::usecase::InspectGhUseCase;
use crate::git::api::GitRepository;
use crate::git::system::SystemGitRepository;
use crate::git::usecase::{
    InspectCommitUseCase, InspectGitUseCase, InspectOwnershipUseCase, InspectPushUseCase,
};
use crate::hook::GitGuardHook;
use crate::model::HomeDirectory;
use crate::shell::expander::ScriptExpander;
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::env;
use std::sync::Arc;

pub struct GitPolicyModule {
    pub git_guard_hook: Arc<dyn Hook>,
}

impl GitPolicyModule {
    pub fn new(core_module: &CoreModule) -> Self {
        let home = HomeDirectory {
            path: env::var("HOME").ok(),
            user: env::var("USER").ok(),
        };
        let process_directory = match env::current_dir() {
            Ok(directory) => directory.to_string_lossy().into_owned(),
            Err(_) => ".".to_owned(),
        };
        let system_repository = SystemGitRepository::new(Arc::clone(&core_module.git_client));
        let git_repository: Arc<dyn GitRepository> = Arc::new(system_repository);
        let caller_repository: Arc<dyn CallerRepository> = Arc::new(FileCallerRepository::new(
            Arc::clone(&core_module.scratch_directory),
            Arc::clone(&core_module.clock),
        ));
        let git_guard_hook = GitGuardHook::new(
            process_directory,
            ScriptExpander::new(home.clone()),
            InspectGitUseCase::new(Arc::clone(&git_repository), home),
            InspectGhUseCase::new(Arc::new(SystemGhAliasRepository::new())),
            InspectCommitUseCase::new(Arc::clone(&git_repository), Arc::clone(&caller_repository)),
            InspectPushUseCase::new(Arc::clone(&git_repository), caller_repository),
            InspectOwnershipUseCase::new(git_repository),
        );
        Self {
            git_guard_hook: Arc::new(git_guard_hook),
        }
    }
}
