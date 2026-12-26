use crate::output::model::{GeneratedFile, GeneratedLink};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GeneratedSkill {
    pub(crate) directory: String,
    pub(crate) file: GeneratedFile,
    pub(crate) links: Vec<GeneratedLink>,
}
