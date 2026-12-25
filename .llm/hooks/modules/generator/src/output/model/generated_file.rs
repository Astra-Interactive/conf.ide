#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GeneratedFile {
    pub(crate) path: String,
    pub(crate) content: String,
    pub(crate) ownership: Ownership,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Ownership {
    Marked,
    Always,
}
