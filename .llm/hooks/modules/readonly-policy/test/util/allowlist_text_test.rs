use crate::util::format_allowlist;

#[test]
fn given_research_mode_when_allowlist_formatted_then_mentions_readonly_jscpd() {
    let text = format_allowlist("research");
    assert!(text.contains("jscpd"));
    assert!(text.contains("--output"));
    assert!(text.contains("--reporters"));
    assert!(text.contains("-c"));
    assert!(text.contains("--config"));
}
