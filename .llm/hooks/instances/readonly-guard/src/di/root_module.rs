use conf_hooks_core::di::CoreModule;
use conf_hooks_readonly_policy::di::ReadonlyPolicyModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub readonly_policy_module: ReadonlyPolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let readonly_policy_module = ReadonlyPolicyModule::new(&core_module);
        Self {
            core_module,
            readonly_policy_module,
        }
    }
}
