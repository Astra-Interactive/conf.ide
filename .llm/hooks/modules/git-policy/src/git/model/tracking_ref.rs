#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TrackingRef {
    pub(crate) name: String,
    pub(crate) commit: String,
}
