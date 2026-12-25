use crate::util::CharExt;

pub(crate) fn has_push_or_merge(text: &str) -> bool {
    ["push", "merge", "send-pack", "http-push"]
        .iter()
        .any(|word| {
            text.match_indices(word).any(|(start, found)| {
                let before = text[..start].chars().next_back();
                let after = text[start + found.len()..].chars().next();
                !before.is_some_and(CharExt::is_python_word)
                    && !after.is_some_and(CharExt::is_python_word)
            })
        })
}
