use conf_hooks_core::di::CoreModule;
use conf_hooks_generator::di::ReferenceModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub reference_module: ReferenceModule,
}

impl RootModule {
    pub fn new(
        output: Stdout,
        errors: Stderr,
        console_output: Stdout,
        console_errors: Stderr,
    ) -> Self {
        let core_module = CoreModule::new(output, errors);
        let reference_module = ReferenceModule::new(&core_module, console_output, console_errors);
        Self {
            core_module,
            reference_module,
        }
    }
}
