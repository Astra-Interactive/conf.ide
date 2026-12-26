pub mod di {
    pub use root_module::RootModule;
    pub(crate) use shell_allowlist_module::ShellAllowlistModule;
    mod root_module;
    mod shell_allowlist_module;
}
