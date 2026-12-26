use conf_hooks_check_refs::di::RootModule;
use std::io;
use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "the harness reads the outcome of a hook from stdout and stderr"
)]
fn main() -> ExitCode {
    let root_module = RootModule::new(io::stdout(), io::stderr(), io::stdout(), io::stderr());
    let command = &root_module.reference_module.check_references_command;
    let harness = &root_module.core_module.harness;
    let call = harness.start(command.build_profile());
    harness.report(command.decide(&call))
}
