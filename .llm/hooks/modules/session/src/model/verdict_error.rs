use crate::model::SessionMarkerError;
use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum VerdictError {
    #[error("a commit phrase pattern does not compile: {source}")]
    Pattern {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error(transparent)]
    Marker(#[from] SessionMarkerError),
}
