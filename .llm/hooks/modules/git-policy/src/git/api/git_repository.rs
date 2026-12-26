use crate::git::model::GitLookupError;

pub(crate) trait GitRepository: Send + Sync {
    fn is_directory(&self, directory: &str) -> bool;

    fn load_output(&self, directory: &str, arguments: &[&str]) -> Result<String, GitLookupError>;

    fn load_lines(
        &self,
        directory: &str,
        arguments: &[&str],
        is_absent_allowed: bool,
    ) -> Result<Vec<String>, GitLookupError>;
}
