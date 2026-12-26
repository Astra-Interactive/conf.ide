use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum GlobError {
    #[error("{glob} has an unclosed brace")]
    Unbalanced { glob: String },
    #[error("a glob does not compile: {source}")]
    Pattern {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
