use crate::model::SourceLanguage;
use crate::util::{find_util_language, is_core_util_path};

#[test]
fn given_kotlin_util_path_when_filtered_then_returns_kotlin() {
    let result = find_util_language("src/foo/util/bar.kt");
    assert_eq!(Some(SourceLanguage::Kotlin), result);
}

#[test]
fn given_leading_util_rust_path_when_filtered_then_returns_rust() {
    let result = find_util_language("util/bar.rs");
    assert_eq!(Some(SourceLanguage::Rust), result);
}

#[test]
fn given_non_util_path_when_filtered_then_returns_none() {
    assert_eq!(None, find_util_language("src/foo/usecase/bar.rs"));
    assert_eq!(None, find_util_language("src/foo/utility/bar.kt"));
    assert_eq!(None, find_util_language("src/foo/util.rs"));
    assert_eq!(None, find_util_language("src/foo/util/bar.md"));
}

#[test]
fn given_test_and_fixture_util_paths_when_filtered_then_returns_none() {
    assert_eq!(None, find_util_language("src/test/foo/util/bar.kt"));
    assert_eq!(None, find_util_language("tests/foo/util/bar.rs"));
    assert_eq!(None, find_util_language("src/testFixtures/foo/util/bar.kt"));
    assert_eq!(None, find_util_language("fixture/foo/util/bar.rs"));
}

#[test]
fn given_core_util_path_when_checked_then_exempt() {
    assert!(is_core_util_path("core/util/foo.kt"));
    assert!(is_core_util_path("modules/core/src/util/bar.rs"));
    assert!(!is_core_util_path("modules/billing/src/util/bar.rs"));
    assert!(!is_core_util_path("modules/core/src/settings/util/bar.rs"));
}
