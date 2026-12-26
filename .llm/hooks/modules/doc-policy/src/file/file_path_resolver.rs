use crate::api::PathResolver;
use std::path::{Component, Path, PathBuf};
use std::{env, fs};

pub(crate) struct FilePathResolver;

impl FilePathResolver {
    fn append_resolved(resolved: &mut PathBuf, path: &Path, link_depth: usize) {
        for component in path.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    resolved.pop();
                }
                Component::Prefix(_) | Component::RootDir => resolved.push(component),
                Component::Normal(name) => {
                    resolved.push(name);
                    Self::follow_link(resolved, link_depth);
                }
            }
        }
    }

    fn follow_link(resolved: &mut PathBuf, link_depth: usize) {
        if link_depth >= Self::LINK_LIMIT {
            return;
        }
        let Ok(link) = fs::read_link(&resolved) else {
            return;
        };
        resolved.pop();
        Self::append_resolved(resolved, &link, link_depth + 1);
    }

    const LINK_LIMIT: usize = 40;
}

impl PathResolver for FilePathResolver {
    fn resolve_real_path(&self, path: &Path) -> PathBuf {
        let mut resolved = env::current_dir().unwrap_or_default();
        Self::append_resolved(&mut resolved, path, 0);
        resolved
    }

    fn has_entry(&self, path: &Path) -> bool {
        path.exists()
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        path.is_file()
    }
}
