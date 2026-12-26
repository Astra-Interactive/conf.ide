use crate::util::CharExt;

pub(crate) fn find_redirection_target(word: &str) -> Option<&str> {
    let after_digits = word.trim_start_matches(CharExt::is_python_digit);
    let operators = [">>", ">", "<", "&>>", "&>"];
    let rest = operators
        .iter()
        .find_map(|operator| after_digits.strip_prefix(operator))?;
    let target = rest.strip_suffix('\n').unwrap_or(rest);
    (!target.contains('\n')).then_some(target)
}
