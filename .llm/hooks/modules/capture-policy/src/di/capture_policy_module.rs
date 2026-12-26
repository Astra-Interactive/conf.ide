use crate::hook::CaptureGuardHook;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct CapturePolicyModule {
    pub capture_guard_hook: Arc<dyn Hook>,
}

impl CapturePolicyModule {
    pub fn new() -> Self {
        Self {
            capture_guard_hook: Arc::new(CaptureGuardHook),
        }
    }
}

impl Default for CapturePolicyModule {
    fn default() -> Self {
        Self::new()
    }
}
