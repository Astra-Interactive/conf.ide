use conf_hooks_antigravity::di::AntigravityModule;
use conf_hooks_core::di::CoreModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub antigravity_module: AntigravityModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let antigravity_module = AntigravityModule::new(&core_module);
        Self {
            core_module,
            antigravity_module,
        }
    }
}
