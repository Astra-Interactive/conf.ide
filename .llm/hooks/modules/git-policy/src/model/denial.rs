use crate::model::DenialReason;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Denial {
    pub(crate) piece: String,
    pub(crate) reason: DenialReason,
}
