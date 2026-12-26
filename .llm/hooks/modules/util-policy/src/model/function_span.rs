#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FunctionSpan {
    pub(crate) name: String,
    pub(crate) body_start: usize,
    pub(crate) body_end: usize,
    pub(crate) next_index: usize,
}
