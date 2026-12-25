use crate::harness::api::PayloadReader;
use crate::harness::model::PayloadError;
use serde_json::Value;
use std::io::{self, Read};

pub(crate) struct StdinPayloadReader;

impl PayloadReader for StdinPayloadReader {
    fn read_payload(&self) -> Result<Value, PayloadError> {
        let mut bytes = Vec::new();
        io::stdin()
            .read_to_end(&mut bytes)
            .map_err(|error| PayloadError::Read {
                source: error.into(),
            })?;
        let decoded = str::from_utf8(&bytes).map_err(|error| PayloadError::Parse {
            source: error.into(),
        })?;
        let text = decoded.strip_prefix('\u{feff}').unwrap_or(decoded);
        if text.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(text).map_err(|error| PayloadError::Parse {
            source: error.into(),
        })
    }
}
