use crate::harness::model::PayloadError;
use serde_json::Value;

pub trait PayloadReader: Send + Sync {
    fn read_payload(&self) -> Result<Value, PayloadError>;
}
