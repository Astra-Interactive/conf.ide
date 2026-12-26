use crate::api::Console;
use crate::command::CheckReferencesCommand;
use crate::reference::file::FileReferenceRepository;
use crate::reference::usecase::CheckReferencesUseCase;
use crate::system::StreamConsole;
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::io::{Stderr, Stdout};
use std::sync::Arc;

pub struct ReferenceModule {
    pub check_references_command: Arc<dyn Hook>,
}

impl ReferenceModule {
    pub fn new(core_module: &CoreModule, output: Stdout, errors: Stderr) -> Self {
        let console: Arc<dyn Console> = Arc::new(StreamConsole::new(output, errors));
        let reference_repository = Arc::new(FileReferenceRepository);
        let check_references_use_case = CheckReferencesUseCase::new(reference_repository);
        Self {
            check_references_command: Arc::new(CheckReferencesCommand::new(
                check_references_use_case,
                Arc::clone(&core_module.installation),
                console,
            )),
        }
    }
}
