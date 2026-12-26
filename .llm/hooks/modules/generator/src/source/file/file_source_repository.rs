use crate::agent::model::{AgentConfig, AgentSource};
use crate::document::model::Document;
use crate::skill::model::{SkillConfig, SkillSource};
use crate::source::api::SourceRepository;
use crate::source::file::DocumentConfig;
use crate::source::model::{SourceError, SourceTree};
use crate::wiring::model::{AgentHarness, ClaudeHarness, HarnessConfig, HookManifest};
use serde::de::DeserializeOwned;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) struct FileSourceRepository;

impl FileSourceRepository {
    fn list_entries(directory: &Path) -> Result<Vec<PathBuf>, SourceError> {
        let to_error = |error: std::io::Error| SourceError::Read {
            path: directory.to_path_buf(),
            source: Box::new(error),
        };
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(to_error(error)),
        };
        let found: Result<Vec<_>, _> = entries
            .map(|entry| entry.map(|found| found.path()))
            .collect();
        let mut paths = found.map_err(to_error)?;
        paths.sort();
        Ok(paths)
    }

    fn read_text(path: &Path) -> Result<String, SourceError> {
        fs::read_to_string(path).map_err(|error| SourceError::Read {
            path: path.to_path_buf(),
            source: Box::new(error),
        })
    }

    fn parse_yaml<Config: DeserializeOwned>(path: &Path) -> Result<Config, SourceError> {
        let text = Self::read_text(path)?;
        serde_saphyr::from_str(&text).map_err(|error| SourceError::Parse {
            path: path.to_path_buf(),
            source: Box::new(error),
        })
    }

    fn load_agents(source_directory: &Path) -> Result<Vec<AgentSource>, SourceError> {
        let mut agents = Vec::new();
        for directory in Self::list_entries(&source_directory.join("agents"))? {
            let config_path = directory.join("AGENT.yml");
            let body_path = directory.join("AGENT.md");
            if !config_path.exists() && !body_path.exists() {
                continue;
            }
            let config = Self::parse_yaml::<AgentConfig>(&config_path)?;
            let body = Self::read_text(&body_path)?;
            agents.push(AgentSource { config, body });
        }
        Ok(agents)
    }

    fn load_skills(source_directory: &Path) -> Result<Vec<SkillSource>, SourceError> {
        let mut skills = Vec::new();
        for directory in Self::list_entries(&source_directory.join("skills"))? {
            let config_path = directory.join("SKILL.yml");
            let body_path = directory.join("SKILL.md");
            if !config_path.exists() && !body_path.exists() {
                continue;
            }
            let entries = Self::list_entries(&directory)?;
            let supporting_entries = entries
                .iter()
                .filter_map(|entry| entry.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .filter(|name| !matches!(name.as_str(), "SKILL.md" | "SKILL.yml" | ".DS_Store"))
                .collect();
            let config = Self::parse_yaml::<SkillConfig>(&config_path)?;
            let body = Self::read_text(&body_path)?;
            skills.push(SkillSource {
                directory: directory
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                config,
                body,
                supporting_entries,
            });
        }
        Ok(skills)
    }

    fn load_documents(root: &Path) -> Result<Vec<Document>, SourceError> {
        let mut pending = vec![root.join(".llm/docs")];
        let mut documents = Vec::new();
        while let Some(path) = pending.pop() {
            if path.is_dir() {
                pending.extend(Self::list_entries(&path)?);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let config_path = path.with_extension("yml");
            let paths = if config_path.exists() {
                Some(Self::parse_yaml::<DocumentConfig>(&config_path)?.paths)
            } else {
                None
            };
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let body = Self::read_text(&path)?;
            documents.push(Document {
                name: path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                path: relative.to_string_lossy().into_owned(),
                body,
                paths,
            });
        }
        documents.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(documents)
    }

    fn load_harness(source_directory: &Path) -> Result<HarnessConfig, SourceError> {
        let directory = source_directory.join("harness");
        let claude = Self::parse_yaml::<ClaudeHarness>(&directory.join("claude.yml"))?;
        let codex = Self::parse_yaml::<AgentHarness>(&directory.join("codex.yml"))?;
        let antigravity = Self::parse_yaml::<AgentHarness>(&directory.join("antigravity.yml"))?;
        Ok(HarnessConfig {
            claude,
            codex,
            antigravity,
        })
    }

    fn load_hooks(source_directory: &Path) -> Result<Vec<HookManifest>, SourceError> {
        let mut hooks = Vec::new();
        for directory in Self::list_entries(&source_directory.join("hooks/instances"))? {
            let manifest_path = directory.join("HOOK.yml");
            if manifest_path.exists() {
                hooks.push(Self::parse_yaml::<HookManifest>(&manifest_path)?);
            }
        }
        Ok(hooks)
    }
}

impl SourceRepository for FileSourceRepository {
    fn load_source_tree(&self, root: &Path) -> Result<SourceTree, SourceError> {
        let source_directory = root.join(".llm");
        let agents = Self::load_agents(&source_directory)?;
        let skills = Self::load_skills(&source_directory)?;
        let documents = Self::load_documents(root)?;
        let index = Self::read_text(&root.join("AGENTS.md"))?;
        let harness = Self::load_harness(&source_directory)?;
        let hooks = Self::load_hooks(&source_directory)?;
        Ok(SourceTree {
            agents,
            skills,
            documents,
            index,
            harness,
            hooks,
        })
    }
}
