use crate::model::{AgyReply, NoteError};
use crate::usecase::{
    CheckStopUseCase, JudgeToolCallUseCase, ReadEventUseCase, RecordPromptUseCase,
    ReviewToolResultUseCase, StartSessionUseCase,
};
use conf_hooks_core::harness::api::{Hook, PayloadReader};
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile, PayloadError,
};
use serde_json::Value;
use std::sync::Arc;

pub(crate) struct AntigravityHook {
    payload_reader: Arc<dyn PayloadReader>,
    read_event_use_case: ReadEventUseCase,
    start_session_use_case: StartSessionUseCase,
    record_prompt_use_case: RecordPromptUseCase,
    judge_tool_call_use_case: JudgeToolCallUseCase,
    review_tool_result_use_case: ReviewToolResultUseCase,
    check_stop_use_case: CheckStopUseCase,
}

impl AntigravityHook {
    pub(crate) fn new(
        payload_reader: Arc<dyn PayloadReader>,
        read_event_use_case: ReadEventUseCase,
        start_session_use_case: StartSessionUseCase,
        record_prompt_use_case: RecordPromptUseCase,
        judge_tool_call_use_case: JudgeToolCallUseCase,
        review_tool_result_use_case: ReviewToolResultUseCase,
        check_stop_use_case: CheckStopUseCase,
    ) -> Self {
        Self {
            payload_reader,
            read_event_use_case,
            start_session_use_case,
            record_prompt_use_case,
            judge_tool_call_use_case,
            review_tool_result_use_case,
            check_stop_use_case,
        }
    }

    fn dispatch_event(&self, mode: &str, payload: &Value) -> Result<AgyReply, NoteError> {
        let event = self.read_event_use_case.invoke(payload);
        match mode {
            "session-start" => {
                self.start_session_use_case.invoke(&event);
                Ok(AgyReply::Empty)
            }
            "pre-invocation" => self.record_prompt_use_case.invoke(&event),
            "pre-tool-use" => Ok(self.judge_tool_call_use_case.invoke(&event)),
            "post-tool-use" => self.review_tool_result_use_case.invoke(&event),
            "stop" => Ok(self.check_stop_use_case.invoke(&event)),
            _ => Ok(AgyReply::Empty),
        }
    }

    fn deny_unreadable(error: &PayloadError) -> AgyReply {
        let name = Self::NAME;
        AgyReply::Deny {
            reason: format!(
                "BLOCKED by {name}: the check failed ({error}); report it to your parent."
            ),
        }
    }

    fn answer(&self, mode: &str) -> Result<AgyReply, NoteError> {
        match self.payload_reader.read_payload() {
            Ok(payload) => self.dispatch_event(mode, &payload),
            Err(error) if mode == "pre-tool-use" => Ok(Self::deny_unreadable(&error)),
            Err(_) => self.dispatch_event(mode, &Value::Null),
        }
    }

    const NAME: &str = "antigravity-hook";
}

impl Hook for AntigravityHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: Self::NAME,
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Nothing,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let mode = call.arguments.first().and_then(|mode| mode.to_str());
        match self.answer(mode.unwrap_or_default()) {
            Ok(reply) => HookOutcome::Output {
                text: reply.to_protocol_text(),
            },
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
