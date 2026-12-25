use crate::model::{QuoteState, ShellPart, ShellWord};
use crate::util::{find_parameter_length, is_null_redirection, is_shell_space};

pub(crate) struct CommandScanner {
    characters: Vec<char>,
    index: usize,
    part_start: usize,
    quote: QuoteState,
    word_value: String,
    expands_parameter: bool,
    has_glob: bool,
    is_quoted: bool,
    is_in_word: bool,
    words: Vec<ShellWord>,
    parts: Vec<ShellPart>,
}

impl CommandScanner {
    pub(crate) fn new(command: &str) -> Self {
        Self {
            characters: command.chars().collect(),
            index: 0,
            part_start: 0,
            quote: QuoteState::Unquoted,
            word_value: String::new(),
            expands_parameter: false,
            has_glob: false,
            is_quoted: false,
            is_in_word: false,
            words: Vec::new(),
            parts: Vec::new(),
        }
    }

    fn append(&mut self, symbol: char) {
        self.word_value.push(symbol);
        self.is_in_word = true;
    }

    fn open_quote(&mut self, quote: QuoteState, step: usize) -> usize {
        self.quote = quote;
        self.is_quoted = true;
        self.is_in_word = true;
        step
    }

    fn end_word(&mut self) {
        if self.is_in_word {
            self.words.push(ShellWord {
                value: std::mem::take(&mut self.word_value),
                expands_parameter: self.expands_parameter,
                has_glob: self.has_glob,
                is_quoted: self.is_quoted,
            });
        }
        self.word_value.clear();
        self.expands_parameter = false;
        self.has_glob = false;
        self.is_quoted = false;
        self.is_in_word = false;
    }

    fn end_part(&mut self, is_followed_by_and: bool) {
        self.end_word();
        let end = self.index.min(self.characters.len());
        let raw = self
            .characters
            .get(self.part_start..end)
            .unwrap_or_default();
        let text = raw
            .iter()
            .copied()
            .skip_while(|symbol| is_shell_space(*symbol))
            .collect();
        self.parts.push(ShellPart {
            text,
            words: std::mem::take(&mut self.words),
            is_followed_by_and,
        });
    }

    fn read_separator(&mut self, step: usize, is_followed_by_and: bool) -> usize {
        self.end_part(is_followed_by_and);
        self.part_start = self.index + step;
        step
    }

    fn can_append_hash(&self) -> bool {
        let previous_index = self.index.checked_sub(1);
        let previous = previous_index.and_then(|index| self.characters.get(index));
        let starts_comment = previous.is_some_and(|symbol| {
            is_shell_space(*symbol) || matches!(symbol, ';' | '|' | '&' | '<' | '>')
        });
        self.is_in_word && !starts_comment
    }

    fn read_escape(&mut self, next: Option<char>) -> usize {
        if next != Some('\n') {
            self.word_value.extend(next);
            self.is_quoted = true;
            self.is_in_word = true;
        }
        2
    }

    fn read_dollar(&mut self, next: Option<char>) -> usize {
        self.is_in_word = true;
        let rest = self.characters.get(self.index..).unwrap_or_default();
        if let Some(length) = find_parameter_length(rest) {
            self.expands_parameter = true;
            return length;
        }
        match next {
            None | Some(';' | '|' | '&' | '"') => self.word_value.push('$'),
            Some(space) if is_shell_space(space) => self.word_value.push('$'),
            Some('0'..='9' | '@' | '*' | '#' | '?' | '$' | '!' | '-') => {
                self.expands_parameter = true;
                return 2;
            }
            Some(_) => {
                self.expands_parameter = true;
                self.word_value.push('$');
            }
        }
        1
    }

    fn read_redirection(&mut self, next: Option<char>) -> Option<usize> {
        let is_plain_word = !self.expands_parameter && !self.has_glob && !self.is_quoted;
        let rest = self.characters.get(self.index..).unwrap_or_default();
        let is_discarded = is_plain_word && self.word_value == "2" && is_null_redirection(rest);
        let step = if is_discarded {
            10
        } else {
            let descriptor = self.characters.get(self.index + 2);
            if next != Some('&') || !matches!(descriptor, Some('1' | '2')) {
                return None;
            }
            3
        };
        let has_only_digits = self.word_value.bytes().all(|byte| byte.is_ascii_digit());
        if is_plain_word && has_only_digits && !self.word_value.is_empty() {
            self.is_in_word = false;
        }
        self.end_word();
        Some(step)
    }

    fn read_unquoted(&mut self, symbol: char, next: Option<char>) -> Option<usize> {
        let step = match symbol {
            ' ' | '\t' => {
                self.end_word();
                1
            }
            '\n' | ';' => self.read_separator(1, false),
            '|' => self.read_separator(if next == Some('|') { 2 } else { 1 }, false),
            '&' if next == Some('&') => self.read_separator(2, true),
            '>' => self.read_redirection(next)?,
            '<' => {
                self.end_word();
                1
            }
            '&' | '(' | ')' | '{' | '}' => return None,
            '#' => {
                if !self.can_append_hash() {
                    return None;
                }
                self.append(symbol);
                1
            }
            '\'' => self.open_quote(QuoteState::Single, 1),
            '"' => self.open_quote(QuoteState::Double, 1),
            '\\' => self.read_escape(next),
            '$' => match next {
                Some('\'') => self.open_quote(QuoteState::AnsiC, 2),
                Some('"') => self.open_quote(QuoteState::Double, 2),
                _ => self.read_dollar(next),
            },
            '*' | '?' | '[' => {
                self.has_glob = true;
                self.append(symbol);
                1
            }
            '^' => {
                self.has_glob |= !self.is_in_word;
                self.append(symbol);
                1
            }
            _ => {
                self.append(symbol);
                1
            }
        };
        Some(step)
    }

    fn read_single(&mut self, symbol: char) -> usize {
        if symbol == '\'' {
            self.quote = QuoteState::Unquoted;
        } else {
            self.word_value.push(symbol);
        }
        1
    }

    fn read_ansi_c(&mut self, symbol: char, next: Option<char>) -> usize {
        if symbol == '\\' {
            self.word_value.push(symbol);
            self.word_value.extend(next);
            self.expands_parameter = true;
            return 2;
        }
        self.read_single(symbol)
    }

    fn read_double(&mut self, symbol: char, next: Option<char>) -> usize {
        match (symbol, next) {
            ('\\', Some(escaped @ ('$' | '`' | '"' | '\\'))) => {
                self.word_value.push(escaped);
                2
            }
            ('\\', Some('\n')) => 2,
            ('"', _) => {
                self.quote = QuoteState::Unquoted;
                1
            }
            ('$', _) => self.read_dollar(next),
            _ => {
                self.word_value.push(symbol);
                1
            }
        }
    }

    pub(crate) fn scan(mut self) -> Option<Vec<ShellPart>> {
        while let Some(symbol) = self.characters.get(self.index).copied() {
            let next = self.characters.get(self.index + 1).copied();
            let step = match self.quote {
                QuoteState::Unquoted => self.read_unquoted(symbol, next)?,
                QuoteState::Single => self.read_single(symbol),
                QuoteState::AnsiC => self.read_ansi_c(symbol, next),
                QuoteState::Double => self.read_double(symbol, next),
            };
            self.index += step;
        }
        if self.quote != QuoteState::Unquoted {
            return None;
        }
        self.end_part(false);
        Some(self.parts)
    }
}
