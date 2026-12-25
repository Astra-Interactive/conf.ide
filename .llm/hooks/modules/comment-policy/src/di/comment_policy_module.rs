use crate::hook::CommentGuardHook;
use conf_hooks_core::harness::api::Hook;
use std::sync::Arc;

pub struct CommentPolicyModule {
    pub comment_guard_hook: Arc<dyn Hook>,
}

impl CommentPolicyModule {
    pub fn new() -> Self {
        Self {
            comment_guard_hook: Arc::new(CommentGuardHook),
        }
    }
}

impl Default for CommentPolicyModule {
    fn default() -> Self {
        Self::new()
    }
}
