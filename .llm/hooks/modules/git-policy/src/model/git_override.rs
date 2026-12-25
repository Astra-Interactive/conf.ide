#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GitOverride {
    pub(crate) name: String,
    pub(crate) setting: String,
}
