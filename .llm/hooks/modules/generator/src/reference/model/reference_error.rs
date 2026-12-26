use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReferenceError {
    #[error("could not read {}", .path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("no documents under {}", .path.display())]
    NoDocuments { path: PathBuf },
    #[error("could not compile a reference pattern")]
    Pattern {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
