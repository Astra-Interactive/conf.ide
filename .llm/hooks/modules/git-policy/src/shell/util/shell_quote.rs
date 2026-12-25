pub(crate) fn quote_words(words: &[String]) -> String {
    let is_safe = |symbol: char| symbol.is_ascii_alphanumeric() || "_@%+=:,./-".contains(symbol);
    let quoted: Vec<String> = words
        .iter()
        .map(|word| {
            if word.is_empty() {
                return "''".to_owned();
            }
            if word.chars().all(is_safe) {
                return word.clone();
            }
            format!("'{}'", word.replace('\'', "'\"'\"'"))
        })
        .collect();
    quoted.join(" ")
}
