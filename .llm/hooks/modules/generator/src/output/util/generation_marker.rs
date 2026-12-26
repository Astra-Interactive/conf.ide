const MARKER_START: &str = "Generated from ";
const MARKER_GENERATORS: [&str; 3] = [
    " by generate;",
    " by .claude/hooks/generate-rules.py;",
    " by scripts/generate-agents.py;",
];

pub(crate) fn format_marker(source: &str, subject: &str) -> String {
    format!("{MARKER_START}{source} by generate; edit {subject} and rerun.")
}

fn is_marker_line(line: &str) -> bool {
    let text = line.trim_start_matches("# ").trim_start_matches("<!-- ");
    text.starts_with(MARKER_START)
        && MARKER_GENERATORS
            .iter()
            .any(|generator| text.contains(generator))
}

pub(crate) fn is_generated(content: &str) -> bool {
    let mut lines = content.lines();
    let Some(first) = lines.next() else {
        return false;
    };
    if first.trim_end() != "---" {
        return is_marker_line(first);
    }
    let is_in_frontmatter = lines
        .by_ref()
        .take_while(|line| line.trim_end() != "---")
        .any(is_marker_line);
    is_in_frontmatter
        || lines
            .find(|line| !line.trim().is_empty())
            .is_some_and(is_marker_line)
}
