pub mod di {
    pub use readonly_policy_module::ReadonlyPolicyModule;
    mod readonly_policy_module;
}

pub(crate) mod hook {
    pub(crate) use readonly_guard_hook::ReadonlyGuardHook;
    mod readonly_guard_hook;
}

pub(crate) mod model {
    pub(crate) use quote_state::QuoteState;
    pub(crate) use shell_part::ShellPart;
    pub(crate) use shell_word::ShellWord;
    mod quote_state;
    mod shell_part;
    mod shell_word;
}

pub(crate) mod scanner {
    pub(crate) use command_scanner::CommandScanner;
    mod command_scanner;
}

pub mod util {
    pub use allowlist_text::format_allowlist;
    pub(crate) use command_allowance::{
        is_free_form_command, is_readonly_call, is_readonly_gradle,
    };
    pub(crate) use command_text::{
        find_parameter_length, has_forbidden_syntax, is_null_redirection, is_shell_space,
    };
    mod allowlist_text;
    mod command_allowance;
    mod command_text;
    mod shell_part_ext;
    mod shell_word_ext;
}

#[cfg(test)]
#[path = "../test"]
mod test {
    mod util {
        mod allowlist_text_test;
        mod command_allowance_test;
    }
}
