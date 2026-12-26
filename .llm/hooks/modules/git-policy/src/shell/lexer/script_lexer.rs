use crate::shell::model::{
    CommandSeparator, Heredoc, HeredocBody, LexError, LexedScript, ScanStep,
};
use crate::shell::util::find_heredoc;
use crate::util::StrExt;

pub(crate) struct ScriptLexer<'text> {
    symbols: &'text [char],
    nesting: usize,
    pieces: Vec<String>,
    separators: Vec<CommandSeparator>,
    pending_separator: Option<CommandSeparator>,
    has_grouping: bool,
    bodies: Vec<HeredocBody>,
    current: String,
    heredocs: Vec<Heredoc>,
    quote: Option<char>,
    depth: usize,
}

impl<'text> ScriptLexer<'text> {
    fn new(symbols: &'text [char], nesting: usize) -> Self {
        Self {
            symbols,
            nesting,
            pieces: Vec::new(),
            separators: Vec::new(),
            pending_separator: None,
            has_grouping: false,
            bodies: Vec::new(),
            current: String::new(),
            heredocs: Vec::new(),
            quote: None,
            depth: 0,
        }
    }

    fn has_at(&self, index: usize, pattern: &str) -> bool {
        let mut rest = self.symbols.iter().skip(index);
        pattern
            .chars()
            .all(|expected| rest.next() == Some(&expected))
    }

    fn find_from(&self, start: usize, wanted: char) -> Option<usize> {
        let rest = self.symbols.get(start..)?;
        let offset = rest.iter().position(|symbol| *symbol == wanted)?;
        Some(start + offset)
    }

    fn append_pair(&mut self, index: usize) {
        let pair = self.symbols.iter().skip(index).take(2);
        self.current.extend(pair);
    }

    fn flush(&mut self) {
        let piece = self.current.strip_spaces();
        if !piece.is_empty() {
            if !self.pieces.is_empty() {
                let separator = self
                    .pending_separator
                    .take()
                    .unwrap_or(CommandSeparator::Other);
                self.separators.push(separator);
            }
            self.pieces.push(piece.to_owned());
        }
        self.current.clear();
    }

    fn record_separator(&mut self, separator: CommandSeparator) {
        if self.pieces.is_empty() {
            return;
        }
        let next = match (separator, self.pending_separator) {
            (CommandSeparator::And, None) => CommandSeparator::And,
            (CommandSeparator::Newline, None | Some(CommandSeparator::Newline)) => {
                CommandSeparator::Newline
            }
            _ => CommandSeparator::Other,
        };
        self.pending_separator = Some(next);
    }

    fn create_child(&self, symbols: &'text [char]) -> Result<ScriptLexer<'text>, LexError> {
        if self.nesting >= Self::NESTING_LIMIT {
            return Err(LexError::NestedTooDeep);
        }
        Ok(ScriptLexer::new(symbols, self.nesting + 1))
    }

    fn absorb(&mut self, child: ScriptLexer<'text>) {
        self.has_grouping = true;
        self.pieces.extend(child.pieces);
        self.bodies.extend(child.bodies);
    }

    fn take_backticks(&mut self, index: usize) -> Result<usize, LexError> {
        let end = self.find_from(index + 1, '`').unwrap_or(self.symbols.len());
        let inner = self.symbols.get(index + 1..end).unwrap_or_default();
        let mut child = self.create_child(inner)?;
        child.scan(0, false)?;
        self.absorb(child);
        self.current.push_str("`...`");
        Ok(end + 1)
    }

    fn take_substitution(&mut self, index: usize) -> Result<usize, LexError> {
        let mut child = self.create_child(self.symbols)?;
        let end = child.scan(index + 2, true)?;
        self.absorb(child);
        self.current.push_str("$(...)");
        Ok(end)
    }

    fn take_quoted(&mut self, index: usize, quote: char) -> usize {
        let symbol = self.symbols[index];
        let is_escape = quote == '"' && symbol == '\\' && index + 1 < self.symbols.len();
        if is_escape {
            self.append_pair(index);
            return index + 2;
        }
        self.current.push(symbol);
        if symbol == quote {
            self.quote = None;
        }
        index + 1
    }

    fn take_line(&self, index: usize) -> String {
        let rest = self.symbols.iter().skip(index);
        rest.take_while(|symbol| **symbol != '\n').collect()
    }

    fn take_bodies(&mut self, start: usize) -> usize {
        let mut index = start;
        for heredoc in std::mem::take(&mut self.heredocs) {
            let mut body = Vec::new();
            while index < self.symbols.len() {
                let line = self.take_line(index);
                let length = line.chars().count();
                index = self.symbols.len().min(index + length + 1);
                let compared = if heredoc.strips_tabs {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if compared == heredoc.word {
                    break;
                }
                body.push(line);
            }
            self.bodies.push(HeredocBody {
                text: body.join("\n"),
                is_quoted: heredoc.is_quoted,
            });
        }
        index
    }

    fn is_comment_start(&self, index: usize) -> bool {
        index == 0 || " \t\n;&|()".contains(self.symbols[index - 1])
    }

    fn is_redirection_part(&self, index: usize) -> bool {
        let symbol = self.symbols[index];
        let previous = index.checked_sub(1).map(|before| self.symbols[before]);
        match symbol {
            '&' => matches!(previous, Some('<' | '>')) || self.has_at(index, "&>"),
            '|' => previous == Some('>'),
            _ => false,
        }
    }

    fn take_separator(&mut self, index: usize, is_nested: bool) -> ScanStep {
        let symbol = self.symbols[index];
        if symbol == '\n' {
            self.flush();
            self.record_separator(CommandSeparator::Newline);
            return ScanStep::Next(self.take_bodies(index + 1));
        }
        if symbol == ')' {
            self.has_grouping = true;
            self.flush();
            self.record_separator(CommandSeparator::Other);
            if self.depth == 0 && is_nested {
                return ScanStep::Closed(index + 1);
            }
            self.depth = self.depth.saturating_sub(1);
            return ScanStep::Next(index + 1);
        }
        if symbol == '(' {
            self.has_grouping = true;
            self.flush();
            self.record_separator(CommandSeparator::Other);
            self.depth += 1;
            return ScanStep::Next(index + 1);
        }
        if self.has_at(index, "&&") && !self.is_redirection_part(index) {
            self.flush();
            self.record_separator(CommandSeparator::And);
            return ScanStep::Next(index + 2);
        }
        if matches!(symbol, ';' | '&' | '|') && !self.is_redirection_part(index) {
            self.flush();
            self.record_separator(CommandSeparator::Other);
            return ScanStep::Next(index + 1);
        }
        self.current.push(symbol);
        ScanStep::Next(index + 1)
    }

    fn take_unquoted(&mut self, index: usize, is_nested: bool) -> ScanStep {
        let symbol = self.symbols[index];
        if symbol == '\\' && index + 1 < self.symbols.len() {
            if self.symbols[index + 1] != '\n' {
                self.append_pair(index);
            }
            return ScanStep::Next(index + 2);
        }
        if matches!(symbol, '\'' | '"') {
            self.quote = Some(symbol);
            self.current.push(symbol);
            return ScanStep::Next(index + 1);
        }
        if symbol == '#' && self.is_comment_start(index) {
            let end = self.find_from(index, '\n').unwrap_or(self.symbols.len());
            return ScanStep::Next(end);
        }
        let is_heredoc = self.has_at(index, "<<") && !self.has_at(index, "<<<");
        if is_heredoc && let Some(found) = find_heredoc(self.symbols, index) {
            let matched = self.symbols.iter().take(found.end).skip(index);
            self.current.extend(matched);
            self.heredocs.push(found.heredoc);
            return ScanStep::Next(found.end);
        }
        self.take_separator(index, is_nested)
    }

    fn scan(&mut self, start: usize, is_nested: bool) -> Result<usize, LexError> {
        let mut index = start;
        while index < self.symbols.len() {
            let symbol = self.symbols[index];
            let is_expanding = self.quote != Some('\'');
            let is_substitution = self.has_at(index, "$(") && !self.has_at(index, "$((");
            if is_expanding && is_substitution {
                index = self.take_substitution(index)?;
                continue;
            }
            if is_expanding && symbol == '`' {
                index = self.take_backticks(index)?;
                continue;
            }
            if let Some(quote) = self.quote {
                index = self.take_quoted(index, quote);
                continue;
            }
            match self.take_unquoted(index, is_nested) {
                ScanStep::Next(next) => index = next,
                ScanStep::Closed(end) => return Ok(end),
            }
        }
        self.flush();
        Ok(self.symbols.len())
    }

    pub(crate) fn lex(text: &str) -> Result<LexedScript, LexError> {
        let symbols: Vec<char> = text.chars().collect();
        let mut lexer = ScriptLexer::new(&symbols, 0);
        lexer.scan(0, false)?;
        match lexer.pending_separator {
            Some(trailing @ (CommandSeparator::And | CommandSeparator::Other)) => {
                lexer.separators.push(trailing);
            }
            Some(CommandSeparator::Newline) | None => {}
        }
        Ok(LexedScript {
            pieces: lexer.pieces,
            separators: lexer.separators,
            has_grouping: lexer.has_grouping,
            bodies: lexer.bodies,
        })
    }

    const NESTING_LIMIT: usize = 995;
}
