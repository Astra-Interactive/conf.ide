use crate::clock::api::Clock;
use crate::clock::system::SystemClock;
use crate::git::api::GitClient;
use crate::git::system::SystemGitClient;
use crate::harness::api::{Harness, PayloadReader};
use crate::harness::system::{StdinPayloadReader, SystemHarness};
use crate::installation::api::Installation;
use crate::installation::system::SystemInstallation;
use crate::scratch::api::ScratchDirectory;
use crate::scratch::file::FileScratchDirectory;
use std::io::{Stderr, Stdout};
use std::sync::Arc;

pub struct CoreModule {
    pub clock: Arc<dyn Clock>,
    pub git_client: Arc<dyn GitClient>,
    pub harness: Arc<dyn Harness>,
    pub installation: Arc<dyn Installation>,
    pub payload_reader: Arc<dyn PayloadReader>,
    pub scratch_directory: Arc<dyn ScratchDirectory>,
}

impl CoreModule {
    pub fn new(output: Stdout, errors: Stderr) -> Self {
        let git_client: Arc<dyn GitClient> = Arc::new(SystemGitClient);
        let scratch_directory = Arc::new(FileScratchDirectory::new(Arc::clone(&git_client)));
        let payload_reader: Arc<dyn PayloadReader> = Arc::new(StdinPayloadReader);
        let harness = SystemHarness::new(output, errors, Arc::clone(&payload_reader));
        Self {
            clock: Arc::new(SystemClock),
            git_client,
            harness: Arc::new(harness),
            installation: Arc::new(SystemInstallation),
            payload_reader,
            scratch_directory,
        }
    }
}
