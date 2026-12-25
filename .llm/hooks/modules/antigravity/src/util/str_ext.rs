pub(crate) trait StrExt {
    fn normalize_newlines(&self) -> String;
    fn split_unicode_lines(&self) -> impl DoubleEndedIterator<Item = &str>;
    fn trim_unicode(&self) -> &str;
}

impl StrExt for str {
    fn normalize_newlines(&self) -> String {
        self.replace("\r\n", "\n").replace('\r', "\n")
    }

    fn split_unicode_lines(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.split([
            '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}',
            '\u{2029}',
        ])
    }

    fn trim_unicode(&self) -> &str {
        self.trim_matches(|symbol: char| {
            symbol.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&symbol)
        })
    }
}
