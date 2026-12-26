use crate::model::TokenKind;

const KOTLIN_DECLARATION_KEYWORDS: [&str; 30] = [
    "abstract",
    "actual",
    "annotation",
    "class",
    "const",
    "data",
    "enum",
    "expect",
    "external",
    "final",
    "fun",
    "import",
    "infix",
    "inline",
    "interface",
    "internal",
    "object",
    "open",
    "operator",
    "override",
    "package",
    "private",
    "protected",
    "public",
    "sealed",
    "suspend",
    "tailrec",
    "typealias",
    "val",
    "var",
];

const RUST_NON_VALUE_KEYWORDS: [&str; 29] = [
    "as", "async", "break", "const", "continue", "dyn", "else", "enum", "extern", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "static", "struct", "trait", "type", "unsafe", "while",
];

impl TokenKind {
    pub(crate) fn is_ident(&self, expected: &str) -> bool {
        matches!(self, Self::Ident(name) if name == expected)
    }

    pub(crate) fn is_kotlin_declaration_start(&self) -> bool {
        match self {
            Self::At => true,
            Self::Ident(name) => KOTLIN_DECLARATION_KEYWORDS.contains(&name.as_str()),
            _ => false,
        }
    }

    pub(crate) fn is_rust_block_continuation(&self) -> bool {
        match self {
            Self::Dot | Self::Question | Self::ContinuationOp | Self::AndAnd | Self::OrOr => true,
            Self::Ident(name) => name == "as",
            _ => false,
        }
    }

    pub(crate) fn can_end_rust_expression(&self) -> bool {
        match self {
            Self::Ident(name) => !RUST_NON_VALUE_KEYWORDS.contains(&name.as_str()),
            Self::Literal | Self::RParen | Self::RBracket | Self::RBrace | Self::Question => true,
            _ => false,
        }
    }

    pub(crate) fn is_kotlin_line_end_continuation(&self) -> bool {
        matches!(
            self,
            Self::Eq
                | Self::Dot
                | Self::Comma
                | Self::Colon
                | Self::ThinArrow
                | Self::AndAnd
                | Self::OrOr
                | Self::ContinuationOp
                | Self::LParen
                | Self::LBracket
                | Self::LBrace
                | Self::Lt
        )
    }

    pub(crate) fn is_kotlin_line_start_continuation(&self) -> bool {
        match self {
            Self::Dot
            | Self::AndAnd
            | Self::OrOr
            | Self::ContinuationOp
            | Self::Eq
            | Self::Question
            | Self::LBrace => true,
            Self::Ident(name) => matches!(name.as_str(), "else" | "catch" | "finally"),
            _ => false,
        }
    }
}
