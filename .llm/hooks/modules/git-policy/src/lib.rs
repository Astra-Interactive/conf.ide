pub(crate) mod caller {
    pub(crate) mod api {
        pub(crate) use caller_repository::CallerRepository;
        mod caller_repository;
    }

    pub(crate) mod file {
        pub(crate) use file_caller_repository::FileCallerRepository;
        mod file_caller_repository;
    }

    pub(crate) mod model {
        pub(crate) use caller::Caller;
        pub(crate) use caller_identity::CallerIdentity;
        mod caller;
        mod caller_identity;
    }

    pub(crate) mod util {
        pub(crate) use caller_resolve::{resolve_agent_caller, resolve_window_caller};
        mod caller_resolve;
    }
}

pub mod di {
    pub use git_policy_module::GitPolicyModule;
    mod git_policy_module;
}

pub(crate) mod gh {
    pub(crate) mod api {
        pub(crate) use gh_alias_repository::GhAliasRepository;
        mod gh_alias_repository;
    }

    pub(crate) mod model {
        pub(crate) use gh_alias_error::GhAliasError;
        pub(crate) use gh_api_call::GhApiCall;
        pub(crate) use gh_word::GhWord;
        mod gh_alias_error;
        mod gh_api_call;
        mod gh_word;
    }

    pub(crate) mod system {
        pub(crate) use system_gh_alias_repository::SystemGhAliasRepository;
        mod system_gh_alias_repository;
    }

    pub(crate) mod usecase {
        pub(crate) use inspect_gh_use_case::InspectGhUseCase;
        mod inspect_gh_use_case;
    }

    pub(crate) mod util {
        pub(crate) use gh_api_check::check_gh_api;
        pub(crate) use gh_command_path::collect_command_words;
        pub(crate) use gh_route_match::{has_graphql_write, is_graphql_route, is_write_route};
        mod gh_api_check;
        mod gh_command_path;
        mod gh_route_match;
    }
}

pub(crate) mod git {
    pub(crate) mod api {
        pub(crate) use git_repository::GitRepository;
        mod git_repository;
    }

    pub(crate) mod model {
        pub(crate) use git_lookup_error::GitLookupError;
        pub(crate) use global_options::GlobalOptions;
        pub(crate) use push_arguments::PushArguments;
        pub(crate) use tracking_ref::TrackingRef;
        mod git_lookup_error;
        mod global_options;
        mod push_arguments;
        mod tracking_ref;
    }

    pub(crate) mod system {
        pub(crate) use system_git_repository::SystemGitRepository;
        mod system_git_repository;
    }

    pub(crate) mod usecase {
        pub(crate) use inspect_commit_use_case::InspectCommitUseCase;
        pub(crate) use inspect_git_use_case::InspectGitUseCase;
        pub(crate) use inspect_ownership_use_case::InspectOwnershipUseCase;
        pub(crate) use inspect_push_use_case::InspectPushUseCase;
        mod inspect_commit_use_case;
        mod inspect_git_use_case;
        mod inspect_ownership_use_case;
        mod inspect_push_use_case;
    }

    pub(crate) mod util {
        pub(crate) use add_option::is_staging_everything;
        pub(crate) use author_line::find_author_email;
        pub(crate) use branch_name::{find_branch_name, is_protected_branch};
        pub(crate) use commit_option::scan_for_amend;
        pub(crate) use global_option_scan::{has_command_line_alias, scan_global_options};
        pub(crate) use nested_script::{collect_rebase_scripts, find_trigger_script};
        pub(crate) use push_option::parse_push_arguments;
        pub(crate) use refspec_mapping::collect_mapped_destinations;
        mod add_option;
        mod author_line;
        mod branch_name;
        mod commit_option;
        mod git_lookup_error_ext;
        mod global_option_scan;
        mod nested_script;
        mod push_option;
        mod refspec_mapping;
    }
}

pub(crate) mod hook {
    pub(crate) use git_guard_hook::GitGuardHook;
    mod git_guard_hook;
}

pub(crate) mod model {
    pub(crate) use denial::Denial;
    pub(crate) use denial_reason::DenialReason;
    pub(crate) use git_override::GitOverride;
    pub(crate) use home_directory::HomeDirectory;
    pub(crate) use inspection::{
        CommitRequest, Inspection, Invocation, OwnershipRequest, PushRequest, Script,
    };
    mod denial;
    mod denial_reason;
    mod git_override;
    mod home_directory;
    mod inspection;
}

pub(crate) mod shell {
    pub(crate) mod expander {
        pub(crate) use script_expander::ScriptExpander;
        mod script_expander;
    }

    pub(crate) mod lexer {
        pub(crate) use script_lexer::ScriptLexer;
        mod script_lexer;
    }

    pub(crate) mod model {
        pub(crate) use command_separator::CommandSeparator;
        pub(crate) use heredoc::Heredoc;
        pub(crate) use heredoc_match::HeredocMatch;
        pub(crate) use lex_error::LexError;
        pub(crate) use lexed_script::{HeredocBody, LexedScript};
        pub(crate) use scan_step::ScanStep;
        pub(crate) use shlex_error::ShlexError;
        pub(crate) use simple_command::SimpleCommand;
        mod command_separator;
        mod heredoc;
        mod heredoc_match;
        mod lex_error;
        mod lexed_script;
        mod scan_step;
        mod shlex_error;
        mod simple_command;
    }

    pub(crate) mod tokenizer {
        pub(crate) use shlex_tokenizer::ShlexTokenizer;
        mod shlex_tokenizer;
    }

    pub(crate) mod util {
        pub(crate) use argument_list::format_argument_list;
        pub(crate) use assignment_match::is_assignment;
        pub(crate) use heredoc_scan::find_heredoc;
        pub(crate) use push_mention::has_push_or_merge;
        pub(crate) use redirection_scan::find_redirection_target;
        pub(crate) use shell_name::{find_shell_script, is_shell};
        pub(crate) use shell_quote::quote_words;
        pub(crate) use substitution_scan::collect_substitutions;
        mod argument_list;
        mod assignment_match;
        mod heredoc_scan;
        mod push_mention;
        mod redirection_scan;
        mod shell_name;
        mod shell_quote;
        mod simple_command_ext;
        mod substitution_scan;
    }
}

pub(crate) mod util {
    pub(crate) use char_ext::CharExt;
    pub(crate) use path_text::{join_path, split_base_name};
    pub(crate) use process_text_decode::decode_process_text;
    pub(crate) use str_ext::StrExt;
    mod char_ext;
    mod denial_ext;
    mod denial_reason_ext;
    mod home_directory_ext;
    mod path_text;
    mod process_text_decode;
    mod str_ext;
}

#[cfg(test)]
#[path = "../test"]
mod test {
    mod caller {
        pub(crate) mod fake {
            pub(crate) use fake_caller_repository::FakeCallerRepository;
            mod fake_caller_repository;
        }
    }

    mod gh {
        pub(crate) mod fake {
            pub(crate) use fake_gh_alias_repository::FakeGhAliasRepository;
            mod fake_gh_alias_repository;
        }
    }

    mod git {
        pub(crate) mod fake {
            pub(crate) use fake_git_repository::FakeGitRepository;
            mod fake_git_repository;
        }

        mod usecase {
            mod inspect_push_use_case_test;
        }
    }

    mod hook {
        mod git_guard_hook_test;
    }

    mod shell {
        mod expander {
            mod script_expander_test;
        }

        mod lexer {
            mod script_lexer_test;
        }
    }
}
