use crate::installation::api::Installation;
use std::env;
use std::path::PathBuf;

pub(crate) struct SystemInstallation;

impl SystemInstallation {
    const SOURCE_DIRECTORY: &str = ".llm";
}

impl Installation for SystemInstallation {
    fn find_binary_directory(&self) -> Option<PathBuf> {
        let executable = env::current_exe().ok()?;
        let binary = executable.canonicalize().ok()?;
        binary.parent().map(PathBuf::from)
    }

    fn find_source_root(&self) -> Option<PathBuf> {
        let binary_directory = self.find_binary_directory()?;
        let source_directory = binary_directory
            .ancestors()
            .find(|directory| directory.ends_with(Self::SOURCE_DIRECTORY))?;
        source_directory.parent().map(PathBuf::from)
    }
}
