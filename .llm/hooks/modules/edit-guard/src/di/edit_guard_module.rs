use crate::hook::BlockEditsHook;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct EditGuardModule {
    pub block_edits_hook: Arc<dyn Hook>,
}

impl EditGuardModule {
    pub fn new() -> Self {
        Self {
            block_edits_hook: Arc::new(BlockEditsHook),
        }
    }
}

impl Default for EditGuardModule {
    fn default() -> Self {
        Self::new()
    }
}
