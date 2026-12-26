use crate::git::model::GitLookupError;
use crate::model::{Denial, DenialReason};

impl GitLookupError {
    pub(crate) fn into_denial(self, piece: &str, command: &str) -> Denial {
        match self {
            Self::Unstartable { exception, message } => {
                DenialReason::CheckFailed { exception, message }.into_denial(command)
            }
            Self::Failed { arguments, detail } => {
                DenialReason::LookupFailed { arguments, detail }.into_denial(piece)
            }
        }
    }
}
