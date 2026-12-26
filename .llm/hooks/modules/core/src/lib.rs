pub mod clock {
    pub mod api {
        pub use clock::Clock;
        mod clock;
    }

    pub(crate) mod system {
        pub(crate) use system_clock::SystemClock;
        mod system_clock;
    }
}

pub mod di {
    pub use core_module::CoreModule;
    mod core_module;
}

pub mod git {
    pub mod api {
        pub use git_client::GitClient;
        mod git_client;
    }

    pub mod model {
        pub use git_environment::GitEnvironment;
        pub use git_error::GitError;
        pub use git_output::GitOutput;
        mod git_environment;
        mod git_error;
        mod git_output;
    }

    pub(crate) mod system {
        pub(crate) use system_git_client::SystemGitClient;
        mod system_git_client;
    }

    pub(crate) mod util {
        mod git_output_ext;
    }
}

pub mod harness {
    pub mod api {
        pub use harness::Harness;
        pub use hook::Hook;
        pub use payload_reader::PayloadReader;
        mod harness;
        mod hook;
        mod payload_reader;
    }

    pub mod model {
        pub use failure_policy::FailurePolicy;
        pub use hook_call::HookCall;
        pub use hook_input::HookInput;
        pub use hook_outcome::HookOutcome;
        pub use hook_profile::HookProfile;
        pub use payload_error::PayloadError;
        mod failure_policy;
        mod hook_call;
        mod hook_input;
        mod hook_outcome;
        mod hook_profile;
        mod payload_error;
    }

    pub(crate) mod system {
        pub(crate) use stdin_payload_reader::StdinPayloadReader;
        pub(crate) use system_harness::SystemHarness;
        mod stdin_payload_reader;
        mod system_harness;
    }

    pub(crate) mod util {
        mod hook_call_ext;
    }
}

pub mod installation {
    pub mod api {
        pub use installation::Installation;
        mod installation;
    }

    pub(crate) mod system {
        pub(crate) use system_installation::SystemInstallation;
        mod system_installation;
    }
}

pub mod model {
    pub use safe_id::SafeId;
    mod safe_id;
}

pub mod scratch {
    pub mod api {
        pub use scratch_directory::ScratchDirectory;
        mod scratch_directory;
    }

    pub(crate) mod file {
        pub(crate) use file_scratch_directory::FileScratchDirectory;
        mod file_scratch_directory;
    }

    pub mod model {
        pub use scratch_error::ScratchError;
        mod scratch_error;
    }
}

#[cfg(any(test, feature = "fake"))]
#[path = "../fixture"]
pub mod fixture {
    pub mod scratch {
        pub mod fake {
            pub use fake_scratch_directory::FakeScratchDirectory;
            mod fake_scratch_directory;
        }
    }
}
