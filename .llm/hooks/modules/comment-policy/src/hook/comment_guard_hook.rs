use crate::util::{count_patch_comments, find_edit_comments, format_reminder};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};

pub(crate) struct CommentGuardHook;

impl Hook for CommentGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "comment-guard",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let input = call.payload.get("tool_input");
        let is_patch = call.find_string("/tool_name") == Some("apply_patch");
        let files = if is_patch {
            count_patch_comments(input)
        } else {
            let path = call.find_text("/tool_input/file_path").unwrap_or_default();
            find_edit_comments(&path, input).into_iter().collect()
        };
        if files.is_empty() {
            return HookOutcome::Pass;
        }
        HookOutcome::Context {
            event_name: "PostToolUse".to_owned(),
            text: format_reminder(&files),
        }
    }
}
