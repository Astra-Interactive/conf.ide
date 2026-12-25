use crate::hook::WorkerGuardHook;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct WorkerPolicyModule {
    pub worker_guard_hook: Arc<dyn Hook>,
}

impl WorkerPolicyModule {
    pub fn new() -> Self {
        Self {
            worker_guard_hook: Arc::new(WorkerGuardHook),
        }
    }
}

impl Default for WorkerPolicyModule {
    fn default() -> Self {
        Self::new()
    }
}
