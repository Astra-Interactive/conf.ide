use crate::output::model::{OutputChange, OutputError, OutputPlan};
use std::path::Path;

pub(crate) trait OutputRepository: Send + Sync {
    fn save_outputs(
        &self,
        root: &Path,
        plan: &OutputPlan,
    ) -> Result<Vec<OutputChange>, OutputError>;
}
