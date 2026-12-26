use conf_hooks_core::di::CoreModule;
use conf_hooks_session::di::SessionModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub session_module: SessionModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let session_module = SessionModule::new(&core_module);
        Self {
            core_module,
            session_module,
        }
    }
}
