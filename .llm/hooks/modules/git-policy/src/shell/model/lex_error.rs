#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
pub(crate) enum LexError {
    #[error("maximum recursion depth exceeded while calling a Python object")]
    NestedTooDeep,
}
