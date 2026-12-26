use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SafeId(String);

impl From<&str> for SafeId {
    fn from(raw: &str) -> Self {
        let is_unsafe = |symbol: char| !symbol.is_ascii_alphanumeric() && !"._-".contains(symbol);
        Self(raw.replace(is_unsafe, "_"))
    }
}

impl Display for SafeId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.write_str(&self.0)
    }
}
