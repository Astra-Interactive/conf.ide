use crate::file::{FileDirectoryProbe, FileNoteRepository, FileTranscriptRepository};
use crate::hook::AntigravityHook;
use crate::system::ProcessSiblingRunner;
use crate::usecase::{
    CheckStopUseCase, JudgeToolCallUseCase, ReadEventUseCase, RecordPromptUseCase,
    ReviewToolResultUseCase, StartSessionUseCase,
};
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct AntigravityModule {
    pub antigravity_hook: Arc<dyn Hook>,
}

impl AntigravityModule {
    pub fn new(core_module: &CoreModule) -> Self {
        let installation = Arc::clone(&core_module.installation);
        let sibling_runner = Arc::new(ProcessSiblingRunner::new(installation));
        let note_repository = Arc::new(FileNoteRepository);
        let transcript_repository = Arc::new(FileTranscriptRepository);
        let record_prompt_use_case = RecordPromptUseCase::new(
            sibling_runner.clone(),
            note_repository.clone(),
            Arc::clone(&core_module.scratch_directory),
        );
        let review_tool_result_use_case = ReviewToolResultUseCase::new(
            sibling_runner.clone(),
            note_repository,
            Arc::clone(&core_module.scratch_directory),
        );
        let antigravity_hook = AntigravityHook::new(
            Arc::clone(&core_module.payload_reader),
            ReadEventUseCase::new(Arc::new(FileDirectoryProbe), transcript_repository.clone()),
            StartSessionUseCase::new(sibling_runner.clone()),
            record_prompt_use_case,
            JudgeToolCallUseCase::new(sibling_runner.clone()),
            review_tool_result_use_case,
            CheckStopUseCase::new(sibling_runner, transcript_repository),
        );
        Self {
            antigravity_hook: Arc::new(antigravity_hook),
        }
    }
}
