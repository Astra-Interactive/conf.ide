use crate::util::collect_edit_targets;
use serde_json::json;

#[test]
fn given_write_payload_when_targets_collected_then_extracts_path_and_content() {
    let input = json!({
        "file_path": "src/foo/util/bar.rs",
        "content": "pub(crate) fn bar() {}\n"
    });
    let targets = collect_edit_targets(Some("write_file"), Some(&input));
    assert_eq!(1, targets.len());
    assert_eq!("src/foo/util/bar.rs", targets[0].path);
    assert_eq!(
        Some("pub(crate) fn bar() {}\n".to_owned()),
        targets[0].fallback_content
    );
}

#[test]
fn given_edit_and_multiedit_payloads_when_targets_collected_then_extracts_path_and_fallback() {
    let input = json!({
        "file_path": "src/foo/util/bar.kt",
        "edits": [{"new_string": "a"}, {"new_string": "b"}]
    });
    let targets = collect_edit_targets(Some("edit_file"), Some(&input));
    assert_eq!(1, targets.len());
    assert_eq!("src/foo/util/bar.kt", targets[0].path);
    assert_eq!(Some("a\nb".to_owned()), targets[0].fallback_content);
}

#[test]
fn given_apply_patch_payload_when_targets_collected_then_extracts_added_updated_and_moved_files() {
    let patch_text = "*** Add File: src/foo/util/a.rs\n+pub(crate) fn a() {}\n*** Update File: src/foo/util/b.rs\n*** Move to: src/foo/util/c.rs\n+pub(crate) fn c() {}\n-pub(crate) fn removed() {}\n*** Delete File: src/foo/util/old.rs\n*** End Patch\n";
    let input = json!({
        "patch": patch_text
    });
    let targets = collect_edit_targets(Some("apply_patch"), Some(&input));
    assert_eq!(2, targets.len());
    assert_eq!("src/foo/util/a.rs", targets[0].path);
    assert_eq!("src/foo/util/c.rs", targets[1].path);
    let content = targets[1].fallback_content.as_deref().unwrap_or_default();
    assert!(content.contains("fn c()"));
    assert!(!content.contains("removed"));
}
