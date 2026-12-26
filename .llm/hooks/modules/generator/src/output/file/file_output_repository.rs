use crate::output::api::OutputRepository;
use crate::output::model::{
    GeneratedFile, GeneratedLink, GeneratedSkill, OutputChange, OutputError, OutputPlan, Ownership,
};
use crate::output::util::is_generated;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process;

pub(crate) struct FileOutputRepository;

impl FileOutputRepository {
    fn lock_outputs(root: &Path) -> Result<fs::File, OutputError> {
        let path = root.join(Self::SOURCE_DIRECTORY);
        fs::File::open(&path)
            .and_then(|directory| directory.lock().map(|()| directory))
            .map_err(|error| OutputError::Lock {
                path,
                source: Box::new(error),
            })
    }

    fn list_entries(directory: &Path) -> Result<Vec<PathBuf>, OutputError> {
        let to_error = |error: std::io::Error| OutputError::List {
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

    fn accept_removal(path: &Path, removal: std::io::Result<()>) -> Result<(), OutputError> {
        match removal {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(OutputError::Remove {
                path: path.to_path_buf(),
                source: Box::new(error),
            }),
        }
    }

    fn remove_file(path: &Path) -> Result<(), OutputError> {
        Self::accept_removal(path, fs::remove_file(path))
    }

    fn create_parent(path: &Path) -> Result<(), OutputError> {
        let Some(parent) = path.parent() else {
            return Ok(());
        };
        fs::create_dir_all(parent).map_err(|error| OutputError::Write {
            path: parent.to_path_buf(),
            source: Box::new(error),
        })
    }

    fn write_atomically(target: &Path, content: &str) -> Result<(), OutputError> {
        Self::create_parent(target)?;
        let name = target.file_name().unwrap_or_default().to_string_lossy();
        let temporary = target.with_file_name(format!(".{name}.{}.tmp", process::id()));
        fs::write(&temporary, content)
            .and_then(|()| fs::rename(&temporary, target))
            .map_err(|error| OutputError::Write {
                path: target.to_path_buf(),
                source: Box::new(error),
            })
    }

    fn is_generated_file(path: &Path) -> bool {
        !path.is_symlink() && fs::read_to_string(path).is_ok_and(|content| is_generated(&content))
    }

    fn is_generated_link(path: &Path) -> bool {
        fs::read_link(path).is_ok_and(|target| target.starts_with(Self::SKILL_LINK_PREFIX))
    }

    fn is_temporary_file(path: &Path) -> bool {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let hidden = name.strip_prefix('.');
        let stem = hidden.and_then(|rest| rest.strip_suffix(".tmp"));
        let is_numbered = stem
            .and_then(|rest| rest.rsplit_once('.'))
            .is_some_and(|(_, number)| number.parse::<u32>().is_ok());
        is_numbered && !path.is_dir()
    }

    fn is_foreign_entry(entry: &Path) -> bool {
        let is_system_file = entry.ends_with(".DS_Store");
        !is_system_file && !Self::is_temporary_file(entry) && !Self::is_generated_link(entry)
    }

    fn check_leftover_directory(directory: &Path) -> Result<bool, OutputError> {
        if !directory.is_dir() {
            return Ok(false);
        }
        let entries = Self::list_entries(directory)?;
        Ok(entries
            .iter()
            .map(PathBuf::as_path)
            .all(Self::is_temporary_file))
    }

    fn check_foreign_skill(directory: &Path) -> Result<bool, OutputError> {
        if directory.is_symlink() {
            return Ok(true);
        }
        if !directory.exists() {
            return Ok(false);
        }
        if !directory.is_dir() {
            return Ok(true);
        }
        let skill_file = directory.join("SKILL.md");
        if skill_file.exists() || skill_file.is_symlink() {
            return Ok(!Self::is_generated_file(&skill_file));
        }
        let entries = Self::list_entries(directory)?;
        Ok(entries
            .iter()
            .map(PathBuf::as_path)
            .any(Self::is_foreign_entry))
    }

    fn remove_stale_files(
        root: &Path,
        plan: &OutputPlan,
        changes: &mut Vec<OutputChange>,
    ) -> Result<(), OutputError> {
        for directory in &plan.swept_directories {
            for path in Self::list_entries(&root.join(directory))? {
                let Some(name) = path.file_name().map(|name| name.to_string_lossy()) else {
                    continue;
                };
                let relative = format!("{directory}/{name}");
                let is_planned = plan.files.iter().any(|file| file.path == relative);
                if is_planned || name == ".DS_Store" {
                    continue;
                }
                if !Self::is_temporary_file(&path) && !Self::is_generated_file(&path) {
                    changes.push(OutputChange::Unmarked { path: relative });
                    continue;
                }
                Self::remove_file(&path)?;
                changes.push(OutputChange::Removed { path: relative });
            }
        }
        Ok(())
    }

    fn remove_skill(directory: &Path) -> Result<(), OutputError> {
        for entry in Self::list_entries(directory)? {
            if Self::is_generated_link(&entry) || Self::is_temporary_file(&entry) {
                Self::remove_file(&entry)?;
            }
        }
        Self::remove_file(&directory.join("SKILL.md"))?;
        if !Self::list_entries(directory)?.is_empty() {
            return Ok(());
        }
        Self::accept_removal(directory, fs::remove_dir(directory))
    }

    fn remove_stale_skills(
        root: &Path,
        plan: &OutputPlan,
        changes: &mut Vec<OutputChange>,
    ) -> Result<(), OutputError> {
        for directory in Self::list_entries(&root.join(OutputPlan::CLAUDE_SKILLS))? {
            let Some(name) = directory.file_name().map(|name| name.to_string_lossy()) else {
                continue;
            };
            let is_planned = plan.skills.iter().any(|skill| skill.directory == name);
            if is_planned || name == ".DS_Store" {
                continue;
            }
            let path = format!("{}/{name}", OutputPlan::CLAUDE_SKILLS);
            let is_ours = Self::is_generated_file(&directory.join("SKILL.md"))
                || Self::check_leftover_directory(&directory)?;
            if directory.is_symlink() || !is_ours {
                changes.push(OutputChange::Unmarked { path });
                continue;
            }
            Self::remove_skill(&directory)?;
            changes.push(OutputChange::Removed { path });
        }
        Ok(())
    }

    fn save_file(
        root: &Path,
        file: &GeneratedFile,
        changes: &mut Vec<OutputChange>,
    ) -> Result<(), OutputError> {
        let target = root.join(&file.path);
        let current = fs::read_to_string(&target);
        let is_foreign = match &current {
            Ok(content) => target.is_symlink() || !is_generated(content),
            Err(error) => error.kind() != ErrorKind::NotFound || target.is_symlink(),
        };
        if file.ownership == Ownership::Marked && is_foreign {
            changes.push(OutputChange::Unmarked {
                path: file.path.clone(),
            });
            return Ok(());
        }
        let is_unchanged = current.is_ok_and(|content| content == file.content);
        if is_unchanged && !target.is_symlink() {
            return Ok(());
        }
        Self::write_atomically(&target, &file.content)?;
        changes.push(OutputChange::Wrote {
            path: file.path.clone(),
        });
        Ok(())
    }

    fn save_link(
        root: &Path,
        link: &GeneratedLink,
        changes: &mut Vec<OutputChange>,
    ) -> Result<(), OutputError> {
        let path = root.join(&link.path);
        let current = fs::read_link(&path);
        let expected = Path::new(&link.target);
        let is_current = current.is_ok_and(|target| target == expected);
        if is_current {
            return Ok(());
        }
        if Self::is_generated_link(&path) {
            Self::remove_file(&path)?;
        } else if path.exists() || path.is_symlink() {
            changes.push(OutputChange::Unmarked {
                path: link.path.clone(),
            });
            return Ok(());
        }
        Self::create_parent(&path)?;
        symlink(&link.target, &path).map_err(|error| OutputError::Write {
            path: path.clone(),
            source: Box::new(error),
        })?;
        changes.push(OutputChange::Wrote {
            path: link.path.clone(),
        });
        Ok(())
    }

    fn save_skill(
        root: &Path,
        skill: &GeneratedSkill,
        changes: &mut Vec<OutputChange>,
    ) -> Result<(), OutputError> {
        let relative = format!("{}/{}", OutputPlan::CLAUDE_SKILLS, skill.directory);
        let directory = root.join(&relative);
        if Self::check_foreign_skill(&directory)? {
            changes.push(OutputChange::Unmarked { path: relative });
            return Ok(());
        }
        Self::save_file(root, &skill.file, changes)?;
        for entry in Self::list_entries(&directory)? {
            let is_planned = skill
                .links
                .iter()
                .any(|link| root.join(&link.path) == entry);
            let is_stale_link = !is_planned && Self::is_generated_link(&entry);
            if is_stale_link || Self::is_temporary_file(&entry) {
                Self::remove_file(&entry)?;
                let removed = entry.strip_prefix(root).unwrap_or(&entry);
                changes.push(OutputChange::Removed {
                    path: removed.display().to_string(),
                });
            }
        }
        for link in &skill.links {
            Self::save_link(root, link, changes)?;
        }
        Ok(())
    }

    const SOURCE_DIRECTORY: &str = ".llm";
    const SKILL_LINK_PREFIX: &str = "../../../.llm/skills";
}

impl OutputRepository for FileOutputRepository {
    fn save_outputs(
        &self,
        root: &Path,
        plan: &OutputPlan,
    ) -> Result<Vec<OutputChange>, OutputError> {
        let _lock = Self::lock_outputs(root)?;
        let mut changes = Vec::new();
        Self::remove_stale_files(root, plan, &mut changes)?;
        Self::remove_stale_skills(root, plan, &mut changes)?;
        for file in &plan.files {
            Self::save_file(root, file, &mut changes)?;
        }
        for skill in &plan.skills {
            Self::save_skill(root, skill, &mut changes)?;
        }
        for link in &plan.links {
            Self::save_link(root, link, &mut changes)?;
        }
        Ok(changes)
    }
}
