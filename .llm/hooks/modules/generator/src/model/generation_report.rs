use crate::output::model::OutputChange;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GenerationReport {
    pub(crate) changes: Vec<OutputChange>,
    pub(crate) unwired_codex_hooks: Vec<String>,
    pub(crate) has_outdated_binaries: bool,
    pub(crate) missing_binaries: Vec<String>,
}
