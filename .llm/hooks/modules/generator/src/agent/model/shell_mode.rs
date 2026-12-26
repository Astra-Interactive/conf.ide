use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ShellMode {
    Research,
    Gradle,
    Cargo,
    Docker,
    Docs,
}
