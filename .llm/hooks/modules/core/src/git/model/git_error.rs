use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("could not start git")]
    Start {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
