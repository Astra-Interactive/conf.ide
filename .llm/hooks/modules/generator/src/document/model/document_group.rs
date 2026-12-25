#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum DocumentGroup {
    Kotlin,
    Rust,
    Code,
    Xml,
}

impl DocumentGroup {
    pub(crate) const ALL: [Self; 4] = [Self::Kotlin, Self::Rust, Self::Code, Self::Xml];
}
