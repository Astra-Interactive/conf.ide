#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ShellWord {
    pub(crate) value: String,
    pub(crate) expands_parameter: bool,
    pub(crate) has_glob: bool,
    pub(crate) is_quoted: bool,
}
