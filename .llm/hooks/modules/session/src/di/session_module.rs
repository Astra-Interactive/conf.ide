use crate::file::{FileSessionMarkerRepository, FileTranscriptRepository};
use crate::hook::{
    AskedMarkerHook, DirtyBaselineHook, NoCommitMarkerHook, PrCreatorWindowHook, ScratchHook,
    StopGuardHook, TurnResetHook,
};
use crate::usecase::{CheckTurnEndUseCase, RecordCommitVerdictUseCase, RecordDirtyBaselineUseCase};
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct SessionModule {
    pub asked_marker_hook: Arc<dyn Hook>,
    pub dirty_baseline_hook: Arc<dyn Hook>,
    pub no_commit_marker_hook: Arc<dyn Hook>,
    pub pr_creator_window_hook: Arc<dyn Hook>,
    pub scratch_hook: Arc<dyn Hook>,
    pub stop_guard_hook: Arc<dyn Hook>,
    pub turn_reset_hook: Arc<dyn Hook>,
}

impl SessionModule {
    pub fn new(core_module: &CoreModule) -> Self {
        let marker_repository = Arc::new(FileSessionMarkerRepository);
        let record_dirty_baseline_use_case = RecordDirtyBaselineUseCase::new(
            marker_repository.clone(),
            Arc::clone(&core_module.git_client),
        );
        let check_turn_end_use_case = CheckTurnEndUseCase::new(
            marker_repository.clone(),
            Arc::new(FileTranscriptRepository),
            Arc::clone(&core_module.git_client),
            Arc::clone(&core_module.clock),
        );
        let asked_marker_hook = AskedMarkerHook::new(
            marker_repository.clone(),
            Arc::clone(&core_module.scratch_directory),
        );
        let dirty_baseline_hook = DirtyBaselineHook::new(
            record_dirty_baseline_use_case,
            Arc::clone(&core_module.scratch_directory),
        );
        let no_commit_marker_hook = NoCommitMarkerHook::new(
            RecordCommitVerdictUseCase::new(marker_repository.clone()),
            Arc::clone(&core_module.scratch_directory),
        );
        let pr_creator_window_hook = PrCreatorWindowHook::new(
            marker_repository.clone(),
            Arc::clone(&core_module.scratch_directory),
            Arc::clone(&core_module.clock),
        );
        let stop_guard_hook = StopGuardHook::new(
            check_turn_end_use_case,
            Arc::clone(&core_module.scratch_directory),
        );
        let turn_reset_hook = TurnResetHook::new(
            marker_repository,
            Arc::clone(&core_module.scratch_directory),
        );
        let scratch_hook = ScratchHook::new(Arc::clone(&core_module.scratch_directory));
        Self {
            asked_marker_hook: Arc::new(asked_marker_hook),
            dirty_baseline_hook: Arc::new(dirty_baseline_hook),
            no_commit_marker_hook: Arc::new(no_commit_marker_hook),
            pr_creator_window_hook: Arc::new(pr_creator_window_hook),
            scratch_hook: Arc::new(scratch_hook),
            stop_guard_hook: Arc::new(stop_guard_hook),
            turn_reset_hook: Arc::new(turn_reset_hook),
        }
    }
}
