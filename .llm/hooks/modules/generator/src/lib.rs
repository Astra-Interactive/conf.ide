pub mod agent {
    pub mod model {
        pub(crate) use agent_config::AgentConfig;
        pub(crate) use agent_guards::{AgentGuards, EditGuard};
        pub(crate) use agent_source::AgentSource;
        pub(crate) use antigravity_agent_config::AntigravityAgentConfig;
        pub(crate) use claude_agent_config::ClaudeAgentConfig;
        pub(crate) use codex_agent_config::CodexAgentConfig;
        pub use shell_allowlists::ShellAllowlists;
        pub(crate) use shell_mode::ShellMode;
        mod agent_config;
        mod agent_guards;
        mod agent_source;
        mod antigravity_agent_config;
        mod claude_agent_config;
        mod codex_agent_config;
        mod shell_allowlists;
        mod shell_mode;
    }

    pub(crate) mod util {
        pub(crate) use allowlist_selection::select_allowlist;
        pub(crate) use antigravity_agent_render::render_antigravity_agent;
        pub(crate) use claude_agent_render::render_claude_agent;
        pub(crate) use codex_agent_render::render_codex_agent;
        pub(crate) use guard_rules::compose_instructions;
        mod agent_guards_ext;
        mod allowlist_selection;
        mod antigravity_agent_config_ext;
        mod antigravity_agent_render;
        mod claude_agent_config_ext;
        mod claude_agent_render;
        mod codex_agent_config_ext;
        mod codex_agent_render;
        mod guard_rules;
    }
}

pub(crate) mod api {
    pub(crate) use console::Console;
    mod console;
}

pub(crate) mod command {
    pub(crate) use check_references_command::CheckReferencesCommand;
    mod check_references_command;
}

pub mod di {
    pub use generator_module::GeneratorModule;
    pub use reference_module::ReferenceModule;
    mod generator_module;
    mod reference_module;
}

pub(crate) mod document {
    pub(crate) mod model {
        pub(crate) use document::Document;
        pub(crate) use document_group::DocumentGroup;
        pub(crate) use index_pointer::IndexPointer;
        mod document;
        mod document_group;
        mod index_pointer;
    }

    pub(crate) mod util {
        pub(crate) use index_links::{
            collect_index_pointers, collect_rule_clashes, collect_unlinked_paths,
        };
        pub(crate) use rule_render::{render_group_rules, render_own_rules};
        mod document_group_ext;
        mod index_links;
        mod rule_render;
    }
}

pub(crate) mod hook {
    pub(crate) use generate_hook::GenerateHook;
    mod generate_hook;
}

pub(crate) mod install {
    pub(crate) mod api {
        pub(crate) use binary_installer::BinaryInstaller;
        mod binary_installer;
    }

    pub(crate) mod model {
        pub(crate) use install_error::InstallError;
        mod install_error;
    }

    pub(crate) mod system {
        pub(crate) use cargo_binary_installer::CargoBinaryInstaller;
        mod cargo_binary_installer;
    }
}

pub(crate) mod model {
    pub(crate) use console_error::ConsoleError;
    pub(crate) use generation_error::GenerationError;
    pub(crate) use generation_report::GenerationReport;
    pub(crate) use root_arguments::RootArguments;
    pub(crate) use root_origin::RootOrigin;
    mod console_error;
    mod generation_error;
    mod generation_report;
    mod root_arguments;
    mod root_origin;
}

pub(crate) mod output {
    pub(crate) mod api {
        pub(crate) use output_repository::OutputRepository;
        mod output_repository;
    }

    pub(crate) mod file {
        pub(crate) use file_output_repository::FileOutputRepository;
        mod file_output_repository;
    }

    pub(crate) mod model {
        pub(crate) use generated_file::{GeneratedFile, Ownership};
        pub(crate) use generated_link::GeneratedLink;
        pub(crate) use generated_skill::GeneratedSkill;
        pub(crate) use output_change::OutputChange;
        pub(crate) use output_error::OutputError;
        pub(crate) use output_plan::OutputPlan;
        mod generated_file;
        mod generated_link;
        mod generated_skill;
        mod output_change;
        mod output_error;
        mod output_plan;
    }

    pub(crate) mod util {
        pub(crate) use generation_marker::{format_marker, is_generated};
        pub(crate) use yaml_scalar::{format_description, quote_text};
        mod generation_marker;
        mod output_plan_ext;
        mod yaml_scalar;
    }
}

pub(crate) mod reference {
    pub(crate) mod api {
        pub(crate) use reference_repository::ReferenceRepository;
        mod reference_repository;
    }

    pub(crate) mod file {
        pub(crate) use file_reference_repository::FileReferenceRepository;
        mod file_reference_repository;
    }

    pub(crate) mod model {
        pub(crate) use reference_corpus::{ReferenceCorpus, TextFile};
        pub(crate) use reference_error::ReferenceError;
        pub(crate) use referenced_document::ReferencedDocument;
        mod reference_corpus;
        mod reference_error;
        mod referenced_document;
    }

    pub(crate) mod usecase {
        pub(crate) use check_references_use_case::CheckReferencesUseCase;
        mod check_references_use_case;
    }

    pub(crate) mod util {
        pub(crate) use reference_pattern::parse_pattern;
        pub(crate) use reference_problem::find_reference_problem;
        mod reference_corpus_ext;
        mod reference_pattern;
        mod reference_problem;
        mod referenced_document_ext;
    }
}

pub(crate) mod skill {
    pub(crate) mod model {
        pub(crate) use claude_skill_config::ClaudeSkillConfig;
        pub(crate) use skill_config::SkillConfig;
        pub(crate) use skill_source::SkillSource;
        mod claude_skill_config;
        mod skill_config;
        mod skill_source;
    }

    pub(crate) mod util {
        mod claude_skill_config_ext;
        mod skill_source_ext;
    }
}

pub(crate) mod source {
    pub(crate) mod api {
        pub(crate) use source_repository::SourceRepository;
        mod source_repository;
    }

    pub(crate) mod file {
        pub(crate) use document_config::DocumentConfig;
        pub(crate) use file_source_repository::FileSourceRepository;
        mod document_config;
        mod file_source_repository;
    }

    pub(crate) mod model {
        pub(crate) use source_error::SourceError;
        pub(crate) use source_tree::SourceTree;
        mod source_error;
        mod source_tree;
    }
}

pub(crate) mod system {
    pub(crate) use stream_console::StreamConsole;
    mod stream_console;
}

pub(crate) mod usecase {
    pub(crate) use generate_outputs_use_case::GenerateOutputsUseCase;
    pub(crate) use install_binaries_use_case::InstallBinariesUseCase;
    mod generate_outputs_use_case;
    mod install_binaries_use_case;
}

pub(crate) mod util {
    pub(crate) use error_chain::format_error_chain;
    pub(crate) use root_argument::split_root_arguments;
    mod error_chain;
    mod root_argument;
}

pub(crate) mod wiring {
    pub(crate) mod model {
        pub(crate) use harness_config::{AgentHarness, ClaudeHarness, HarnessConfig};
        pub(crate) use hook_entry::HookEntry;
        pub(crate) use hook_failure::HookFailure;
        pub(crate) use hook_manifest::HookManifest;
        mod harness_config;
        mod hook_entry;
        mod hook_failure;
        mod hook_manifest;
    }

    pub(crate) mod util {
        pub(crate) use antigravity_hooks_render::render_antigravity_hooks;
        pub(crate) use entry_grouping::{collect_events, collect_matchers};
        pub(crate) use settings_render::render_settings;
        mod antigravity_hooks_render;
        mod entry_grouping;
        mod hook_entry_ext;
        mod hook_failure_ext;
        mod hook_manifest_ext;
        mod settings_render;
    }
}

#[cfg(test)]
#[path = "../test"]
mod test {
    mod document {
        mod util {
            mod document_group_ext_test;
        }
    }
}
