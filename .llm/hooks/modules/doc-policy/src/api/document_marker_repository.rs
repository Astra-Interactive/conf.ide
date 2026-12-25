use crate::model::DocMarkerError;
use std::path::Path;

pub(crate) trait DocumentMarkerRepository: Send + Sync {
    fn add_marker(&self, state: &Path, name: &str) -> Result<bool, DocMarkerError>;
    fn delete_markers(&self, state: &Path) -> Result<(), DocMarkerError>;
}
