use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub(crate) enum OutputError {
    #[error("could not lock {}", .path.display())]
    Lock {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("could not list {}", .path.display())]
    List {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("could not write {}", .path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("could not remove {}", .path.display())]
    Remove {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
