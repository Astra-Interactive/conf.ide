use crate::model::{TargetEdit, UtilFinding};
use crate::test::fake::FakeSourceFileRepository;
use crate::usecase::CheckUtilFilesUseCase;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn given_function_over_35_lines_in_util_when_checked_then_reports_complex_function() {
    let mut code = "pub(crate) fn long_util() {\n".to_owned();
    for index in 0..36 {
        code.push_str(&format!("    let x_{index} = {index};\n"));
    }
    code.push_str("}\n");
    let mut files = BTreeMap::new();
    let path = PathBuf::from("/repo/src/foo/util/long.rs");
    files.insert(path.clone(), code);
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let targets = vec![TargetEdit {
        path: "src/foo/util/long.rs".to_owned(),
        fallback_content: None,
    }];
    let findings = use_case.invoke(&PathBuf::from("/repo"), &targets);
    assert!(!findings.is_empty());
    match &findings[0] {
        UtilFinding::ComplexFunction { function_name, .. } => {
            assert_eq!("long_util", function_name);
        }
        _ => panic!("Expected ComplexFunction finding"),
    }
}

#[test]
fn given_four_nontrivial_when_arms_in_util_when_checked_then_reports_complex_function() {
    let code = "fun complexWhen(x: Int) = when (x) {\n    1 -> {\n        if (true) { println() }\n    }\n    2 -> {\n        if (true) { println() }\n    }\n    3 -> {\n        val a = 1\n        a + 1\n    }\n    4 -> {\n        val b = 2\n        b + 2\n    }\n}\n";
    let mut files = BTreeMap::new();
    let path = PathBuf::from("/repo/src/foo/util/complex.kt");
    files.insert(path.clone(), code.to_owned());
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let targets = vec![TargetEdit {
        path: "src/foo/util/complex.kt".to_owned(),
        fallback_content: None,
    }];
    let findings = use_case.invoke(&PathBuf::from("/repo"), &targets);
    assert!(!findings.is_empty());
}

#[test]
fn given_over_six_branches_in_util_when_checked_then_reports_complex_function() {
    let code = "pub(crate) fn many_branches(a: bool, b: bool, c: bool, d: bool, e: bool, f: bool, g: bool) {\n    if a && b {\n        if c || d {\n            if e {\n                if f {\n                    if g {}\n                }\n            }\n        }\n    }\n}\n";
    let mut files = BTreeMap::new();
    let path = PathBuf::from("/repo/src/foo/util/branches.rs");
    files.insert(path.clone(), code.to_owned());
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let targets = vec![TargetEdit {
        path: "src/foo/util/branches.rs".to_owned(),
        fallback_content: None,
    }];
    let findings = use_case.invoke(&PathBuf::from("/repo"), &targets);
    assert!(!findings.is_empty());
}

#[test]
fn given_over_fifteen_functions_across_util_directory_when_checked_then_reports_crowded_directory()
{
    let mut files = BTreeMap::new();
    let target_code: String = (0..8)
        .map(|index| format!("pub(crate) fn util_a_{index}() {{}}\n"))
        .collect();
    let path_a = PathBuf::from("/repo/src/foo/util/a.rs");
    files.insert(path_a.clone(), target_code);

    let sibling_code: String = (0..8)
        .map(|index| format!("pub(crate) fn util_b_{index}() {{}}\n"))
        .collect();
    let path_b = PathBuf::from("/repo/src/foo/util/b.rs");
    files.insert(path_b.clone(), sibling_code);

    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let targets = vec![TargetEdit {
        path: "src/foo/util/a.rs".to_owned(),
        fallback_content: None,
    }];
    let findings = use_case.invoke(&PathBuf::from("/repo"), &targets);
    let has_crowded = findings
        .iter()
        .any(|finding| matches!(finding, UtilFinding::CrowdedDirectory { .. }));
    assert!(has_crowded);

    let core_files: BTreeMap<PathBuf, String> = (0..16)
        .map(|index| {
            (
                PathBuf::from(format!("/repo/core/util/a_{index}.rs")),
                format!("pub(crate) fn core_a_{index}() {{}}\n"),
            )
        })
        .collect();
    let core_repo = Arc::new(FakeSourceFileRepository::new(core_files));
    let core_case = CheckUtilFilesUseCase::new(core_repo);
    let core_targets = vec![TargetEdit {
        path: "core/util/a_0.rs".to_owned(),
        fallback_content: None,
    }];
    let core_findings = core_case.invoke(&PathBuf::from("/repo"), &core_targets);
    assert!(core_findings.is_empty());
}

#[test]
fn given_missing_disk_file_when_checked_then_falls_back_to_tool_input_content() {
    let files = BTreeMap::new();
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);
    let mut fallback = "pub(crate) fn complex_fallback() {\n".to_owned();
    for index in 0..40 {
        fallback.push_str(&format!("    let x_{index} = {index};\n"));
    }
    fallback.push_str("}\n");
    let targets = vec![TargetEdit {
        path: "src/foo/util/missing.rs".to_owned(),
        fallback_content: Some(fallback),
    }];
    let findings = use_case.invoke(&PathBuf::from("/repo"), &targets);
    assert!(!findings.is_empty());
    assert!(matches!(findings[0], UtilFinding::ComplexFunction { .. }));
}

#[test]
fn given_pure_lookup_table_or_non_util_or_test_path_when_checked_then_returns_empty() {
    let files = BTreeMap::new();
    let repo = Arc::new(FakeSourceFileRepository::new(files));
    let use_case = CheckUtilFilesUseCase::new(repo);

    let mut complex_fallback = "pub(crate) fn complex() {\n".to_owned();
    for index in 0..40 {
        complex_fallback.push_str(&format!("    let x_{index} = {index};\n"));
    }
    complex_fallback.push_str("}\n");

    let targets = vec![
        TargetEdit {
            path: "src/foo/usecase/bar.rs".to_owned(),
            fallback_content: Some(complex_fallback.clone()),
        },
        TargetEdit {
            path: "src/test/foo/util/bar.kt".to_owned(),
            fallback_content: Some(complex_fallback),
        },
        TargetEdit {
            path: "src/foo/util/lookup.kt".to_owned(),
            fallback_content: Some("fun lookup(x: Int) = when (x) { 1 -> \"a\"; 2 -> \"b\"; 3 -> \"c\"; 4 -> \"d\"; 5 -> \"e\"; else -> \"f\" }\n".to_owned()),
        },
    ];
    let findings = use_case.invoke(&PathBuf::from("/repo"), &targets);
    assert!(findings.is_empty());
}
