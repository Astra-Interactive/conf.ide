pub(crate) fn is_assignment(word: &str) -> bool {
    let Some((name, _)) = word.split_once('=') else {
        return false;
    };
    let is_name_start = |symbol: char| symbol.is_ascii_alphabetic() || symbol == '_';
    let is_name_part = |symbol: char| symbol.is_ascii_alphanumeric() || symbol == '_';
    name.starts_with(is_name_start) && name.chars().all(is_name_part)
}
