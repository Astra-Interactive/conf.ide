use crate::util::StrExt;

pub(crate) fn is_shell(name: &str) -> bool {
    matches!(name, "bash" | "sh" | "zsh" | "dash")
}

pub(crate) fn find_shell_script(words: &[String]) -> Option<&str> {
    let mut arguments = words.iter().enumerate().skip(1);
    let (index, _) = arguments.find(|(_, word)| word.has_short_letter('c'))?;
    words.get(index + 1).map(String::as_str)
}
