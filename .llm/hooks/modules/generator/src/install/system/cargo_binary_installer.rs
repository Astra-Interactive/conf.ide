use crate::install::api::BinaryInstaller;
use crate::install::model::InstallError;
use serde_json::Value;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::time::SystemTime;

pub(crate) struct CargoBinaryInstaller;

impl CargoBinaryInstaller {
    fn build_binaries(hooks_directory: &Path) -> Result<Vec<PathBuf>, InstallError> {
        let output = Command::new("cargo")
            .args(["build", "--release"])
            .arg("--message-format=json-render-diagnostics")
            .current_dir(hooks_directory)
            .stderr(Stdio::inherit())
            .output()
            .map_err(|error| InstallError::Start {
                program: "cargo".to_owned(),
                source: Box::new(error),
            })?;
        if !output.status.success() {
            return Err(InstallError::Build);
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter_map(|message| message["executable"].as_str().map(PathBuf::from))
            .collect())
    }

    fn list_instances(hooks_directory: &Path) -> Result<Vec<String>, InstallError> {
        let directory = hooks_directory.join("instances");
        let to_error = |error: std::io::Error| InstallError::List {
            path: directory.clone(),
            source: Box::new(error),
        };
        let mut names = Vec::new();
        for entry in fs::read_dir(&directory).map_err(to_error)? {
            let entry = entry.map_err(to_error)?;
            if entry.path().join("Cargo.toml").is_file() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    fn stage_binary(
        executable: &Path,
        temporary: &Path,
        built_at: SystemTime,
    ) -> Result<(), std::io::Error> {
        fs::copy(executable, temporary)?;
        fs::File::options()
            .write(true)
            .open(temporary)?
            .set_modified(built_at)
    }

    fn find_modified(path: &Path) -> Result<Option<SystemTime>, InstallError> {
        match fs::metadata(path).and_then(|metadata| metadata.modified()) {
            Ok(modified) => Ok(Some(modified)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(InstallError::List {
                path: path.to_path_buf(),
                source: Box::new(error),
            }),
        }
    }

    fn find_newest_source(hooks_directory: &Path) -> Result<Option<SystemTime>, InstallError> {
        let mut pending = vec![hooks_directory.to_path_buf()];
        let mut newest = None;
        while let Some(path) = pending.pop() {
            let to_error = |error: std::io::Error| InstallError::List {
                path: path.clone(),
                source: Box::new(error),
            };
            if path.is_dir() {
                if path.ends_with("target") {
                    continue;
                }
                for entry in fs::read_dir(&path).map_err(to_error)? {
                    pending.push(entry.map_err(to_error)?.path());
                }
                continue;
            }
            let is_source = path
                .extension()
                .is_some_and(|extension| extension == "rs" || extension == "toml")
                || path.ends_with("Cargo.lock");
            if is_source {
                newest = newest.max(Self::find_modified(&path)?);
            }
        }
        Ok(newest)
    }

    const HOOKS_DIRECTORY: &str = ".llm/hooks";
    const BINARY_DIRECTORY: &str = ".llm/bin";
}

impl BinaryInstaller for CargoBinaryInstaller {
    fn install_binaries(&self, root: &Path, built_at: SystemTime) -> Result<(), InstallError> {
        let hooks_directory = root.join(Self::HOOKS_DIRECTORY);
        let executables = Self::build_binaries(&hooks_directory)?;
        let lock_modified = Self::find_modified(&hooks_directory.join("Cargo.lock"))?;
        let stamp = lock_modified.map_or(built_at, |modified| modified.max(built_at));
        let binary_directory = root.join(Self::BINARY_DIRECTORY);
        fs::create_dir_all(&binary_directory).map_err(|error| InstallError::Copy {
            path: binary_directory.clone(),
            source: Box::new(error),
        })?;
        let mut staged = Vec::new();
        for name in Self::list_instances(&hooks_directory)? {
            let Some(executable) = executables
                .iter()
                .find(|executable| executable.file_stem().is_some_and(|stem| *stem == *name))
            else {
                return Err(InstallError::MissingBinary { name });
            };
            let temporary = binary_directory.join(format!(".{name}.{}.tmp", process::id()));
            Self::stage_binary(executable, &temporary, stamp).map_err(|error| {
                InstallError::Copy {
                    path: temporary.clone(),
                    source: Box::new(error),
                }
            })?;
            staged.push(name);
        }
        for name in staged {
            let temporary = binary_directory.join(format!(".{name}.{}.tmp", process::id()));
            let target = binary_directory.join(name);
            fs::rename(&temporary, &target).map_err(|error| InstallError::Copy {
                path: target.clone(),
                source: Box::new(error),
            })?;
        }
        Ok(())
    }

    fn run_generator(&self, root: &Path) -> Result<bool, InstallError> {
        let program = root.join(Self::BINARY_DIRECTORY).join("generate");
        let status = Command::new(&program)
            .arg("--root")
            .arg(root)
            .status()
            .map_err(|error| InstallError::Start {
                program: program.display().to_string(),
                source: Box::new(error),
            })?;
        Ok(status.success())
    }

    fn detect_outdated_binaries(&self, root: &Path) -> Result<bool, InstallError> {
        let hooks_directory = root.join(Self::HOOKS_DIRECTORY);
        if !hooks_directory.join("instances").is_dir() {
            return Ok(false);
        }
        let Some(newest_source) = Self::find_newest_source(&hooks_directory)? else {
            return Ok(false);
        };
        for name in Self::list_instances(&hooks_directory)? {
            let binary = root.join(Self::BINARY_DIRECTORY).join(name);
            if Self::find_modified(&binary)?.is_none_or(|modified| modified < newest_source) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn has_binary_directory(&self, root: &Path) -> bool {
        root.join(Self::BINARY_DIRECTORY).is_dir()
    }

    fn collect_missing_binaries(
        &self,
        root: &Path,
        names: &[String],
    ) -> Result<Vec<String>, InstallError> {
        let mut missing = Vec::new();
        for name in names {
            let binary = root.join(Self::BINARY_DIRECTORY).join(name);
            if Self::find_modified(&binary)?.is_none() {
                missing.push(name.clone());
            }
        }
        Ok(missing)
    }
}
