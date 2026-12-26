use crate::model::GitOverride;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Inspection {
    Script(Script),
    Command(Invocation),
    Git(Invocation),
    Gh(Invocation),
    Commit(CommitRequest),
    Push(PushRequest),
    Ownership(OwnershipRequest),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Script {
    pub(crate) text: String,
    pub(crate) directory: String,
    pub(crate) level: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Invocation {
    pub(crate) piece: String,
    pub(crate) words: Vec<String>,
    pub(crate) directory: String,
    pub(crate) level: u32,
    pub(crate) is_alone: bool,
    pub(crate) is_scanned: bool,
    pub(crate) assigned: Vec<String>,
    pub(crate) inputs: Arc<[String]>,
    pub(crate) overrides: Vec<GitOverride>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CommitRequest {
    pub(crate) piece: String,
    pub(crate) arguments: Vec<String>,
    pub(crate) directory: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PushRequest {
    pub(crate) piece: String,
    pub(crate) arguments: Vec<String>,
    pub(crate) directory: String,
    pub(crate) is_alone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct OwnershipRequest {
    pub(crate) piece: String,
    pub(crate) directory: String,
    pub(crate) remote: String,
    pub(crate) names: Vec<String>,
    pub(crate) heads: Vec<String>,
}
