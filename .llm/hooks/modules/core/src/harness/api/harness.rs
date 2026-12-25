use crate::harness::model::{HookCall, HookOutcome, HookProfile};
use std::process::ExitCode;

pub trait Harness: Send + Sync {
    fn start(&self, profile: HookProfile) -> HookCall;
    fn report(&self, outcome: HookOutcome) -> ExitCode;
}
