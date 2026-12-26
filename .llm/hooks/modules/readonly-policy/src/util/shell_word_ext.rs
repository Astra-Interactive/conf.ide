use crate::model::ShellWord;

impl ShellWord {
    pub(crate) fn is_static(&self) -> bool {
        !self.expands_parameter && !self.has_glob
    }
}
