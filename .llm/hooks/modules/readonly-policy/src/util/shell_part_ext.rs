use crate::model::{ShellPart, ShellWord};

const GRADLE_OPTS_PREFIX: &str = "GRADLE_OPTS=-Dorg.gradle.isolated-projects=false";

impl ShellPart {
    pub(crate) fn resolve_command_words(&self) -> &[ShellWord] {
        let words = self.words.as_slice();
        let [prefix, command @ ..] = words else {
            return words;
        };
        if prefix.value != GRADLE_OPTS_PREFIX || prefix.is_quoted || !prefix.is_static() {
            return words;
        }
        let runs_ksrc = command.first().is_some_and(|word| word.value == "ksrc");
        if runs_ksrc { command } else { words }
    }
}
