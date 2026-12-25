use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub(crate) enum SourceError {
    #[error("could not read {}", .path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("could not parse {}", .path.display())]
    Parse {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
