use conf_hooks_core::di::CoreModule;
use conf_hooks_edit_guard::di::EditGuardModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub edit_guard_module: EditGuardModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let edit_guard_module = EditGuardModule::new();
        Self {
            core_module,
            edit_guard_module,
        }
    }
}
