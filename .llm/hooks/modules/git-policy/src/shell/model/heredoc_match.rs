use crate::shell::model::Heredoc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct HeredocMatch {
    pub(crate) heredoc: Heredoc,
    pub(crate) end: usize,
}
