use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub(crate) enum InstallError {
    #[error("could not run {program}")]
    Start {
        program: String,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("cargo build --release failed; nothing was replaced")]
    Build,
    #[error("cargo build --release built no binary for instances/{name}; nothing was replaced")]
    MissingBinary { name: String },
    #[error("could not list {}", .path.display())]
    List {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("could not install {}", .path.display())]
    Copy {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
