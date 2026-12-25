const SUBSTITUTIONS: [&str; 5] = ["$(", "`", "<(", ">(", "=("];
const HARMLESS_REDIRECTIONS: [&str; 3] = ["2>&1", ">&2", "2>/dev/null"];
const NULL_REDIRECTION: &str = ">/dev/null";

pub(crate) fn is_shell_space(symbol: char) -> bool {
    symbol.is_whitespace() && symbol != '\u{85}'
}

fn is_word_end(symbol: Option<char>) -> bool {
    symbol.is_none_or(|next| is_shell_space(next) || matches!(next, ';' | '|' | '&'))
}

pub(crate) fn is_null_redirection(rest: &[char]) -> bool {
    let target_length = NULL_REDIRECTION.len();
    let target = rest.iter().take(target_length).copied();
    target.eq(NULL_REDIRECTION.chars()) && is_word_end(rest.get(target_length).copied())
}

pub(crate) fn find_parameter_length(rest: &[char]) -> Option<usize> {
    if rest.first() != Some(&'$') {
        return None;
    }
    let is_braced = rest.get(1) == Some(&'{');
    let name_start = if is_braced { 2 } else { 1 };
    let first = rest.get(name_start)?;
    if !first.is_ascii_alphabetic() && *first != '_' {
        return None;
    }
    let tail = rest.iter().skip(name_start);
    let name_length = tail
        .take_while(|symbol| symbol.is_ascii_alphanumeric() || **symbol == '_')
        .count();
    let name_end = name_start + name_length;
    if !is_braced {
        return Some(name_end);
    }
    (rest.get(name_end) == Some(&'}')).then_some(name_end + 1)
}

fn find_harmless_length(rest: &str) -> Option<usize> {
    let redirection = HARMLESS_REDIRECTIONS
        .iter()
        .find(|redirection| rest.starts_with(**redirection))?;
    let next = rest.get(redirection.len()..)?.chars().next();
    is_word_end(next).then_some(redirection.len())
}

fn strip_harmless_redirections(line: &str) -> String {
    let mut stripped = String::new();
    let mut symbols = line.chars();
    loop {
        if let Some(length) = find_harmless_length(symbols.as_str()) {
            symbols.by_ref().take(length).for_each(drop);
        }
        let Some(symbol) = symbols.next() else {
            return stripped;
        };
        stripped.push(symbol);
    }
}

fn has_braced_expansion(command: &str) -> bool {
    let characters: Vec<char> = command.chars().collect();
    let mut remaining = String::new();
    let mut index = 0;
    while let Some(symbol) = characters.get(index) {
        let rest = characters.get(index..).unwrap_or_default();
        let braced = find_parameter_length(rest).filter(|_| rest.get(1) == Some(&'{'));
        match braced {
            Some(length) => index += length,
            None => {
                remaining.push(*symbol);
                index += 1;
            }
        }
    }
    remaining.contains("${")
}

pub(crate) fn has_forbidden_syntax(command: &str) -> bool {
    let has_substitution = SUBSTITUTIONS
        .iter()
        .any(|opening| command.contains(opening));
    if has_substitution {
        return true;
    }
    let lines: Vec<String> = command
        .split('\n')
        .map(strip_harmless_redirections)
        .collect();
    let stripped = lines.join("\n");
    let writes_file = stripped.contains('>') || stripped.contains("tee ");
    let runs_in_background = stripped.replace("&&", "").contains('&');
    let has_here_document = command.replace("<<<", "").contains("<<");
    writes_file || runs_in_background || has_here_document || has_braced_expansion(command)
}
