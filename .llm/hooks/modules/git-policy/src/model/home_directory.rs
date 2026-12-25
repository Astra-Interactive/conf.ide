#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct HomeDirectory {
    pub(crate) path: Option<String>,
    pub(crate) user: Option<String>,
}
