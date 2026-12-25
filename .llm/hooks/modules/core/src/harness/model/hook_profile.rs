use crate::harness::model::{FailurePolicy, HookInput};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HookProfile {
    pub name: &'static str,
    pub failure_policy: FailurePolicy,
    pub input: HookInput,
}
