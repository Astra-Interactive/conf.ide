fn find_previous(text: &[char], index: usize) -> Option<char> {
    let previous = index.checked_sub(1)?;
    text.get(previous).copied()
}

pub(crate) fn is_comment_start(text: &[char], index: usize) -> bool {
    let previous = find_previous(text, index);
    previous.is_none_or(|symbol| matches!(symbol, ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')'))
}

pub(crate) fn is_separator(text: &[char], index: usize) -> bool {
    let previous = find_previous(text, index);
    match text.get(index) {
        Some(';') => true,
        Some('|') => previous != Some('>'),
        Some('&') => {
            let follows_redirection = matches!(previous, Some('<' | '>'));
            !follows_redirection && text.get(index + 1) != Some(&'>')
        }
        _ => false,
    }
}
