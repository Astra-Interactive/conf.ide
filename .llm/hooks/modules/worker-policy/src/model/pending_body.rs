use crate::model::HeredocOpening;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PendingBody {
    pub(crate) opening: HeredocOpening,
    pub(crate) body_index: usize,
}
