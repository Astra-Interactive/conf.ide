#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum QuoteState {
    Unquoted,
    Single,
    AnsiC,
    Double,
}
