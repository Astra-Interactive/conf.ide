pub mod di {
    pub use edit_guard_module::EditGuardModule;
    mod edit_guard_module;
}

pub(crate) mod hook {
    pub(crate) use block_edits_hook::BlockEditsHook;
    mod block_edits_hook;
}
