use crate::api::SiblingRunner;
use crate::model::{SiblingError, SiblingOutput, SiblingRun};
use crate::util::StrExt;
use conf_hooks_core::installation::api::Installation;
use serde_json::Value;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

pub(crate) struct ProcessSiblingRunner {
    installation: Arc<dyn Installation>,
}

impl ProcessSiblingRunner {
    pub(crate) fn new(installation: Arc<dyn Installation>) -> Self {
        Self { installation }
    }

    fn send(child: &mut Child, payload: &Value) -> Result<(), SiblingError> {
        let Some(mut input) = child.stdin.take() else {
            return Ok(());
        };
        input
            .write_all(payload.to_string().as_bytes())
            .map_err(|error| SiblingError::Send {
                source: error.into(),
            })
    }

    fn execute(
        &self,
        name: &str,
        payload: &Value,
        project_directory: Option<&str>,
    ) -> Result<SiblingOutput, SiblingError> {
        let found = self.installation.find_binary_directory();
        let directory = found.ok_or(SiblingError::Locate)?;
        let mut command = Command::new(directory.join(name));
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(project_directory) = project_directory {
            command.env("CLAUDE_PROJECT_DIR", project_directory);
        }
        let spawned = command.spawn();
        let mut child = spawned.map_err(|error| SiblingError::Start {
            source: error.into(),
        })?;
        let sent = Self::send(&mut child, payload);
        let finished = child.wait_with_output();
        let output = finished.map_err(|error| SiblingError::Wait {
            source: error.into(),
        })?;
        sent?;
        Ok(SiblingOutput {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).normalize_newlines(),
            stderr: String::from_utf8_lossy(&output.stderr).normalize_newlines(),
        })
    }
}

impl SiblingRunner for ProcessSiblingRunner {
    fn run(&self, name: &str, payload: &Value, project_directory: Option<&str>) -> SiblingRun {
        match self.execute(name, payload, project_directory) {
            Ok(output) => SiblingRun::Finished(output),
            Err(error) => SiblingRun::Failed {
                cause: error.to_string(),
            },
        }
    }
}
