#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Piece {
    pub(crate) text: String,
    pub(crate) bodies: Vec<String>,
}
