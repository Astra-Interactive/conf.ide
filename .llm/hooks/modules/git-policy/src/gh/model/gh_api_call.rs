#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GhApiCall {
    pub(crate) method: Option<String>,
    pub(crate) path: Option<String>,
    pub(crate) fields: Vec<String>,
    pub(crate) has_input: bool,
}
