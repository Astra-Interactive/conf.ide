use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DocumentConfig {
    pub(crate) paths: Vec<String>,
}
