#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SiblingOutput {
    pub(crate) exit_code: Option<i32>,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}
