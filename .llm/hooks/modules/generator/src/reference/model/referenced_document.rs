use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ReferencedDocument(pub(crate) BTreeMap<String, BTreeSet<u32>>);
