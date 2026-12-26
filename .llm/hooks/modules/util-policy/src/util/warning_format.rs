use crate::model::UtilFinding;

pub(crate) fn format_util_warning(findings: &[UtilFinding]) -> String {
    let details: Vec<String> = findings.iter().map(UtilFinding::format_detail).collect();
    format!(
        "util-guard: {}. Move complex or branching logic out of util/ into a role class (policy/, strategy/, pipeline/, codec/) or decorator/ (patterns.md, arch-domain.md).",
        details.join("; ")
    )
}
