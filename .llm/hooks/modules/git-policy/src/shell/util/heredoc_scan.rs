use crate::shell::model::{Heredoc, HeredocMatch};

fn is_word_symbol(symbol: char) -> bool {
    symbol.is_ascii_alphanumeric() || "_.-".contains(symbol)
}

fn find_delimiter(symbols: &[char], operator: usize, strips_tabs: bool) -> Option<HeredocMatch> {
    let mut index = operator + if strips_tabs { 3 } else { 2 };
    while matches!(symbols.get(index), Some(' ' | '\t')) {
        index += 1;
    }
    let quote = symbols
        .get(index)
        .copied()
        .filter(|symbol| matches!(symbol, '\'' | '"'));
    if quote.is_some() {
        index += 1;
    }
    let has_backslash = symbols.get(index) == Some(&'\\');
    if has_backslash {
        index += 1;
    }
    let rest = symbols.get(index..)?.iter();
    let word: String = rest.take_while(|symbol| is_word_symbol(**symbol)).collect();
    if word.is_empty() {
        return None;
    }
    index += word.chars().count();
    if let Some(quote) = quote {
        if symbols.get(index) != Some(&quote) {
            return None;
        }
        index += 1;
    }
    Some(HeredocMatch {
        heredoc: Heredoc {
            word,
            strips_tabs,
            is_quoted: quote.is_some() || has_backslash,
        },
        end: index,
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
