use crate::shell::model::CommandSeparator;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LexedScript {
    pub(crate) pieces: Vec<String>,
    pub(crate) separators: Vec<CommandSeparator>,
    pub(crate) has_grouping: bool,
    pub(crate) bodies: Vec<HeredocBody>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct HeredocBody {
    pub(crate) text: String,
    pub(crate) is_quoted: bool,
}
