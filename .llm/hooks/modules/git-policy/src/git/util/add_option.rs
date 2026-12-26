use crate::util::StrExt;

pub(crate) fn is_staging_everything(arguments: &[String]) -> bool {
    arguments.iter().any(|argument| {
        matches!(argument.as_str(), "-A" | "--all" | "." | "./") || argument.has_short_letter('A')
    })
}
