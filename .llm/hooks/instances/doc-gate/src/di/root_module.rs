use conf_hooks_core::di::CoreModule;
use conf_hooks_doc_policy::di::DocPolicyModule;
use std::io::{Stderr, Stdout};

pub struct RootModule {
    pub core_module: CoreModule,
    pub doc_policy_module: DocPolicyModule,
}

impl RootModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let core_module = CoreModule::new(output, errors);
        let doc_policy_module = DocPolicyModule::new(&core_module);
        Self {
            core_module,
            doc_policy_module,
        }
    }
}
