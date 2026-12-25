use crate::git::api::GitClient;
use crate::git::model::{GitEnvironment, GitError, GitOutput};
use std::path::Path;
use std::process::Command;

pub(crate) struct SystemGitClient;

impl GitClient for SystemGitClient {
    fn run(
        &self,
        directory: &Path,
        environment: GitEnvironment,
        arguments: &[&str],
    ) -> Result<GitOutput, GitError> {
        let mut command = Command::new("git");
        command.arg("-C").arg(directory).args(arguments);
        if environment == GitEnvironment::WithoutRepository {
            command.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE");
        }
        let output = command.output().map_err(|error| GitError::Start {
            source: error.into(),
        })?;
        Ok(GitOutput {
            exit_code: output.status.code(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }
}
