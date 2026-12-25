pub mod di {
    pub use comment_policy_module::CommentPolicyModule;
    mod comment_policy_module;
}

pub(crate) mod hook {
    pub(crate) use comment_guard_hook::CommentGuardHook;
    mod comment_guard_hook;
}

pub(crate) mod model {
    pub(crate) use commented_file::CommentedFile;
    mod commented_file;
}

pub(crate) mod util {
    pub(crate) use comment_reminder::format_reminder;
    pub(crate) use edit_comments::{count_patch_comments, find_edit_comments};
    mod comment_reminder;
    mod edit_comments;
}
