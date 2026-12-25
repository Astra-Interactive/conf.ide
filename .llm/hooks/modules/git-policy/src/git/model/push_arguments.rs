#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PushArguments {
    pub(crate) remote: String,
    pub(crate) refspecs: Vec<String>,
    pub(crate) is_delete: bool,
}
