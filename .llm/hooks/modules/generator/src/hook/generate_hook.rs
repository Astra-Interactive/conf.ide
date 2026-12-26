use crate::api::Console;
use crate::model::{ConsoleError, GenerationReport, RootOrigin};
use crate::output::model::OutputChange;
use crate::usecase::{GenerateOutputsUseCase, InstallBinariesUseCase};
use crate::util::{format_error_chain, split_root_arguments};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::installation::api::Installation;
use std::path::{self, Path};
use std::sync::Arc;

pub(crate) struct GenerateHook {
    generate_outputs_use_case: GenerateOutputsUseCase,
    install_binaries_use_case: InstallBinariesUseCase,
    installation: Arc<dyn Installation>,
    console: Arc<dyn Console>,
}

impl GenerateHook {
    pub(crate) fn new(
        generate_outputs_use_case: GenerateOutputsUseCase,
        install_binaries_use_case: InstallBinariesUseCase,
        installation: Arc<dyn Installation>,
        console: Arc<dyn Console>,
    ) -> Self {
        Self {
            generate_outputs_use_case,
            install_binaries_use_case,
            installation,
            console,
        }
    }

    fn print_report(&self, report: &GenerationReport) -> Result<(), ConsoleError> {
        for change in &report.changes {
            match change {
                OutputChange::Wrote { path } => self.console.print(&format!("wrote {path}"))?,
                OutputChange::Removed { path } => self.console.print(&format!("removed {path}"))?,
                OutputChange::Unmarked { path } => self.console.warn(&format!(
                    "generate: {path} has no generation marker; left as it is"
                ))?,
            }
        }
        for name in &report.unwired_codex_hooks {
            self.console.warn(&format!(
                "generate: HOOK.yml of {name} declares codex, which generate does not wire yet"
            ))?;
        }
        if !report.missing_binaries.is_empty() {
            let names = report.missing_binaries.join(", ");
            self.console.print(&format!(
                "generate: .llm/bin lacks {names}, so settings.json, hooks.json and the agents are left as they are; run .llm/bin/generate install"
            ))?;
        } else if report.has_outdated_binaries {
            self.console.print(
                "generate: hook sources are newer than the installed binaries; run .llm/bin/generate install",
            )?;
        }
        Ok(())
    }

    fn generate_outputs(&self, root: &Path, origin: RootOrigin) -> HookOutcome {
        let printed = match self.generate_outputs_use_case.invoke(root, origin) {
            Ok(report) => self.print_report(&report),
            Err(error) => {
                return HookOutcome::Failure {
                    reason: Some(format_error_chain(&error)),
                };
            }
        };
        match printed {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(format_error_chain(&error)),
            },
        }
    }

    fn install_binaries(&self, root: &Path) -> HookOutcome {
        match self.install_binaries_use_case.invoke(root) {
            Ok(true) => HookOutcome::Pass,
            Ok(false) => HookOutcome::Failure { reason: None },
            Err(error) => HookOutcome::Failure {
                reason: Some(format_error_chain(&error)),
            },
        }
    }
}

impl Hook for GenerateHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "generate",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Nothing,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let arguments = split_root_arguments(&call.arguments);
        let origin = if arguments.root.is_some() {
            RootOrigin::Argument
        } else {
            RootOrigin::Installation
        };
        let Some(root) = arguments
            .root
            .map(|root| path::absolute(&root).unwrap_or(root))
            .or_else(|| self.installation.find_source_root())
        else {
            return HookOutcome::Failure {
                reason: Some(
                    "generate: the binary is not under .llm; pass --root <directory>".to_owned(),
                ),
            };
        };
        match arguments.rest.as_slice() {
            [] => self.generate_outputs(&root, origin),
            [command] if command == "install" => self.install_binaries(&root),
            _ => HookOutcome::Failure {
                reason: Some("usage: generate [--root <directory>] [install]".to_owned()),
            },
        }
    }
}
