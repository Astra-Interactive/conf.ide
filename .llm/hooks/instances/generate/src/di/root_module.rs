use crate::di::ShellAllowlistModule;
use conf_hooks_core::di::CoreModule;
use conf_hooks_generator::di::GeneratorModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub generator_module: GeneratorModule,
}

impl RootModule {
    pub fn new(
        output: Stdout,
        errors: Stderr,
        console_output: Stdout,
        console_errors: Stderr,
    ) -> Self {
        let core_module = CoreModule::new(output, errors);
        let shell_allowlist_module = ShellAllowlistModule::new();
        let generator_module = GeneratorModule::new(
            &core_module,
            console_output,
            console_errors,
            shell_allowlist_module.shell_allowlists,
        );
        Self {
            core_module,
            generator_module,
        }
    }
}
