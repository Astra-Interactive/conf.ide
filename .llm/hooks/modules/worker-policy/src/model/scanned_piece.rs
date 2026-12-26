#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ScannedPiece {
    pub(crate) text: String,
    pub(crate) body_indices: Vec<usize>,
}
