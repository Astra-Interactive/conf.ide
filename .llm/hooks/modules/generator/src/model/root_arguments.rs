use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RootArguments {
    pub(crate) root: Option<PathBuf>,
    pub(crate) rest: Vec<OsString>,
}
