use crate::harness::api::{Harness, PayloadReader};
use crate::harness::model::{FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile};
use serde_json::{Value, json};
use std::io::{Stderr, Stdout, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::{env, panic, process};

pub(crate) struct SystemHarness {
    output: Stdout,
    errors: Arc<Stderr>,
    payload_reader: Arc<dyn PayloadReader>,
}

impl SystemHarness {
    pub(crate) fn new(
        output: Stdout,
        errors: Stderr,
        payload_reader: Arc<dyn PayloadReader>,
    ) -> Self {
        Self {
            output,
            errors: Arc::new(errors),
            payload_reader,
        }
    }

    fn write_line(mut stream: impl Write, text: &str, exit_code: u8) -> u8 {
        match writeln!(stream, "{text}") {
            Err(_) if exit_code == Self::SUCCESS => Self::FAILURE,
            Ok(()) | Err(_) => exit_code,
        }
    }

    fn format_failed_check(hook_name: &str, cause: &str) -> String {
        format!("BLOCKED by {hook_name}: the check failed ({cause}); report it to your parent.")
    }

    fn block_on_panic(&self, hook_name: &'static str) {
        let errors = Arc::clone(&self.errors);
        panic::set_hook(Box::new(move |panic_info| {
            let cause = panic_info.payload_as_str().unwrap_or("unknown cause");
            let reason = Self::format_failed_check(hook_name, cause);
            let exit_code = Self::write_line(errors.as_ref(), &reason, Self::BLOCK);
            process::exit(i32::from(exit_code));
        }));
    }

    fn load_payload(&self, profile: HookProfile) -> Value {
        match self.payload_reader.read_payload() {
            Ok(payload) => payload,
            Err(error) if profile.failure_policy == FailurePolicy::Block => {
                let reason = Self::format_failed_check(profile.name, &error.to_string());
                let exit_code = Self::write_line(self.errors.as_ref(), &reason, Self::BLOCK);
                process::exit(i32::from(exit_code));
            }
            Err(_) => Value::Null,
        }
    }

    fn format_context(event_name: &str, text: &str) -> String {
        let context = json!({
            "hookSpecificOutput": {
                "hookEventName": event_name,
                "additionalContext": text,
            }
        });
        format!("{context:#}").replace('\u{7f}', "\\u007f")
    }

    const SUCCESS: u8 = 0;
    const FAILURE: u8 = 1;
    const BLOCK: u8 = 2;
}

impl Harness for SystemHarness {
    fn start(&self, profile: HookProfile) -> HookCall {
        if profile.failure_policy == FailurePolicy::Block {
            self.block_on_panic(profile.name);
        }
        let payload = match profile.input {
            HookInput::Payload => self.load_payload(profile),
            HookInput::Nothing => Value::Null,
        };
        let call = HookCall {
            arguments: env::args_os().skip(1).collect(),
            payload,
            working_directory: PathBuf::from("."),
        };
        let requested_directory = call.find_text("/cwd").map(PathBuf::from);
        match requested_directory.filter(|directory| directory.is_dir()) {
            Some(working_directory) => HookCall {
                working_directory,
                ..call
            },
            None => call,
        }
    }

    fn report(&self, outcome: HookOutcome) -> ExitCode {
        let exit_code = match outcome {
            HookOutcome::Pass => Self::SUCCESS,
            HookOutcome::Failure { reason: None } => Self::FAILURE,
            HookOutcome::Failure {
                reason: Some(reason),
            } => Self::write_line(self.errors.as_ref(), &reason, Self::FAILURE),
            HookOutcome::Block { reason } => {
                Self::write_line(self.errors.as_ref(), &reason, Self::BLOCK)
            }
            HookOutcome::Context { event_name, text } => {
                let context = Self::format_context(&event_name, &text);
                Self::write_line(&self.output, &context, Self::SUCCESS)
            }
            HookOutcome::Output { text } => Self::write_line(&self.output, &text, Self::SUCCESS),
        };
        ExitCode::from(exit_code)
    }
}
