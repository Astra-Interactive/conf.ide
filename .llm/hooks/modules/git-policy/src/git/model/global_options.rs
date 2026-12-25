use crate::model::GitOverride;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GlobalOptions {
    pub(crate) repository: String,
    pub(crate) overrides: Vec<GitOverride>,
    pub(crate) subcommand_index: usize,
}
