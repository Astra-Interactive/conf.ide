use crate::install::model::InstallError;
use std::path::Path;
use std::time::SystemTime;

pub(crate) trait BinaryInstaller: Send + Sync {
    fn install_binaries(&self, root: &Path, built_at: SystemTime) -> Result<(), InstallError>;
    fn run_generator(&self, root: &Path) -> Result<bool, InstallError>;
    fn detect_outdated_binaries(&self, root: &Path) -> Result<bool, InstallError>;
    fn has_binary_directory(&self, root: &Path) -> bool;
    fn collect_missing_binaries(
        &self,
        root: &Path,
        names: &[String],
    ) -> Result<Vec<String>, InstallError>;
}
