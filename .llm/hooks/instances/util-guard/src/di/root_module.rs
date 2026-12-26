use conf_hooks_core::di::CoreModule;
use conf_hooks_util_policy::di::UtilPolicyModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub util_policy_module: UtilPolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let util_policy_module = UtilPolicyModule::new();
        Self {
            core_module,
            util_policy_module,
        }
    }
}
