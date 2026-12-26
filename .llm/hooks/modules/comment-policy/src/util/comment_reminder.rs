use crate::model::CommentedFile;

const RUST_RULES: &str = ".llm/docs/rules/comments.md, docs-rust skill";
const KOTLIN_RULES: &str = ".llm/docs/rules/comments.md, docs-kotlin skill";

pub(crate) fn format_reminder(files: &[CommentedFile]) -> String {
    let total: usize = files.iter().map(|file| file.comment_lines).sum();
    let names: Vec<&str> = files
        .iter()
        .map(|file| file.path.rsplit('/').next().unwrap_or_default())
        .collect();
    let mut rules: Vec<&str> = Vec::new();
    for file in files {
        let rule = if file.path.ends_with(".rs") {
            RUST_RULES
        } else {
            KOTLIN_RULES
        };
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }
    let names = names.join(", ");
    let rules = rules.join("; ");
    format!(
        "comment-guard: {total} comment line(s) written to {names}. Comments and doc comments are written only when the task or the user asks for them (or a configured linter or an approved workaround demands one); a comment that is written says only why, never what ({rules}). Re-read each one now and delete those that restate the code."
    )
}
