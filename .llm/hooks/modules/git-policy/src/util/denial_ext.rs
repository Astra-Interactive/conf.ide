use crate::model::Denial;
use crate::util::StrExt;

const SHOWN_LENGTH: usize = 200;

impl Denial {
    pub(crate) fn to_message(&self) -> String {
        let joined = self.piece.split_spaces().join(" ");
        let shown = match joined.char_indices().nth(SHOWN_LENGTH) {
            Some((end, _)) => format!("{}...", &joined[..end]),
            None => joined,
        };
        format!("BLOCKED by git-guard: '{shown}': {}", self.reason)
    }
}
