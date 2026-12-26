use crate::model::WordList;
use crate::util::{is_decimal_digit, is_python_space};
use std::str::Chars;

const REDIRECTION_OPERATORS: [&str; 5] = [">>", ">", "<", "&>>", "&>"];

fn read_single_quoted(symbols: &mut Chars<'_>, word: &mut String) -> Option<()> {
    loop {
        match symbols.next()? {
            '\'' => return Some(()),
            symbol => word.push(symbol),
        }
    }
}

fn read_double_quoted(symbols: &mut Chars<'_>, word: &mut String) -> Option<()> {
    loop {
        match symbols.next()? {
            '"' => return Some(()),
            '\\' => {
                let escaped = symbols.next()?;
                if escaped != '"' && escaped != '\\' {
                    word.push('\\');
                }
                word.push(escaped);
            }
            symbol => word.push(symbol),
        }
    }
}

fn split_quoted_words(text: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut symbols = text.chars();
    while let Some(symbol) = symbols.next() {
        match symbol {
            ' ' | '\t' | '\r' | '\n' => words.extend(word.take()),
            '\\' => {
                let escaped = symbols.next()?;
                word.get_or_insert_default().push(escaped);
            }
            '\'' => read_single_quoted(&mut symbols, word.get_or_insert_default())?,
            '"' => read_double_quoted(&mut symbols, word.get_or_insert_default())?,
            _ => word.get_or_insert_default().push(symbol),
        }
    }
    words.extend(word);
    Some(words)
}

fn split_spaced_words(text: &str) -> Vec<String> {
    text.split(is_python_space)
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn find_redirection_target(word: &str) -> Option<&str> {
    let operator = word.trim_start_matches(is_decimal_digit);
    let rest = REDIRECTION_OPERATORS
        .iter()
        .find_map(|redirection| operator.strip_prefix(redirection))?;
    let target = rest.strip_suffix('\n').unwrap_or(rest);
    (!target.contains('\n')).then_some(target)
}

pub(crate) fn split_words(text: &str) -> WordList {
    let quoted = split_quoted_words(text);
    let mut all = quoted
        .unwrap_or_else(|| split_spaced_words(text))
        .into_iter()
        .peekable();
    let mut words = Vec::new();
    let mut here_strings = Vec::new();
    let mut is_skipped = false;
    while let Some(word) = all.next() {
        if is_skipped {
            is_skipped = false;
        } else if let Some(attached) = word.strip_prefix("<<<") {
            is_skipped = attached.is_empty();
            let next = all.peek().filter(|_| is_skipped);
            here_strings.push(next.map_or_else(|| attached.to_owned(), String::clone));
        } else if let Some(delimiter) = word.strip_prefix("<<") {
            is_skipped = delimiter.trim_matches(['-', '\'', '"', '\\']).is_empty();
        } else if let Some(target) = find_redirection_target(&word) {
            is_skipped = target.is_empty();
        } else {
            words.push(word);
        }
    }
    WordList {
        words,
        here_strings,
    }
}
