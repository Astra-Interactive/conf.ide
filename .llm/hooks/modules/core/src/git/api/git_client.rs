use crate::git::model::{GitEnvironment, GitError, GitOutput};
use std::path::Path;

pub trait GitClient: Send + Sync {
    fn run(
        &self,
        directory: &Path,
        environment: GitEnvironment,
        arguments: &[&str],
    ) -> Result<GitOutput, GitError>;
}
