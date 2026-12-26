use crate::model::UtilFinding;

impl UtilFinding {
    pub(crate) fn format_detail(&self) -> String {
        match self {
            Self::ComplexFunction {
                file_name,
                function_name,
                body_lines,
                max_nontrivial_arms,
                branch_count,
            } => {
                let mut reasons = Vec::new();
                if *body_lines > Self::MAX_BODY_LINES {
                    reasons.push(format!("{body_lines} lines > {}", Self::MAX_BODY_LINES));
                }
                if *max_nontrivial_arms >= Self::MIN_NONTRIVIAL_ARMS {
                    reasons.push(format!(
                        "{max_nontrivial_arms} non-trivial arms >= {}",
                        Self::MIN_NONTRIVIAL_ARMS
                    ));
                }
                if *branch_count > Self::MAX_BRANCHES {
                    reasons.push(format!("{branch_count} branches > {}", Self::MAX_BRANCHES));
                }
                format!("{file_name}: {function_name} ({})", reasons.join(", "))
            }
            Self::CrowdedDirectory {
                directory,
                function_count,
            } => format!(
                "{directory} ({function_count} functions > {})",
                Self::MAX_DIRECTORY_FUNCTIONS
            ),
        }
    }
}
