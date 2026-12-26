#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ScanStep {
    Next(usize),
    Closed(usize),
}
