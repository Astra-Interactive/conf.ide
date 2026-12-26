use crate::util::is_readonly_call;

#[test]
fn given_readonly_jscpd_commands_when_checked_then_allowed() {
    assert!(is_readonly_call(
        "jscpd",
        &[
            "--baseline-from-ref",
            "origin/main",
            "--fail-on-new-clones",
            "."
        ]
    ));
    assert!(is_readonly_call(
        "jscpd",
        &["--reporters", "console", "--min-lines", "10", "src"]
    ));
    assert!(is_readonly_call(
        "jscpd",
        &["--reporters=consoleFull,time", "--silent", "."]
    ));
    assert!(is_readonly_call(
        "jscpd",
        &["-r", "ai", "--baseline-from-ref=origin/main", "."]
    ));
    assert!(is_readonly_call(
        "jscpd",
        &["--reporters=threshold,delta", "."]
    ));
    assert!(is_readonly_call(
        "jscpd",
        &["--reporters", "console-full", "."]
    ));
}

#[test]
fn given_write_flag_jscpd_commands_when_checked_then_rejected() {
    assert!(!is_readonly_call("jscpd", &["-o", "report"]));
    assert!(!is_readonly_call("jscpd", &["--output", "report"]));
    assert!(!is_readonly_call("jscpd", &["--output=report"]));
    assert!(!is_readonly_call("jscpd", &["-so", "report"]));
    assert!(!is_readonly_call("jscpd", &["--reporters", "html"]));
    assert!(!is_readonly_call("jscpd", &["--reporters=json"]));
    assert!(!is_readonly_call("jscpd", &["--reporters", "console,xml"]));
    assert!(!is_readonly_call("jscpd", &["--reporter", "csv"]));
    assert!(!is_readonly_call("jscpd", &["--reporters=markdown"]));
    assert!(!is_readonly_call("jscpd", &["-r", "html"]));
    assert!(!is_readonly_call("jscpd", &["-rjson"]));
    assert!(!is_readonly_call("jscpd", &["--reporters"]));
    assert!(!is_readonly_call("jscpd", &["--baseline", "baseline.json"]));
    assert!(!is_readonly_call("jscpd", &["--baseline=baseline.json"]));
    assert!(!is_readonly_call("jscpd", &["--update-baseline"]));
    assert!(!is_readonly_call("jscpd", &["--write-baseline"]));
    assert!(!is_readonly_call("jscpd", &["--save-baseline"]));
    assert!(!is_readonly_call("jscpd", &["--baseline-file", "foo.json"]));
    assert!(!is_readonly_call("jscpd", &["--baseline-from-ref"]));
    assert!(!is_readonly_call("jscpd", &["--badge"]));
    assert!(!is_readonly_call("jscpd", &["--store", "leveldb"]));
    assert!(!is_readonly_call("jscpd", &["-c", ".jscpd.json"]));
    assert!(!is_readonly_call("jscpd", &["-c.jscpd.json"]));
    assert!(!is_readonly_call("jscpd", &["-sc", ".jscpd.json"]));
    assert!(!is_readonly_call("jscpd", &["--config", ".jscpd.json"]));
    assert!(!is_readonly_call("jscpd", &["--config=.jscpd.json"]));
    assert!(!is_readonly_call("jscpd", &["--baseline-from-ref-evil"]));
    assert!(!is_readonly_call(
        "jscpd",
        &["--baseline-from-ref-evil=origin/main"]
    ));
    assert!(!is_readonly_call(
        "jscpd",
        &["--baseline-from-ref", "-o", "out"]
    ));
}
