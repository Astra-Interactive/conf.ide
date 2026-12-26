#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct HeredocOpening {
    pub(crate) word: String,
    pub(crate) strips_tabs: bool,
    pub(crate) length: usize,
}
