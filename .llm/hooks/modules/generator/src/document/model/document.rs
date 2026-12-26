#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Document {
    pub(crate) name: String,
    pub(crate) path: String,
    pub(crate) body: String,
    pub(crate) paths: Option<Vec<String>>,
}
