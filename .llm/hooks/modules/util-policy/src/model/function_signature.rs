#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FunctionSignature {
    pub(crate) name: String,
    pub(crate) after_params: usize,
}
