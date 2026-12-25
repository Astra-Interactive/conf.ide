use conf_hooks_capture_guard::di::RootModule;
use std::io;
use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "the harness reads the outcome of a hook from stdout and stderr"
)]
fn main() -> ExitCode {
    let root_module = RootModule::new(io::stdout(), io::stderr());
    let hook = &root_module.capture_policy_module.capture_guard_hook;
    let harness = &root_module.core_module.harness;
    let call = harness.start(hook.build_profile());
    harness.report(hook.decide(&call))
}
