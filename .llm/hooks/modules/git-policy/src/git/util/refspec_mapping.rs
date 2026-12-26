pub(crate) fn collect_mapped_destinations(
    source: &str,
    source_ref: &str,
    configured: &[String],
) -> Vec<String> {
    let mut found = Vec::new();
    for spec in configured {
        let Some((pattern, target)) = spec.trim_start_matches('+').split_once(':') else {
            continue;
        };
        if target.is_empty() {
            continue;
        }
        if let Some((head, tail)) = pattern.split_once('*') {
            let after_head = source_ref.strip_prefix(head);
            if let Some(middle) = after_head.and_then(|after| after.strip_suffix(tail)) {
                found.push(target.replacen('*', middle, 1));
            }
        } else {
            let is_full_name = pattern == source || pattern == source_ref;
            if is_full_name || source_ref.strip_prefix("refs/heads/") == Some(pattern) {
                found.push(target.to_owned());
            }
        }
    }
    found
}
