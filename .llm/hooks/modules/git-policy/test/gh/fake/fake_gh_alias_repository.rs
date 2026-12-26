use crate::gh::api::GhAliasRepository;
use crate::gh::model::GhAliasError;

pub(crate) struct FakeGhAliasRepository;

impl FakeGhAliasRepository {
    pub(crate) fn new() -> Self {
        Self
    }
}

impl GhAliasRepository for FakeGhAliasRepository {
    fn find_expansion(&self, _name: &str) -> Result<Option<String>, GhAliasError> {
        Ok(None)
    }
}
