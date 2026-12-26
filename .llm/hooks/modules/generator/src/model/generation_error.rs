use crate::install::model::InstallError;
use crate::output::model::OutputError;
use crate::source::model::SourceError;
use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum GenerationError {
    #[error("could not load the sources")]
    Source(#[from] SourceError),
    #[error("could not save the outputs")]
    Output(#[from] OutputError),
    #[error("could not compare the hook sources with the installed binaries")]
    Install(#[from] InstallError),
    #[error("could not compile a pattern of the index")]
    Pattern {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("AGENTS.md has no link to {}", .paths.join("\nAGENTS.md has no link to "))]
    UnlinkedDocuments { paths: Vec<String> },
    #[error("own rule names clash with a group or each other: {}", .names.join(", "))]
    RuleNameClash { names: Vec<String> },
    #[error("no documents for group {group}")]
    EmptyGroup { group: String },
    #[error("missing AGENTS.md loading conditions: {}", .names.join(", "))]
    MissingConditions { names: Vec<String> },
    #[error("{name}: the body contains ''' which cannot be embedded in a TOML literal string")]
    TripleQuote { name: String },
}
