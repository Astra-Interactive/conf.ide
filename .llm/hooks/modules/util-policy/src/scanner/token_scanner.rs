use crate::model::{SourceLanguage, Token, TokenKind};

pub(crate) struct TokenScanner {
    chars: Vec<char>,
    index: usize,
    line: usize,
    language: SourceLanguage,
    tokens: Vec<Token>,
}

impl TokenScanner {
    pub(crate) fn new(source: &str, language: SourceLanguage) -> Self {
        Self {
            chars: source.chars().collect(),
            index: 0,
            line: 1,
            language,
            tokens: Vec::new(),
        }
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.index + offset).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let symbol = self.chars.get(self.index).copied()?;
        self.index += 1;
        if symbol == '\n' {
            self.line += 1;
        }
        Some(symbol)
    }

    fn push_token(&mut self, kind: TokenKind, start_line: usize) {
        self.tokens.push(Token {
            kind,
            line: start_line,
            end_line: self.line,
        });
    }

    fn skip_line_comment(&mut self) {
        while let Some(symbol) = self.peek(0) {
            if symbol == '\n' {
                break;
            }
            self.advance();
        }
    }

    fn skip_block_comment(&mut self) {
        self.advance();
        self.advance();
        let mut depth: usize = 1;
        while depth > 0 {
            match (self.peek(0), self.peek(1)) {
                (Some('/'), Some('*')) => {
                    self.advance();
                    self.advance();
                    depth += 1;
                }
                (Some('*'), Some('/')) => {
                    self.advance();
                    self.advance();
                    depth -= 1;
                }
                (Some(_), _) => {
                    self.advance();
                }
                (None, _) => break,
            }
        }
    }

    fn is_ident_char(symbol: char) -> bool {
        symbol.is_alphanumeric() || symbol == '_'
    }

    fn is_triple_quote(&self) -> bool {
        let first = self.peek(0) == Some('"');
        let second = self.peek(1) == Some('"');
        let third = self.peek(2) == Some('"');
        first && second && third
    }

    fn skip_kotlin_raw_string(&mut self) {
        let start_line = self.line;
        self.advance();
        self.advance();
        self.advance();
        while self.index < self.chars.len() {
            if self.is_triple_quote() {
                while self.peek(0) == Some('"') {
                    self.advance();
                }
                break;
            }
            self.advance();
        }
        self.push_token(TokenKind::Literal, start_line);
    }

    fn step_string_quotes(&mut self, stack: &mut Vec<usize>, symbol: char) {
        let is_template_start = self.language == SourceLanguage::Kotlin && symbol == '$';
        if symbol == '\\' {
            self.advance();
            self.advance();
        } else if is_template_start && self.peek(1) == Some('{') {
            self.advance();
            self.advance();
            stack.push(1);
        } else {
            self.advance();
            if symbol == '"' {
                stack.pop();
            }
        }
    }

    fn skip_char_literal_body(&mut self) {
        while let Some(symbol) = self.peek(0) {
            if symbol == '\\' {
                self.advance();
                self.advance();
                continue;
            }
            self.advance();
            if symbol == '\'' || symbol == '\n' {
                break;
            }
        }
    }

    fn step_string_template(&mut self, stack: &mut Vec<usize>, symbol: char) {
        self.advance();
        match symbol {
            '{' => {
                if let Some(depth) = stack.last_mut() {
                    *depth += 1;
                }
            }
            '}' => {
                let is_closed = stack.last_mut().is_some_and(|depth| {
                    *depth -= 1;
                    *depth == 0
                });
                if is_closed {
                    stack.pop();
                }
            }
            '"' => stack.push(0),
            '\'' => self.skip_char_literal_body(),
            _ => {}
        }
    }

    fn read_quoted_string(&mut self) {
        let start_line = self.line;
        self.advance();
        let mut stack: Vec<usize> = vec![0];
        while let Some(&top) = stack.last() {
            let Some(symbol) = self.peek(0) else {
                break;
            };
            if top == 0 {
                self.step_string_quotes(&mut stack, symbol);
            } else {
                self.step_string_template(&mut stack, symbol);
            }
        }
        self.push_token(TokenKind::Literal, start_line);
    }

    fn has_hashes(&self, count: usize) -> bool {
        (0..count).all(|offset| self.peek(offset) == Some('#'))
    }

    fn try_read_rust_raw_string(&mut self) -> bool {
        let prefix_len = match (self.peek(0), self.peek(1)) {
            (Some('r'), _) => 1,
            (Some('b' | 'c'), Some('r')) => 2,
            _ => return false,
        };
        let mut hashes = 0;
        while self.peek(prefix_len + hashes) == Some('#') {
            hashes += 1;
        }
        if self.peek(prefix_len + hashes) != Some('"') {
            return false;
        }
        let start_line = self.line;
        for _ in 0..(prefix_len + hashes + 1) {
            self.advance();
        }
        while let Some(symbol) = self.advance() {
            if symbol == '"' && self.has_hashes(hashes) {
                for _ in 0..hashes {
                    self.advance();
                }
                break;
            }
        }
        self.push_token(TokenKind::Literal, start_line);
        true
    }

    fn read_single_quote(&mut self) {
        let start_line = self.line;
        if self.language == SourceLanguage::Rust {
            let is_escape = self.peek(1) == Some('\\');
            let is_plain = self.peek(1).is_some_and(|ch| ch != '\'' && ch != '\n');
            let is_single_char = is_plain && self.peek(2) == Some('\'');
            if !is_escape && !is_single_char {
                self.advance();
                while self.peek(0).is_some_and(Self::is_ident_char) {
                    self.advance();
                }
                self.push_token(TokenKind::Other, start_line);
                return;
            }
        }
        self.advance();
        self.skip_char_literal_body();
        self.push_token(TokenKind::Literal, start_line);
    }

    fn read_backtick_ident(&mut self) {
        let start_line = self.line;
        self.advance();
        let mut name = String::new();
        while let Some(symbol) = self.peek(0) {
            self.advance();
            if symbol == '`' || symbol == '\n' {
                break;
            }
            name.push(symbol);
        }
        self.push_token(TokenKind::Ident(name), start_line);
    }

    fn read_ident_or_prefixed_literal(&mut self) {
        if self.language == SourceLanguage::Rust {
            if self.try_read_rust_raw_string() {
                return;
            }
            if matches!(self.peek(0), Some('b' | 'c')) && self.peek(1) == Some('"') {
                self.advance();
                self.read_quoted_string();
                return;
            }
            if self.peek(0) == Some('b') && self.peek(1) == Some('\'') {
                self.advance();
                self.read_single_quote();
                return;
            }
        }
        let start_line = self.line;
        let mut name = String::new();
        while let Some(symbol) = self.peek(0) {
            if !symbol.is_alphanumeric() && symbol != '_' {
                break;
            }
            name.push(symbol);
            self.advance();
        }
        self.push_token(TokenKind::Ident(name), start_line);
    }

    fn read_number(&mut self) {
        let start_line = self.line;
        while self.peek(0).is_some_and(Self::is_ident_char) {
            self.advance();
        }
        self.push_token(TokenKind::Literal, start_line);
    }

    fn select_two_char_token(first: char, second: Option<char>) -> Option<TokenKind> {
        match (first, second) {
            ('-', Some('>')) => Some(TokenKind::ThinArrow),
            ('=', Some('>')) => Some(TokenKind::FatArrow),
            ('&', Some('&')) => Some(TokenKind::AndAnd),
            ('|', Some('|')) => Some(TokenKind::OrOr),
            ('=', Some('='))
            | ('!', Some('='))
            | ('<', Some('='))
            | ('>', Some('='))
            | ('?', Some(':' | '.'))
            | (':', Some(':')) => Some(TokenKind::ContinuationOp),
            _ => None,
        }
    }

    fn select_one_char_token(symbol: char) -> TokenKind {
        match symbol {
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            ';' => TokenKind::Semi,
            ',' => TokenKind::Comma,
            '=' => TokenKind::Eq,
            ':' => TokenKind::Colon,
            '.' => TokenKind::Dot,
            '@' => TokenKind::At,
            '?' => TokenKind::Question,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '+' | '-' | '*' | '/' | '%' => TokenKind::ContinuationOp,
            _ => TokenKind::Other,
        }
    }

    fn read_punctuation(&mut self, symbol: char) {
        let start_line = self.line;
        if let Some(kind) = Self::select_two_char_token(symbol, self.peek(1)) {
            self.advance();
            self.advance();
            self.push_token(kind, start_line);
            return;
        }
        self.advance();
        self.push_token(Self::select_one_char_token(symbol), start_line);
    }

    pub(crate) fn scan(mut self) -> Vec<Token> {
        while let Some(symbol) = self.peek(0) {
            if symbol.is_whitespace() {
                self.advance();
            } else if symbol == '/' && self.peek(1) == Some('/') {
                self.skip_line_comment();
            } else if symbol == '/' && self.peek(1) == Some('*') {
                self.skip_block_comment();
            } else if self.language == SourceLanguage::Kotlin && self.is_triple_quote() {
                self.skip_kotlin_raw_string();
            } else if symbol == '"' {
                self.read_quoted_string();
            } else if symbol == '\'' {
                self.read_single_quote();
            } else if self.language == SourceLanguage::Kotlin && symbol == '`' {
                self.read_backtick_ident();
            } else if symbol.is_alphabetic() || symbol == '_' {
                self.read_ident_or_prefixed_literal();
            } else if symbol.is_ascii_digit() {
                self.read_number();
            } else {
                self.read_punctuation(symbol);
            }
        }
        self.tokens
    }
}
