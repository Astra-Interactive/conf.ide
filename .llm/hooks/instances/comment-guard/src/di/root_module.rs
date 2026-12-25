use conf_hooks_comment_policy::di::CommentPolicyModule;
use conf_hooks_core::di::CoreModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub comment_policy_module: CommentPolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let comment_policy_module = CommentPolicyModule::new();
        Self {
            core_module,
            comment_policy_module,
        }
    }
}
