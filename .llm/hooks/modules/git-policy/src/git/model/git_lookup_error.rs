#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
pub(crate) enum GitLookupError {
    #[error("{exception}: {message}")]
    Unstartable { exception: String, message: String },
    #[error("git {arguments} failed ({detail})")]
    Failed { arguments: String, detail: String },
}
