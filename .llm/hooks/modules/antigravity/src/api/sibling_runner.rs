use crate::model::SiblingRun;
use serde_json::Value;

pub(crate) trait SiblingRunner: Send + Sync {
    fn run(&self, name: &str, payload: &Value, project_directory: Option<&str>) -> SiblingRun;
}
