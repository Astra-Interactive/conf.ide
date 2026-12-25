use crate::agent::model::ShellAllowlists;
use crate::api::Console;
use crate::hook::GenerateHook;
use crate::install::api::BinaryInstaller;
use crate::install::system::CargoBinaryInstaller;
use crate::output::api::OutputRepository;
use crate::output::file::FileOutputRepository;
use crate::source::api::SourceRepository;
use crate::source::file::FileSourceRepository;
use crate::system::StreamConsole;
use crate::usecase::{GenerateOutputsUseCase, InstallBinariesUseCase};
use conf_hooks_core::di::CoreModule;
use conf_hooks_core::harness::api::Hook;
use std::io::{Stderr, Stdout};
use std::sync::Arc;

pub struct GeneratorModule {
    pub generate_hook: Arc<dyn Hook>,
}

impl GeneratorModule {
    pub fn new(
        core_module: &CoreModule,
        output: Stdout,
        errors: Stderr,
        shell_allowlists: ShellAllowlists,
    ) -> Self {
        let console: Arc<dyn Console> = Arc::new(StreamConsole::new(output, errors));
        let source_repository: Arc<dyn SourceRepository> = Arc::new(FileSourceRepository);
        let output_repository: Arc<dyn OutputRepository> = Arc::new(FileOutputRepository);
        let binary_installer: Arc<dyn BinaryInstaller> = Arc::new(CargoBinaryInstaller);
        let generate_outputs_use_case = GenerateOutputsUseCase::new(
            source_repository,
            output_repository,
            Arc::clone(&binary_installer),
            shell_allowlists,
        );
        let clock = Arc::clone(&core_module.clock);
        let install_binaries_use_case = InstallBinariesUseCase::new(binary_installer, clock);
        Self {
            generate_hook: Arc::new(GenerateHook::new(
                generate_outputs_use_case,
                install_binaries_use_case,
                Arc::clone(&core_module.installation),
                console,
            )),
        }
    }
}
