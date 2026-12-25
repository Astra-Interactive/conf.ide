use crate::model::{Denial, DenialReason};

impl DenialReason {
    pub(crate) fn into_denial(self, piece: &str) -> Denial {
        Denial {
            piece: piece.to_owned(),
            reason: self,
        }
    }
}
