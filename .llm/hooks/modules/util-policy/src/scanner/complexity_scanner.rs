use crate::model::{
    BranchTally, FunctionMetrics, FunctionSignature, FunctionSpan, SourceLanguage, Token, TokenKind,
};
use crate::util::is_control_keyword;
use std::collections::BTreeSet;

pub(crate) struct ComplexityScanner {
    tokens: Vec<Token>,
    language: SourceLanguage,
}

impl ComplexityScanner {
    pub(crate) fn new(tokens: Vec<Token>, language: SourceLanguage) -> Self {
        Self { tokens, language }
    }

    fn is_token_kind(&self, index: usize, expected: &TokenKind) -> bool {
        self.tokens.get(index).map(|token| &token.kind) == Some(expected)
    }

    fn find_matching_delimiter(
        &self,
        open: usize,
        limit: usize,
        open_kind: &TokenKind,
        close_kind: &TokenKind,
    ) -> Option<usize> {
        let mut depth: usize = 0;
        let mut index = open;
        while index < limit {
            let kind = &self.tokens[index].kind;
            if kind == open_kind {
                depth += 1;
            } else if kind == close_kind {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(index);
                }
            }
            index += 1;
        }
        None
    }

    fn find_matching_brace(&self, open: usize, limit: usize) -> Option<usize> {
        self.find_matching_delimiter(open, limit, &TokenKind::LBrace, &TokenKind::RBrace)
    }

    fn find_matching_paren(&self, open: usize, limit: usize) -> Option<usize> {
        self.find_matching_delimiter(open, limit, &TokenKind::LParen, &TokenKind::RParen)
    }

    fn skip_angle_brackets(&self, start: usize) -> usize {
        if !self.is_token_kind(start, &TokenKind::Lt) {
            return start;
        }
        let mut depth: usize = 0;
        let mut index = start;
        while let Some(token) = self.tokens.get(index) {
            match token.kind {
                TokenKind::Lt => depth += 1,
                TokenKind::Gt => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return index + 1;
                    }
                }
                TokenKind::LBrace | TokenKind::Semi => return start,
                _ => {}
            }
            index += 1;
        }
        start
    }

    fn has_control_keyword(&self, start: usize, end: usize) -> bool {
        self.tokens[start..end]
            .iter()
            .any(|token| is_control_keyword(&token.kind, self.language))
    }

    fn count_rust_block_statements(&self, start: usize, end: usize) -> usize {
        let mut statement_count = 0;
        let mut has_tokens = false;
        let mut index = start;
        while index < end {
            match self.tokens[index].kind {
                TokenKind::Semi => {
                    if has_tokens {
                        statement_count += 1;
                        has_tokens = false;
                    }
                    index += 1;
                }
                TokenKind::LBrace => {
                    has_tokens = true;
                    index = self
                        .find_matching_delimiter(index, end, &TokenKind::LBrace, &TokenKind::RBrace)
                        .map_or(end, |close| close + 1);
                }
                TokenKind::LParen => {
                    has_tokens = true;
                    index = self
                        .find_matching_delimiter(index, end, &TokenKind::LParen, &TokenKind::RParen)
                        .map_or(end, |close| close + 1);
                }
                TokenKind::LBracket => {
                    has_tokens = true;
                    index = self
                        .find_matching_delimiter(
                            index,
                            end,
                            &TokenKind::LBracket,
                            &TokenKind::RBracket,
                        )
                        .map_or(end, |close| close + 1);
                }
                _ => {
                    has_tokens = true;
                    index += 1;
                }
            }
        }
        statement_count + usize::from(has_tokens)
    }

    fn count_kotlin_block_statements(&self, start: usize, end: usize) -> usize {
        let mut statement_count = 0;
        let mut has_tokens = false;
        let mut last_line = 0;
        let mut index = start;
        while index < end {
            let token = &self.tokens[index];
            if token.kind == TokenKind::Semi {
                if has_tokens {
                    statement_count += 1;
                    has_tokens = false;
                }
                index += 1;
                continue;
            }
            if has_tokens && token.line > last_line {
                let prev = &self.tokens[index - 1].kind;
                let continues = prev.is_kotlin_line_end_continuation()
                    || token.kind.is_kotlin_line_start_continuation();
                if !continues {
                    statement_count += 1;
                }
            }
            has_tokens = true;
            let next_index = match token.kind {
                TokenKind::LBrace => self
                    .find_matching_delimiter(index, end, &TokenKind::LBrace, &TokenKind::RBrace)
                    .map_or(end, |close| close + 1),
                TokenKind::LParen => self
                    .find_matching_delimiter(index, end, &TokenKind::LParen, &TokenKind::RParen)
                    .map_or(end, |close| close + 1),
                TokenKind::LBracket => self
                    .find_matching_delimiter(index, end, &TokenKind::LBracket, &TokenKind::RBracket)
                    .map_or(end, |close| close + 1),
                _ => index + 1,
            };
            last_line = self.tokens[next_index.saturating_sub(1)].end_line;
            index = next_index;
        }
        statement_count + usize::from(has_tokens)
    }

    fn find_at_depth_zero(&self, start: usize, end: usize, target: &TokenKind) -> Option<usize> {
        let mut index = start;
        while index < end {
            let kind = &self.tokens[index].kind;
            if kind == target {
                return Some(index);
            }
            index = match kind {
                TokenKind::LBrace => self
                    .find_matching_delimiter(index, end, &TokenKind::LBrace, &TokenKind::RBrace)
                    .map_or(end, |close| close + 1),
                TokenKind::LParen => self
                    .find_matching_delimiter(index, end, &TokenKind::LParen, &TokenKind::RParen)
                    .map_or(end, |close| close + 1),
                TokenKind::LBracket => self
                    .find_matching_delimiter(index, end, &TokenKind::LBracket, &TokenKind::RBracket)
                    .map_or(end, |close| close + 1),
                _ => index + 1,
            };
        }
        None
    }

    fn find_rust_if_chain_end(&self, if_index: usize, limit: usize) -> Option<usize> {
        let open = self.find_at_depth_zero(if_index + 1, limit, &TokenKind::LBrace)?;
        let mut end = self.find_matching_brace(open, limit)? + 1;
        while end < limit && self.tokens[end].kind.is_ident("else") {
            let next = end + 1;
            if next >= limit {
                break;
            }
            if self.tokens[next].kind.is_ident("if") {
                let branch_open = self.find_at_depth_zero(next + 1, limit, &TokenKind::LBrace)?;
                end = self.find_matching_brace(branch_open, limit)? + 1;
            } else if self.tokens[next].kind == TokenKind::LBrace {
                end = self.find_matching_brace(next, limit)? + 1;
                break;
            } else {
                break;
            }
        }
        Some(end)
    }

    fn find_rust_block_expr_end(&self, start: usize, limit: usize) -> Option<usize> {
        let is_label_head = matches!(self.tokens[start].kind, TokenKind::Other);
        let has_label = is_label_head && self.is_token_kind(start + 1, &TokenKind::Colon);
        let cursor = if has_label && start + 2 < limit {
            start + 2
        } else {
            start
        };
        let end = match &self.tokens[cursor].kind {
            TokenKind::LBrace => self.find_matching_brace(cursor, limit)? + 1,
            TokenKind::Ident(name) if name == "if" => self.find_rust_if_chain_end(cursor, limit)?,
            TokenKind::Ident(name)
                if matches!(name.as_str(), "match" | "loop" | "while" | "for") =>
            {
                let open = self.find_at_depth_zero(cursor + 1, limit, &TokenKind::LBrace)?;
                self.find_matching_brace(open, limit)? + 1
            }
            TokenKind::Ident(name) if matches!(name.as_str(), "unsafe" | "const" | "async") => {
                let next_is_move = self
                    .tokens
                    .get(cursor + 1)
                    .is_some_and(|token| token.kind.is_ident("move"));
                let after = if name == "async" && next_is_move {
                    cursor + 2
                } else {
                    cursor + 1
                };
                if !self.is_token_kind(after, &TokenKind::LBrace) {
                    return None;
                }
                self.find_matching_brace(after, limit)? + 1
            }
            _ => return None,
        };
        let is_continued = self
            .tokens
            .get(end)
            .is_some_and(|token| token.kind.is_rust_block_continuation());
        (!is_continued).then_some(end)
    }

    fn is_rust_block_arm_nontrivial(&self, arm_start: usize, arm_end: usize) -> bool {
        if self.has_control_keyword(arm_start, arm_end) {
            return true;
        }
        let Some(open) = self.find_at_depth_zero(arm_start, arm_end, &TokenKind::LBrace) else {
            return false;
        };
        let close = self
            .find_matching_brace(open, arm_end)
            .unwrap_or(arm_end.saturating_sub(1));
        self.count_rust_block_statements(open + 1, close) > 1
    }

    fn count_rust_match_nontrivial_arms(&self, body_start: usize, body_end: usize) -> usize {
        let mut nontrivial = 0;
        let mut cursor = body_start;
        while let Some(arrow) = self.find_at_depth_zero(cursor, body_end, &TokenKind::FatArrow) {
            let arm_start = arrow + 1;
            if arm_start >= body_end {
                break;
            }
            if let Some(arm_end) = self.find_rust_block_expr_end(arm_start, body_end) {
                if self.is_rust_block_arm_nontrivial(arm_start, arm_end) {
                    nontrivial += 1;
                }
                let is_comma = self.is_token_kind(arm_end, &TokenKind::Comma);
                cursor = if is_comma { arm_end + 1 } else { arm_end };
            } else {
                let arm_end = self
                    .find_at_depth_zero(arm_start, body_end, &TokenKind::Comma)
                    .unwrap_or(body_end);
                if self.has_control_keyword(arm_start, arm_end) {
                    nontrivial += 1;
                }
                cursor = arm_end.saturating_add(1).min(body_end);
            }
        }
        nontrivial
    }

    fn resolve_kotlin_arm_end(&self, arm_start: usize, limit: usize) -> usize {
        let mut index = arm_start;
        while index < limit {
            let token = &self.tokens[index];
            if token.kind == TokenKind::Semi {
                return index;
            }
            if index > arm_start && token.line > self.tokens[index - 1].end_line {
                let prev = &self.tokens[index - 1].kind;
                let continues = prev.is_kotlin_line_end_continuation()
                    || token.kind.is_kotlin_line_start_continuation();
                if !continues {
                    return index;
                }
            }
            index = match token.kind {
                TokenKind::LBrace => self
                    .find_matching_delimiter(index, limit, &TokenKind::LBrace, &TokenKind::RBrace)
                    .map_or(limit, |close| close + 1),
                TokenKind::LParen => self
                    .find_matching_delimiter(index, limit, &TokenKind::LParen, &TokenKind::RParen)
                    .map_or(limit, |close| close + 1),
                TokenKind::LBracket => self
                    .find_matching_delimiter(
                        index,
                        limit,
                        &TokenKind::LBracket,
                        &TokenKind::RBracket,
                    )
                    .map_or(limit, |close| close + 1),
                _ => index + 1,
            };
        }
        limit
    }

    fn collect_kotlin_when_arrows(&self, body_start: usize, body_end: usize) -> Vec<usize> {
        let mut arrows = Vec::new();
        let mut cursor = body_start;
        while let Some(arrow) = self.find_at_depth_zero(cursor, body_end, &TokenKind::ThinArrow) {
            arrows.push(arrow);
            cursor = arrow + 1;
        }
        arrows
    }

    fn count_kotlin_when_nontrivial_arms(&self, body_start: usize, body_end: usize) -> usize {
        let arrows = self.collect_kotlin_when_arrows(body_start, body_end);
        let mut nontrivial = 0;
        for (position, arrow) in arrows.iter().copied().enumerate() {
            let arm_start = arrow + 1;
            if arm_start >= body_end {
                continue;
            }
            if self.tokens[arm_start].kind == TokenKind::LBrace {
                let close = self
                    .find_matching_delimiter(
                        arm_start,
                        body_end,
                        &TokenKind::LBrace,
                        &TokenKind::RBrace,
                    )
                    .unwrap_or(body_end);
                let is_nontrivial = self.has_control_keyword(arm_start + 1, close)
                    || self.count_kotlin_block_statements(arm_start + 1, close) > 1;
                nontrivial += usize::from(is_nontrivial);
                continue;
            }
            let arm_end = match arrows.get(position + 1).copied() {
                Some(next_arrow) => self.resolve_kotlin_arm_end(arm_start, next_arrow),
                None => body_end,
            };
            if self.has_control_keyword(arm_start, arm_end) {
                nontrivial += 1;
            }
        }
        nontrivial
    }

    fn find_switch_body_open(&self, keyword_index: usize, limit: usize) -> Option<usize> {
        match self.language {
            SourceLanguage::Kotlin => {
                let next = keyword_index + 1;
                let after_subject = if self.is_token_kind(next, &TokenKind::LParen) {
                    self.find_matching_paren(next, limit)? + 1
                } else {
                    next
                };
                self.is_token_kind(after_subject, &TokenKind::LBrace)
                    .then_some(after_subject)
            }
            SourceLanguage::Rust => {
                self.find_at_depth_zero(keyword_index + 1, limit, &TokenKind::LBrace)
            }
        }
    }

    fn is_branch_token(&self, index: usize, body_start: usize) -> bool {
        match &self.tokens[index].kind {
            TokenKind::Ident(name) if name == "if" || name == "while" => true,
            TokenKind::Ident(name) if name == "for" => {
                self.language == SourceLanguage::Kotlin
                    || !self.is_token_kind(index + 1, &TokenKind::Lt)
            }
            TokenKind::Ident(name) if name == "loop" => self.language == SourceLanguage::Rust,
            TokenKind::AndAnd | TokenKind::OrOr => {
                self.language == SourceLanguage::Kotlin
                    || (index > body_start && self.tokens[index - 1].kind.can_end_rust_expression())
            }
            _ => false,
        }
    }

    fn compute_branch_tally(&self, body_start: usize, body_end: usize) -> BranchTally {
        let mut max_nontrivial_arms = 0;
        let mut branch_count = 0;
        let switch_keyword = match self.language {
            SourceLanguage::Kotlin => "when",
            SourceLanguage::Rust => "match",
        };
        for index in body_start..body_end {
            if self.is_branch_token(index, body_start) {
                branch_count += 1;
                continue;
            }
            if !self.tokens[index].kind.is_ident(switch_keyword) {
                continue;
            }
            let Some(open) = self.find_switch_body_open(index, body_end) else {
                continue;
            };
            let Some(close) = self.find_matching_brace(open, body_end) else {
                continue;
            };
            let arms = match self.language {
                SourceLanguage::Kotlin => self.count_kotlin_when_nontrivial_arms(open + 1, close),
                SourceLanguage::Rust => self.count_rust_match_nontrivial_arms(open + 1, close),
            };
            max_nontrivial_arms = max_nontrivial_arms.max(arms);
            branch_count += arms;
        }
        BranchTally {
            max_nontrivial_arms,
            branch_count,
        }
    }

    fn count_body_lines(&self, body_start: usize, body_end: usize) -> usize {
        let mut lines = BTreeSet::new();
        for token in &self.tokens[body_start..body_end] {
            for line in token.line..=token.end_line {
                lines.insert(line);
            }
        }
        lines.len()
    }

    fn find_rust_function_span(&self, fn_index: usize) -> Option<FunctionSpan> {
        let TokenKind::Ident(name) = &self.tokens.get(fn_index + 1)?.kind else {
            return None;
        };
        let total = self.tokens.len();
        let params_open = self.skip_angle_brackets(fn_index + 2);
        if !self.is_token_kind(params_open, &TokenKind::LParen) {
            return None;
        }
        let params_close = self.find_matching_paren(params_open, total)?;
        let mut cursor = params_close + 1;
        while cursor < total {
            match self.tokens[cursor].kind {
                TokenKind::Semi => return None,
                TokenKind::LBrace => {
                    let close = self.find_matching_brace(cursor, total)?;
                    return Some(FunctionSpan {
                        name: name.clone(),
                        body_start: cursor + 1,
                        body_end: close,
                        next_index: close + 1,
                    });
                }
                TokenKind::LParen => cursor = self.find_matching_paren(cursor, total)? + 1,
                TokenKind::LBracket => {
                    cursor = self.find_matching_delimiter(
                        cursor,
                        total,
                        &TokenKind::LBracket,
                        &TokenKind::RBracket,
                    )? + 1;
                }
                TokenKind::Lt => cursor = self.skip_angle_brackets(cursor),
                _ => cursor += 1,
            }
        }
        None
    }

    fn is_kotlin_next_declaration(&self, index: usize, start: usize) -> bool {
        if index <= start {
            return false;
        }
        let token = &self.tokens[index];
        let prev = &self.tokens[index - 1];
        token.line > prev.end_line
            && token.kind.is_kotlin_declaration_start()
            && !prev.kind.is_kotlin_line_end_continuation()
    }

    fn resolve_kotlin_expression_end(&self, expr_start: usize) -> usize {
        let total = self.tokens.len();
        let mut index = expr_start;
        while index < total {
            let token = &self.tokens[index];
            match token.kind {
                TokenKind::RBrace | TokenKind::Semi => return index,
                TokenKind::LBrace => {
                    index = self
                        .find_matching_delimiter(
                            index,
                            total,
                            &TokenKind::LBrace,
                            &TokenKind::RBrace,
                        )
                        .map_or(total, |close| close + 1);
                }
                TokenKind::LParen => {
                    index = self
                        .find_matching_delimiter(
                            index,
                            total,
                            &TokenKind::LParen,
                            &TokenKind::RParen,
                        )
                        .map_or(total, |close| close + 1);
                }
                TokenKind::LBracket => {
                    index = self
                        .find_matching_delimiter(
                            index,
                            total,
                            &TokenKind::LBracket,
                            &TokenKind::RBracket,
                        )
                        .map_or(total, |close| close + 1);
                }
                _ if self.is_kotlin_next_declaration(index, expr_start) => return index,
                _ => index += 1,
            }
        }
        total
    }

    fn find_kotlin_signature_end(&self, fun_index: usize) -> Option<FunctionSignature> {
        let total = self.tokens.len();
        let mut cursor = self.skip_angle_brackets(fun_index + 1);
        let mut last_name: Option<String> = None;
        while cursor < total {
            match &self.tokens[cursor].kind {
                TokenKind::LParen => {
                    let close = self.find_matching_paren(cursor, total)?;
                    let is_receiver = self.is_token_kind(close + 1, &TokenKind::Dot);
                    if is_receiver {
                        cursor = close + 2;
                        continue;
                    }
                    return Some(FunctionSignature {
                        name: last_name?,
                        after_params: close + 1,
                    });
                }
                TokenKind::Lt => cursor = self.skip_angle_brackets(cursor),
                TokenKind::Ident(name) => {
                    last_name = Some(name.clone());
                    cursor += 1;
                }
                TokenKind::Dot | TokenKind::Question => cursor += 1,
                _ => return None,
            }
        }
        None
    }

    fn find_kotlin_function_span(&self, fun_index: usize) -> Option<FunctionSpan> {
        let signature = self.find_kotlin_signature_end(fun_index)?;
        let total = self.tokens.len();
        let mut cursor = signature.after_params;
        while cursor < total {
            match self.tokens[cursor].kind {
                TokenKind::LBrace => {
                    let close = self.find_matching_delimiter(
                        cursor,
                        total,
                        &TokenKind::LBrace,
                        &TokenKind::RBrace,
                    )?;
                    return Some(FunctionSpan {
                        name: signature.name,
                        body_start: cursor + 1,
                        body_end: close,
                        next_index: close + 1,
                    });
                }
                TokenKind::Eq => {
                    let expr_end = self.resolve_kotlin_expression_end(cursor + 1);
                    return Some(FunctionSpan {
                        name: signature.name,
                        body_start: cursor + 1,
                        body_end: expr_end,
                        next_index: expr_end,
                    });
                }
                TokenKind::Semi | TokenKind::RBrace => return None,
                TokenKind::LParen => {
                    cursor = self.find_matching_delimiter(
                        cursor,
                        total,
                        &TokenKind::LParen,
                        &TokenKind::RParen,
                    )? + 1;
                }
                TokenKind::LBracket => {
                    cursor = self.find_matching_delimiter(
                        cursor,
                        total,
                        &TokenKind::LBracket,
                        &TokenKind::RBracket,
                    )? + 1;
                }
                TokenKind::Lt => cursor = self.skip_angle_brackets(cursor),
                _ if self.is_kotlin_next_declaration(cursor, signature.after_params) => {
                    return None;
                }
                _ => cursor += 1,
            }
        }
        None
    }

    fn build_metrics(&self, span: &FunctionSpan) -> FunctionMetrics {
        let body_lines = self.count_body_lines(span.body_start, span.body_end);
        let tally = self.compute_branch_tally(span.body_start, span.body_end);
        FunctionMetrics {
            name: span.name.clone(),
            body_lines,
            max_nontrivial_arms: tally.max_nontrivial_arms,
            branch_count: tally.branch_count,
        }
    }

    pub(crate) fn scan_functions(&self) -> Vec<FunctionMetrics> {
        let mut metrics = Vec::new();
        let mut index = 0;
        let keyword = match self.language {
            SourceLanguage::Kotlin => "fun",
            SourceLanguage::Rust => "fn",
        };
        while index < self.tokens.len() {
            if !self.tokens[index].kind.is_ident(keyword) {
                index += 1;
                continue;
            }
            let span = match self.language {
                SourceLanguage::Kotlin => self.find_kotlin_function_span(index),
                SourceLanguage::Rust => self.find_rust_function_span(index),
            };
            match span {
                Some(span) => {
                    metrics.push(self.build_metrics(&span));
                    index = span.next_index;
                }
                None => index += 1,
            }
        }
        metrics
    }
}
