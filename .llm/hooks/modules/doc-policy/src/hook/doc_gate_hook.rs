use crate::api::{DocumentMarkerRepository, PathResolver};
use crate::model::{MatchMode, TargetFile};
use crate::usecase::{FindGoverningDocumentsUseCase, MarkDocumentsUseCase};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::model::SafeId;
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) struct DocGateHook {
    find_governing_documents_use_case: FindGoverningDocumentsUseCase,
    mark_documents_use_case: MarkDocumentsUseCase,
    marker_repository: Arc<dyn DocumentMarkerRepository>,
    path_resolver: Arc<dyn PathResolver>,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl DocGateHook {
    pub(crate) fn new(
        find_governing_documents_use_case: FindGoverningDocumentsUseCase,
        mark_documents_use_case: MarkDocumentsUseCase,
        marker_repository: Arc<dyn DocumentMarkerRepository>,
        path_resolver: Arc<dyn PathResolver>,
        scratch_directory: Arc<dyn ScratchDirectory>,
    ) -> Self {
        Self {
            find_governing_documents_use_case,
            mark_documents_use_case,
            marker_repository,
            path_resolver,
            scratch_directory,
        }
    }

    fn forget_documents(&self, call: &HookCall, state: &Path) -> HookOutcome {
        let source = call.find_text("/source");
        if !matches!(source.as_deref(), Some("compact" | "clear")) {
            return HookOutcome::Pass;
        }
        match self.marker_repository.delete_markers(state) {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }

    fn find_tool_file(call: &HookCall, tool_name: &str) -> Option<PathBuf> {
        if call.find_text("/tool_name")? != tool_name {
            return None;
        }
        let file = call.find_text("/tool_input/file_path")?;
        if file.starts_with('/') {
            return Some(PathBuf::from(file));
        }
        let directory = call.working_directory.display();
        Some(PathBuf::from(format!("{directory}/{file}")))
    }

    fn deny_unread(display_path: &str, unread: &[String]) -> HookOutcome {
        if unread.is_empty() {
            return HookOutcome::Pass;
        }
        let list = unread
            .iter()
            .map(|name| format!(".llm/docs/architecture/{name}"))
            .collect::<Vec<_>>()
            .join(", ");
        HookOutcome::Block {
            reason: format!(
                "Before creating {display_path}, read {list} (decisions for this kind of file), then repeat the Write."
            ),
        }
    }

    fn gate_write(&self, call: &HookCall, state: &Path, agent: &SafeId) -> HookOutcome {
        let Some(path) = Self::find_tool_file(call, "Write") else {
            return HookOutcome::Pass;
        };
        if self.path_resolver.has_entry(&path) {
            return HookOutcome::Pass;
        }
        let target = TargetFile {
            path,
            working_directory: call.working_directory.clone(),
            mode: MatchMode::Write,
        };
        let Some(governed) = self.find_governing_documents_use_case.invoke(&target) else {
            return HookOutcome::Pass;
        };
        let marked = self
            .mark_documents_use_case
            .invoke(state, agent, &governed.documents);
        match marked {
            Ok(unread) => Self::deny_unread(&governed.display_path, &unread),
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }

    fn record_read(&self, call: &HookCall, state: &Path, agent: &SafeId) -> HookOutcome {
        let Some(path) = Self::find_tool_file(call, "Read") else {
            return HookOutcome::Pass;
        };
        if !self.path_resolver.is_regular_file(&path) {
            return HookOutcome::Pass;
        }
        let target = TargetFile {
            path,
            working_directory: call.working_directory.clone(),
            mode: MatchMode::Read,
        };
        let Some(governed) = self.find_governing_documents_use_case.invoke(&target) else {
            return HookOutcome::Pass;
        };
        let marked = self
            .mark_documents_use_case
            .invoke(state, agent, &governed.documents);
        match marked {
            Ok(_) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}

impl Hook for DocGateHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "doc-gate",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let Some(event) = call.find_text("/hook_event_name") else {
            return HookOutcome::Pass;
        };
        let Some(session) = call.find_session() else {
            return HookOutcome::Pass;
        };
        let agent_id = call.find_text("/agent_id");
        let agent = SafeId::from(agent_id.as_deref().unwrap_or("main"));
        let Ok(scratch) = self.scratch_directory.open(&call.working_directory) else {
            return HookOutcome::Pass;
        };
        let state = scratch.join(format!("docgate-{session}"));
        match event.as_str() {
            "SessionStart" => self.forget_documents(call, &state),
            "PreToolUse" => self.gate_write(call, &state, &agent),
            "PostToolUse" => self.record_read(call, &state, &agent),
            _ => HookOutcome::Pass,
        }
    }
}
