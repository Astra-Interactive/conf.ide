use crate::gh::model::GhAliasError;

pub(crate) trait GhAliasRepository: Send + Sync {
    fn find_expansion(&self, name: &str) -> Result<Option<String>, GhAliasError>;
}
