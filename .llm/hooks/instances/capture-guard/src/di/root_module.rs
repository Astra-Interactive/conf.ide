use conf_hooks_capture_policy::di::CapturePolicyModule;
use conf_hooks_core::di::CoreModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub capture_policy_module: CapturePolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let capture_policy_module = CapturePolicyModule::new();
        Self {
            core_module,
            capture_policy_module,
        }
    }
}
