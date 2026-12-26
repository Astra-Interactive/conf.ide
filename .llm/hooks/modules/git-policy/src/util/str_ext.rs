use crate::util::CharExt;

pub(crate) trait StrExt {
    fn strip_spaces(&self) -> &str;
    fn split_spaces(&self) -> Vec<&str>;
    fn split_python_lines(&self) -> Vec<&str>;
    fn has_short_letter(&self, letter: char) -> bool;
}

impl StrExt for str {
    fn strip_spaces(&self) -> &str {
        self.trim_matches(CharExt::is_python_space)
    }

    fn split_spaces(&self) -> Vec<&str> {
        self.split(CharExt::is_python_space)
            .filter(|word| !word.is_empty())
            .collect()
    }

    fn split_python_lines(&self) -> Vec<&str> {
        let breaks = [
            '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}',
            '\u{2029}',
        ];
        self.split(breaks).filter(|line| !line.is_empty()).collect()
    }

    fn has_short_letter(&self, letter: char) -> bool {
        self.strip_prefix('-').is_some_and(|letters| {
            letters.contains(letter) && letters.chars().all(|symbol| symbol.is_ascii_alphabetic())
        })
    }
}
