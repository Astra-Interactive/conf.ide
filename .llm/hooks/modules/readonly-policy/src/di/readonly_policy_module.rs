use crate::hook::ReadonlyGuardHook;
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct ReadonlyPolicyModule {
    pub readonly_guard_hook: Arc<dyn Hook>,
}

impl ReadonlyPolicyModule {
    pub fn new(core_module: &CoreModule) -> Self {
        let git_client = Arc::clone(&core_module.git_client);
        Self {
            readonly_guard_hook: Arc::new(ReadonlyGuardHook::new(git_client)),
        }
    }
}
