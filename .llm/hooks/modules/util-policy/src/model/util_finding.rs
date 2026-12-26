#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum UtilFinding {
    ComplexFunction {
        file_name: String,
        function_name: String,
        body_lines: usize,
        max_nontrivial_arms: usize,
        branch_count: usize,
    },
    CrowdedDirectory {
        directory: String,
        function_count: usize,
    },
}

impl UtilFinding {
    pub(crate) const MAX_BODY_LINES: usize = 35;
    pub(crate) const MIN_NONTRIVIAL_ARMS: usize = 4;
    pub(crate) const MAX_BRANCHES: usize = 6;
    pub(crate) const MAX_DIRECTORY_FUNCTIONS: usize = 15;
}
