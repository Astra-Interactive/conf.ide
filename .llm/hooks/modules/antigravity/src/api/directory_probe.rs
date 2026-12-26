pub(crate) trait DirectoryProbe: Send + Sync {
    fn is_directory(&self, path: &str) -> bool;
}
