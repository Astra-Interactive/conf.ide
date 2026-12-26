use crate::caller::api::CallerRepository;
use crate::caller::model::{Caller, CallerIdentity};

pub(crate) struct FakeCallerRepository {
    caller: Caller,
}

impl FakeCallerRepository {
    pub(crate) fn new(caller: Caller) -> Self {
        Self { caller }
    }
}

impl CallerRepository for FakeCallerRepository {
    fn load_caller(&self, _identity: &CallerIdentity) -> Caller {
        self.caller.clone()
    }
}
