#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FunctionMetrics {
    pub(crate) name: String,
    pub(crate) body_lines: usize,
    pub(crate) max_nontrivial_arms: usize,
    pub(crate) branch_count: usize,
}
