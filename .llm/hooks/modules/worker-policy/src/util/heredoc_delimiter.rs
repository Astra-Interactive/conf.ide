use crate::model::HeredocOpening;

fn is_word_symbol(symbol: &char) -> bool {
    symbol.is_ascii_alphanumeric() || matches!(symbol, '_' | '.' | '-')
}

fn read_delimiter(rest: &[char], start: usize, strips_tabs: bool) -> Option<HeredocOpening> {
    let blanks = rest.iter().skip(start);
    let mut index = start
        + blanks
            .take_while(|symbol| matches!(symbol, ' ' | '\t'))
            .count();
    let quote = rest
        .get(index)
        .copied()
        .filter(|symbol| matches!(symbol, '\'' | '"'));
    if quote.is_some() {
        index += 1;
    }
    if rest.get(index) == Some(&'\\') {
        index += 1;
    }
    let symbols = rest.iter().copied().skip(index);
    let word: String = symbols.take_while(is_word_symbol).collect();
    if word.is_empty() {
        return None;
    }
    index += word.len();
    if quote.is_some() {
        if rest.get(index).copied() != quote {
            return None;
        }
        index += 1;
    }
    Some(HeredocOpening {
        word,
        strips_tabs,
        length: index,
    })
}

pub(crate) fn find_heredoc_opening(rest: &[char]) -> Option<HeredocOpening> {
    if !rest.starts_with(&['<', '<']) || rest.get(2) == Some(&'<') {
        return None;
    }
    let has_dash = rest.get(2) == Some(&'-');
    let dashed = has_dash.then(|| read_delimiter(rest, 3, true));
    dashed.flatten().or_else(|| read_delimiter(rest, 2, false))
}
