use crate::api::Console;
use crate::model::ConsoleError;
use std::io::{Stderr, Stdout, Write};

pub(crate) struct StreamConsole {
    output: Stdout,
    errors: Stderr,
}

impl StreamConsole {
    pub(crate) fn new(output: Stdout, errors: Stderr) -> Self {
        Self { output, errors }
    }

    fn write_line(mut stream: impl Write, line: &str) -> Result<(), ConsoleError> {
        writeln!(stream, "{line}").map_err(|error| ConsoleError::Write {
            source: Box::new(error),
        })
    }
}

impl Console for StreamConsole {
    fn print(&self, line: &str) -> Result<(), ConsoleError> {
        Self::write_line(&self.output, line)
    }

    fn warn(&self, line: &str) -> Result<(), ConsoleError> {
        Self::write_line(&self.errors, line)
    }
}
