use conf_hooks_core::di::CoreModule;
use conf_hooks_git_policy::di::GitPolicyModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub git_policy_module: GitPolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let git_policy_module = GitPolicyModule::new(&core_module);
        Self {
            core_module,
            git_policy_module,
        }
    }
}
