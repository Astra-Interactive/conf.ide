use crate::git::model::GitError;
use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ScratchError {
    #[error(transparent)]
    Git(#[from] GitError),
    #[error("{} is not inside a git repository", .directory.display())]
    OutsideRepository { directory: PathBuf },
    #[error("could not create {}: {source}", .path.display())]
    Create {
        path: PathBuf,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}
