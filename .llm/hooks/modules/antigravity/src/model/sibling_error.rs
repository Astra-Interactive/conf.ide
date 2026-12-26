use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum SiblingError {
    #[error("the directory of its binary is unknown")]
    Locate,
    #[error("it could not start: {source}")]
    Start {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("it did not take the payload: {source}")]
    Send {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("its result could not be read: {source}")]
    Wait {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
