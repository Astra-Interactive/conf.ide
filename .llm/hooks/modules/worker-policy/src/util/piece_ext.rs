use crate::model::{Piece, PieceAction, WordList};
use crate::util::{
    inspect_shell, is_cargo_build, is_gradle_build, resolve_command_words, split_words,
};

impl Piece {
    pub(crate) fn inspect(&self, can_nest: bool) -> PieceAction {
        let WordList {
            words,
            here_strings,
        } = split_words(&self.text);
        let words = resolve_command_words(words);
        let Some((program, arguments)) = words.split_first() else {
            return PieceAction::Allow;
        };
        if program == "cd" {
            return PieceAction::Allow;
        }
        let name = program.rsplit('/').next().unwrap_or_default();
        if Self::SHELLS.contains(&name) {
            let input = self.bodies.iter().cloned().chain(here_strings).collect();
            return inspect_shell(&words, input, can_nest);
        }
        let is_build = is_gradle_build(&words) || (name == "cargo" && is_cargo_build(arguments));
        if is_build {
            PieceAction::Refuse
        } else {
            PieceAction::Allow
        }
    }

    const SHELLS: [&str; 4] = ["bash", "sh", "zsh", "dash"];
}
