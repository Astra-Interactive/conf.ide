use crate::caller::model::{Caller, CallerIdentity};

pub(crate) trait CallerRepository: Send + Sync {
    fn load_caller(&self, identity: &CallerIdentity) -> Caller;
}
