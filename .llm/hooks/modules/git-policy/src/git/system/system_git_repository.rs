use crate::git::api::GitRepository;
use crate::git::model::GitLookupError;
use crate::util::{StrExt, decode_process_text};
use conf_hooks_core::git::api::GitClient;
use conf_hooks_core::git::model::{GitEnvironment, GitError, GitOutput};
use std::io;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct SystemGitRepository {
    git_client: Arc<dyn GitClient>,
}

impl SystemGitRepository {
    pub(crate) fn new(git_client: Arc<dyn GitClient>) -> Self {
        Self { git_client }
    }

    fn create_start_error(error: GitError) -> GitLookupError {
        let GitError::Start { source } = error;
        let failure = source.downcast_ref::<io::Error>();
        let (exception, message) = match failure.map(io::Error::kind) {
            Some(io::ErrorKind::InvalidInput) => ("ValueError", "embedded null byte".to_owned()),
            Some(io::ErrorKind::NotFound) => (
                "FileNotFoundError",
                "[Errno 2] No such file or directory: 'git'".to_owned(),
            ),
            Some(io::ErrorKind::PermissionDenied) => (
                "PermissionError",
                "[Errno 13] Permission denied: 'git'".to_owned(),
            ),
            _ => {
                let code = failure
                    .and_then(io::Error::raw_os_error)
                    .unwrap_or_default();
                let described = source.to_string();
                let cause = described.split(" (os error").next().unwrap_or_default();
                ("OSError", format!("[Errno {code}] {cause}: 'git'"))
            }
        };
        GitLookupError::Unstartable {
            exception: exception.to_owned(),
            message,
        }
    }

    fn run(&self, directory: &str, arguments: &[&str]) -> Result<GitOutput, GitLookupError> {
        let directory = Path::new(directory);
        self.git_client
            .run(directory, GitEnvironment::Inherited, arguments)
            .map_err(Self::create_start_error)
    }

    fn create_failure(arguments: &[&str], output: &GitOutput) -> GitLookupError {
        let errors = decode_process_text(&output.stderr);
        let joined = errors.split_spaces().join(" ");
        let mut detail: String = joined.chars().take(Self::DETAIL_LENGTH).collect();
        if detail.is_empty() {
            detail = match output.exit_code {
                Some(exit_code) => format!("exit {exit_code}"),
                None => "exit unknown".to_owned(),
            };
        }
        GitLookupError::Failed {
            arguments: arguments.join(" "),
            detail,
        }
    }

    const DETAIL_LENGTH: usize = 200;
}

impl GitRepository for SystemGitRepository {
    fn is_directory(&self, directory: &str) -> bool {
        Path::new(directory).is_dir()
    }

    fn load_output(&self, directory: &str, arguments: &[&str]) -> Result<String, GitLookupError> {
        let output = self.run(directory, arguments)?;
        if !output.is_success() {
            return Ok(String::new());
        }
        Ok(decode_process_text(&output.stdout)
            .strip_spaces()
            .to_owned())
    }

    fn load_lines(
        &self,
        directory: &str,
        arguments: &[&str],
        is_absent_allowed: bool,
    ) -> Result<Vec<String>, GitLookupError> {
        let raw_arguments: Vec<&str> = std::iter::once("--no-replace-objects")
            .chain(arguments.iter().copied())
            .collect();
        let output = self.run(directory, &raw_arguments)?;
        let is_absent = is_absent_allowed && output.exit_code == Some(1);
        if !output.is_success() && !is_absent {
            return Err(Self::create_failure(arguments, &output));
        }
        let text = decode_process_text(&output.stdout);
        let lines = text
            .split_python_lines()
            .into_iter()
            .map(StrExt::strip_spaces);
        Ok(lines
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect())
    }
}
