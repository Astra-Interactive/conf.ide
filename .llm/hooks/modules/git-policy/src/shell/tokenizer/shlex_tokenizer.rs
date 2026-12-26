use crate::shell::model::ShlexError;

pub(crate) struct ShlexTokenizer {
    words: Vec<String>,
    word: String,
    is_quoted: bool,
    quote: Option<char>,
    is_escaped: bool,
}

impl ShlexTokenizer {
    fn new() -> Self {
        Self {
            words: Vec::new(),
            word: String::new(),
            is_quoted: false,
            quote: None,
            is_escaped: false,
        }
    }

    fn finish_word(&mut self) {
        if !self.word.is_empty() || self.is_quoted {
            self.words.push(std::mem::take(&mut self.word));
        }
        self.is_quoted = false;
    }

    fn advance_unquoted(&mut self, symbol: char) {
        match symbol {
            ' ' | '\t' | '\r' | '\n' => self.finish_word(),
            '\\' => self.is_escaped = true,
            '\'' | '"' => self.quote = Some(symbol),
            _ => self.word.push(symbol),
        }
    }

    fn advance_quoted(&mut self, symbol: char, quote: char) {
        self.is_quoted = true;
        if symbol == quote {
            self.quote = None;
        } else if symbol == '\\' && quote == '"' {
            self.is_escaped = true;
        } else {
            self.word.push(symbol);
        }
    }

    fn advance_escaped(&mut self, symbol: char) {
        let is_kept_backslash = self
            .quote
            .is_some_and(|quote| symbol != '\\' && symbol != quote);
        if is_kept_backslash {
            self.word.push('\\');
        }
        self.word.push(symbol);
        self.is_escaped = false;
    }

    pub(crate) fn split(text: &str) -> Result<Vec<String>, ShlexError> {
        let mut tokenizer = Self::new();
        for symbol in text.chars() {
            if tokenizer.is_escaped {
                tokenizer.advance_escaped(symbol);
            } else if let Some(quote) = tokenizer.quote {
                tokenizer.advance_quoted(symbol, quote);
            } else {
                tokenizer.advance_unquoted(symbol);
            }
        }
        if tokenizer.is_escaped {
            return Err(ShlexError::NoEscapedCharacter);
        }
        if tokenizer.quote.is_some() {
            return Err(ShlexError::NoClosingQuotation);
        }
        tokenizer.finish_word();
        Ok(tokenizer.words)
    }
}
