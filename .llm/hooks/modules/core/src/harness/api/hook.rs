use crate::harness::model::{HookCall, HookOutcome, HookProfile};

pub trait Hook: Send + Sync {
    fn build_profile(&self) -> HookProfile;
    fn decide(&self, call: &HookCall) -> HookOutcome;
}
