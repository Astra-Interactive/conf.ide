use crate::model::SiblingOutput;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum SiblingRun {
    Finished(SiblingOutput),
    Failed { cause: String },
}
