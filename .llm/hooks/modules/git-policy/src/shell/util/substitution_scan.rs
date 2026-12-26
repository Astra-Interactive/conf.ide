pub(crate) fn collect_substitutions(text: &str) -> Vec<String> {
    let symbols: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut index = 0;
    while index < symbols.len() {
        if symbols[index..].starts_with(&['$', '(']) {
            let mut depth = 1_usize;
            let mut end = index + 2;
            while end < symbols.len() && depth > 0 {
                match symbols[end] {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                end += 1;
            }
            let inner = symbols.get(index + 2..end - 1).unwrap_or_default();
            found.push(inner.iter().collect());
            index = end;
        } else if symbols[index] == '`' {
            let rest = &symbols[index + 1..];
            let length = rest.iter().position(|symbol| *symbol == '`');
            let length = length.unwrap_or(rest.len());
            found.push(rest[..length].iter().collect());
            index += length + 2;
        } else {
            index += 1;
        }
    }
    found
}
