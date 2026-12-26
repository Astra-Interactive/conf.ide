#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum OutputChange {
    Wrote { path: String },
    Removed { path: String },
    Unmarked { path: String },
}
