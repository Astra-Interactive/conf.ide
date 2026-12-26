use crate::model::SourceLanguage;
use std::path::{Path, PathBuf};

const IGNORED_DIRECTORIES: [&str; 4] = ["test", "tests", "testFixtures", "fixture"];

fn collect_directory_segments(path: &str) -> Vec<&str> {
    let normalized = path.trim();
    let segments: Vec<&str> = normalized
        .split(['/', '\\'])
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() <= 1 {
        return Vec::new();
    }
    segments[..segments.len() - 1].to_vec()
}

pub(crate) fn find_source_language(path: &str) -> Option<SourceLanguage> {
    if path.ends_with(".kt") {
        return Some(SourceLanguage::Kotlin);
    }
    if path.ends_with(".rs") {
        return Some(SourceLanguage::Rust);
    }
    None
}

pub(crate) fn find_util_language(path: &str) -> Option<SourceLanguage> {
    let language = find_source_language(path)?;
    let directories = collect_directory_segments(path);
    let is_in_util = directories.contains(&"util");
    let is_ignored = directories
        .iter()
        .any(|segment| IGNORED_DIRECTORIES.contains(segment));
    (is_in_util && !is_ignored).then_some(language)
}

pub(crate) fn is_core_util_path(path: &str) -> bool {
    let directories = collect_directory_segments(path);
    let is_direct = directories.windows(2).any(|pair| pair == ["core", "util"]);
    let is_rust_root = directories
        .windows(3)
        .any(|triple| triple == ["core", "src", "util"]);
    is_direct || is_rust_root
}

pub(crate) fn resolve_target_path(working_directory: &Path, path: &str) -> PathBuf {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        return candidate.to_path_buf();
    }
    working_directory.join(candidate)
}
