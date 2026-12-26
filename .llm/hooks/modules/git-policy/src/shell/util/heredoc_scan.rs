use crate::shell::model::{Heredoc, HeredocMatch};

fn is_word_symbol(symbol: char) -> bool {
    symbol.is_ascii_alphanumeric() || "_.-".contains(symbol)
}

fn skip_horizontal_whitespace(symbols: &[char], mut index: usize) -> usize {
    while matches!(symbols.get(index), Some(' ' | '\t')) {
        index += 1;
    }
    index
}

fn find_closing_quote(symbols: &[char], index: usize, quote: Option<char>) -> Option<usize> {
    match quote {
        Some(closing) if symbols.get(index) == Some(&closing) => Some(index + 1),
        Some(_) => None,
        None => Some(index),
    }
}

fn find_delimiter(symbols: &[char], operator: usize, strips_tabs: bool) -> Option<HeredocMatch> {
    let operator_width = if strips_tabs { 3 } else { 2 };
    let mut index = skip_horizontal_whitespace(symbols, operator + operator_width);
    let quote = symbols
        .get(index)
        .copied()
        .filter(|symbol| matches!(symbol, '\'' | '"'));
    index += usize::from(quote.is_some());
    let has_backslash = symbols.get(index) == Some(&'\\');
    index += usize::from(has_backslash);
    let rest = symbols.get(index..)?.iter();
    let word: String = rest.take_while(|symbol| is_word_symbol(**symbol)).collect();
    if word.is_empty() {
        return None;
    }
    let end = find_closing_quote(symbols, index + word.chars().count(), quote)?;
    Some(HeredocMatch {
        heredoc: Heredoc {
            word,
            strips_tabs,
            is_quoted: quote.is_some() || has_backslash,
        },
        end,
    })
}

pub(crate) fn find_heredoc(symbols: &[char], start: usize) -> Option<HeredocMatch> {
    if symbols.get(start..start + 2) != Some(&['<', '<']) {
        return None;
    }
    let has_dash = symbols.get(start + 2) == Some(&'-');
    let dashed = has_dash
        .then(|| find_delimiter(symbols, start, true))
        .flatten();
    dashed.or_else(|| find_delimiter(symbols, start, false))
}
