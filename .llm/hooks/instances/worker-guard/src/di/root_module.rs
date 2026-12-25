use conf_hooks_core::di::CoreModule;
use conf_hooks_worker_policy::di::WorkerPolicyModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub worker_policy_module: WorkerPolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let worker_policy_module = WorkerPolicyModule::new();
        Self {
            core_module,
            worker_policy_module,
        }
    }
}
