use serde_json::Value;
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HookCall {
    pub arguments: Vec<OsString>,
    pub payload: Value,
    pub working_directory: PathBuf,
}
