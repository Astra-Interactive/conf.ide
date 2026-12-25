use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum GhAliasError {
    #[error("could not wait for or stop gh alias list: {source}")]
    Stop {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
