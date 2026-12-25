use crate::model::TurnEnd;

impl TurnEnd {
    pub(crate) fn with_failure(self, failure: String) -> Self {
        match self {
            Self::Allowed => Self::Failed { reason: failure },
            Self::Blocked { listed_files, .. } => Self::Blocked {
                listed_files,
                warning: Some(failure),
            },
            Self::Failed { reason } => Self::Failed {
                reason: format!("{failure}\n{reason}"),
            },
        }
    }
}
