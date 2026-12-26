use crate::install::api::BinaryInstaller;
use crate::install::model::InstallError;
use conf_hooks_core::clock::api::Clock;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct InstallBinariesUseCase {
    binary_installer: Arc<dyn BinaryInstaller>,
    clock: Arc<dyn Clock>,
}

impl InstallBinariesUseCase {
    pub(crate) fn new(binary_installer: Arc<dyn BinaryInstaller>, clock: Arc<dyn Clock>) -> Self {
        Self {
            binary_installer,
            clock,
        }
    }

    pub(crate) fn invoke(&self, root: &Path) -> Result<bool, InstallError> {
        let built_at = self.clock.now();
        self.binary_installer.install_binaries(root, built_at)?;
        self.binary_installer.run_generator(root)
    }
}
