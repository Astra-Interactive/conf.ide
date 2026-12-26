#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TargetEdit {
    pub(crate) path: String,
    pub(crate) fallback_content: Option<String>,
}
