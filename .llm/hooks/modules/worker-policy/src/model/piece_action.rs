#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum PieceAction {
    Allow,
    Refuse,
    Inspect(Vec<String>),
}
