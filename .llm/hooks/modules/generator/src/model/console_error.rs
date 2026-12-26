use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum ConsoleError {
    #[error("could not write to the console")]
    Write {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
