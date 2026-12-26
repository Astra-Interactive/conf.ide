pub(crate) mod api {
    pub(crate) use directory_probe::DirectoryProbe;
    pub(crate) use note_repository::NoteRepository;
    pub(crate) use sibling_runner::SiblingRunner;
    pub(crate) use transcript_repository::TranscriptRepository;
    mod directory_probe;
    mod note_repository;
    mod sibling_runner;
    mod transcript_repository;
}

pub mod di {
    pub use antigravity_module::AntigravityModule;
    mod antigravity_module;
}

pub(crate) mod file {
    pub(crate) use file_directory_probe::FileDirectoryProbe;
    pub(crate) use file_note_repository::FileNoteRepository;
    pub(crate) use file_transcript_repository::FileTranscriptRepository;
    mod file_directory_probe;
    mod file_note_repository;
    mod file_transcript_repository;
}

pub(crate) mod hook {
    pub(crate) use antigravity_hook::AntigravityHook;
    mod antigravity_hook;
}

pub(crate) mod model {
    pub(crate) use agy_event::AgyEvent;
    pub(crate) use agy_reply::AgyReply;
    pub(crate) use note_error::NoteError;
    pub(crate) use session_id::SessionId;
    pub(crate) use sibling_error::SiblingError;
    pub(crate) use sibling_output::SiblingOutput;
    pub(crate) use sibling_run::SiblingRun;
    pub(crate) use thread_kind::ThreadKind;
    pub(crate) use tool_call::ToolCall;
    mod agy_event;
    mod agy_reply;
    mod note_error;
    mod session_id;
    mod sibling_error;
    mod sibling_output;
    mod sibling_run;
    mod thread_kind;
    mod tool_call;
}

pub(crate) mod system {
    pub(crate) use process_sibling_runner::ProcessSiblingRunner;
    mod process_sibling_runner;
}

pub(crate) mod usecase {
    pub(crate) use check_stop_use_case::CheckStopUseCase;
    pub(crate) use judge_tool_call_use_case::JudgeToolCallUseCase;
    pub(crate) use read_event_use_case::ReadEventUseCase;
    pub(crate) use record_prompt_use_case::RecordPromptUseCase;
    pub(crate) use review_tool_result_use_case::ReviewToolResultUseCase;
    pub(crate) use start_session_use_case::StartSessionUseCase;
    mod check_stop_use_case;
    mod judge_tool_call_use_case;
    mod read_event_use_case;
    mod record_prompt_use_case;
    mod review_tool_result_use_case;
    mod start_session_use_case;
}

pub(crate) mod util {
    pub(crate) use comment_payload_build::build_comment_payload;
    pub(crate) use str_ext::StrExt;
    pub(crate) use tool_call_search::find_tool_call;
    mod agy_reply_ext;
    mod comment_payload_build;
    mod str_ext;
    mod tool_call_search;
}

#[cfg(test)]
#[path = "../test"]
mod test {
    pub(crate) mod fake {
        pub(crate) use fake_sibling_runner::FakeSiblingRunner;
        mod fake_sibling_runner;
    }

    mod file {
        mod file_note_repository_test;
    }

    mod usecase {
        mod review_tool_result_use_case_test;
    }
}
