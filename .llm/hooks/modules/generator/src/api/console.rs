use crate::model::ConsoleError;

pub(crate) trait Console: Send + Sync {
    fn print(&self, line: &str) -> Result<(), ConsoleError>;
    fn warn(&self, line: &str) -> Result<(), ConsoleError>;
}
