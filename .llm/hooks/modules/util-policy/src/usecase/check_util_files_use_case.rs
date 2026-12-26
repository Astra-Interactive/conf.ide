use crate::api::SourceFileRepository;
use crate::model::{FunctionMetrics, SourceLanguage, TargetEdit, UtilFinding};
use crate::scanner::{ComplexityScanner, TokenScanner};
use crate::util::{find_util_language, is_core_util_path, resolve_target_path};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) struct CheckUtilFilesUseCase {
    source_file_repository: Arc<dyn SourceFileRepository>,
}

impl CheckUtilFilesUseCase {
    pub(crate) fn new(source_file_repository: Arc<dyn SourceFileRepository>) -> Self {
        Self {
            source_file_repository,
        }
    }

    fn scan_file_metrics(content: &str, language: SourceLanguage) -> Vec<FunctionMetrics> {
        let tokens = TokenScanner::new(content, language).scan();
        ComplexityScanner::new(tokens, language).scan_functions()
    }

    fn resolve_file_name(path: &str) -> String {
        path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned()
    }

    fn resolve_directory_display(path: &str) -> String {
        match path.rsplit_once(['/', '\\']) {
            Some((directory, _)) if !directory.is_empty() => directory.to_owned(),
            _ => "util".to_owned(),
        }
    }

    fn collect_function_findings(file_name: &str, metrics: &[FunctionMetrics]) -> Vec<UtilFinding> {
        metrics
            .iter()
            .filter(|function| {
                function.body_lines > UtilFinding::MAX_BODY_LINES
                    || function.max_nontrivial_arms >= UtilFinding::MIN_NONTRIVIAL_ARMS
                    || function.branch_count > UtilFinding::MAX_BRANCHES
            })
            .map(|function| UtilFinding::ComplexFunction {
                file_name: file_name.to_owned(),
                function_name: function.name.clone(),
                body_lines: function.body_lines,
                max_nontrivial_arms: function.max_nontrivial_arms,
                branch_count: function.branch_count,
            })
            .collect()
    }

    fn count_directory_functions(
        &self,
        resolved_target: &Path,
        target_function_count: usize,
    ) -> usize {
        let Some(parent) = resolved_target.parent() else {
            return target_function_count;
        };
        let target_name = resolved_target.file_name();
        let sibling_count: usize = self
            .source_file_repository
            .load_directory_sources(parent)
            .into_iter()
            .filter(|source| source.path.file_name() != target_name)
            .map(|source| Self::scan_file_metrics(&source.content, source.language).len())
            .sum();
        sibling_count + target_function_count
    }

    pub(crate) fn invoke(
        &self,
        working_directory: &Path,
        targets: &[TargetEdit],
    ) -> Vec<UtilFinding> {
        let mut findings = Vec::new();
        let mut checked_directories: BTreeSet<PathBuf> = BTreeSet::new();
        for target in targets {
            let Some(language) = find_util_language(&target.path) else {
                continue;
            };
            let resolved = resolve_target_path(working_directory, &target.path);
            let disk_content = self.source_file_repository.read_text(&resolved);
            let Some(content) = disk_content
                .as_deref()
                .or(target.fallback_content.as_deref())
            else {
                continue;
            };
            let metrics = Self::scan_file_metrics(content, language);
            let file_name = Self::resolve_file_name(&target.path);
            findings.extend(Self::collect_function_findings(&file_name, &metrics));
            if is_core_util_path(&target.path) {
                continue;
            }
            let parent = resolved
                .parent()
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            if !checked_directories.insert(parent) {
                continue;
            }
            let total_functions = self.count_directory_functions(&resolved, metrics.len());
            if total_functions > UtilFinding::MAX_DIRECTORY_FUNCTIONS {
                findings.push(UtilFinding::CrowdedDirectory {
                    directory: Self::resolve_directory_display(&target.path),
                    function_count: total_functions,
                });
            }
        }
        findings
    }
}
