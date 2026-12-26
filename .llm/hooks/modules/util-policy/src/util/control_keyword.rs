use crate::model::{SourceLanguage, TokenKind};

pub(crate) fn is_control_keyword(kind: &TokenKind, language: SourceLanguage) -> bool {
    let TokenKind::Ident(name) = kind else {
        return false;
    };
    match language {
        SourceLanguage::Kotlin => matches!(name.as_str(), "if" | "when" | "for" | "while"),
        SourceLanguage::Rust => {
            matches!(name.as_str(), "if" | "match" | "for" | "while" | "loop")
        }
    }
}
