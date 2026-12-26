#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct BranchTally {
    pub(crate) max_nontrivial_arms: usize,
    pub(crate) branch_count: usize,
}
