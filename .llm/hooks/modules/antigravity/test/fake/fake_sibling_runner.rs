use crate::api::SiblingRunner;
use crate::model::{SiblingOutput, SiblingRun};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) struct FakeSiblingRunner {
    responses: BTreeMap<String, Vec<SiblingRun>>,
    comment_calls: AtomicUsize,
    util_calls: AtomicUsize,
}

impl FakeSiblingRunner {
    pub(crate) fn new(responses: BTreeMap<String, Vec<SiblingRun>>) -> Self {
        Self {
            responses,
            comment_calls: AtomicUsize::new(0),
            util_calls: AtomicUsize::new(0),
        }
    }

    pub(crate) fn count_calls(&self, name: &str) -> usize {
        match name {
            "comment-guard" => self.comment_calls.load(Ordering::SeqCst),
            "util-guard" => self.util_calls.load(Ordering::SeqCst),
            _ => 0,
        }
    }
}

impl SiblingRunner for FakeSiblingRunner {
    fn run(&self, name: &str, _payload: &Value, _project_directory: Option<&str>) -> SiblingRun {
        match name {
            "comment-guard" => {
                self.comment_calls.fetch_add(1, Ordering::SeqCst);
            }
            "util-guard" => {
                self.util_calls.fetch_add(1, Ordering::SeqCst);
            }
            _ => {}
        }
        let Some(runs) = self.responses.get(name) else {
            return SiblingRun::Finished(SiblingOutput {
                exit_code: Some(0),
                stdout: "".to_owned(),
                stderr: "".to_owned(),
            });
        };
        let calls = match name {
            "comment-guard" => self.comment_calls.load(Ordering::SeqCst),
            "util-guard" => self.util_calls.load(Ordering::SeqCst),
            _ => 1,
        };
        let index = calls.saturating_sub(1).min(runs.len().saturating_sub(1));
        runs.get(index)
            .cloned()
            .unwrap_or(SiblingRun::Finished(SiblingOutput {
                exit_code: Some(0),
                stdout: "".to_owned(),
                stderr: "".to_owned(),
            }))
    }
}
