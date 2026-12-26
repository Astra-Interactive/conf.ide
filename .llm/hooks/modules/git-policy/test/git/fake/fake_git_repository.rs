use crate::git::api::GitRepository;
use crate::git::model::GitLookupError;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) struct FakeGitRepository {
    queries: BTreeMap<String, AtomicUsize>,
}

impl FakeGitRepository {
    pub(crate) fn new(directories: BTreeMap<String, AtomicUsize>) -> Self {
        Self {
            queries: directories,
        }
    }

    pub(crate) fn count_queries(&self, directory: &str) -> usize {
        self.queries
            .get(directory)
            .map_or(0, |counter| counter.load(Ordering::SeqCst))
    }

    fn increment_directory(&self, directory: &str) -> Result<(), GitLookupError> {
        let Some(counter) = self.queries.get(directory) else {
            return Err(GitLookupError::Failed {
                arguments: String::new(),
                detail: format!("unknown directory: {directory}"),
            });
        };
        counter.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

impl GitRepository for FakeGitRepository {
    fn is_directory(&self, directory: &str) -> bool {
        self.queries.contains_key(directory)
    }

    fn load_output(&self, directory: &str, arguments: &[&str]) -> Result<String, GitLookupError> {
        self.increment_directory(directory)?;
        match arguments {
            ["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"] => {
                Ok("refs/remotes/origin/main".to_owned())
            }
            ["config", "--get-all", "remote.origin.push"] => Ok(String::new()),
            ["config", "--bool", "--get", "remote.origin.mirror"] => Ok(String::new()),
            ["config", "--get", "push.default"] => Ok("simple".to_owned()),
            ["rev-parse", "--symbolic-full-name", name] => Ok(format!("refs/heads/{name}")),
            ["config", "--get", _key] => Ok(String::new()),
            _ => Ok(String::new()),
        }
    }

    fn load_lines(
        &self,
        directory: &str,
        arguments: &[&str],
        _is_absent_allowed: bool,
    ) -> Result<Vec<String>, GitLookupError> {
        self.increment_directory(directory)?;
        match arguments {
            ["config", "--get", "remote.origin.url"] => {
                Ok(vec!["git@github.com:org/repo.git".to_owned()])
            }
            [
                "for-each-ref",
                "--format=%(objectname) %(refname)",
                "refs/remotes/origin/",
            ] => Ok(vec!["1111111 refs/remotes/origin/main".to_owned()]),
            ["config", "--get-all", "user.email"] => Ok(vec!["dev@example.com".to_owned()]),
            ["config", "--get-all", "guard.email"] => Ok(Vec::new()),
            _ => Ok(Vec::new()),
        }
    }
}
