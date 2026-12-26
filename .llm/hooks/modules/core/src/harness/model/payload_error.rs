use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum PayloadError {
    #[error("the hook payload could not be read: {source}")]
    Read {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("the hook payload is not one JSON document: {source}")]
    Parse {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
