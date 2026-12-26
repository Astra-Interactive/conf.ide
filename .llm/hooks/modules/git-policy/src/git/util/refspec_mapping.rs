fn find_mapped_destination(source: &str, source_ref: &str, spec: &str) -> Option<String> {
    let (pattern, target) = spec.trim_start_matches('+').split_once(':')?;
    if target.is_empty() {
        return None;
    }
    if let Some((head, tail)) = pattern.split_once('*') {
        let after_head = source_ref.strip_prefix(head)?;
        let middle = after_head.strip_suffix(tail)?;
        return Some(target.replacen('*', middle, 1));
    }
    let is_matched = pattern == source
        || pattern == source_ref
        || source_ref.strip_prefix("refs/heads/") == Some(pattern);
    is_matched.then(|| target.to_owned())
}

pub(crate) fn collect_mapped_destinations(
    source: &str,
    source_ref: &str,
    configured: &[String],
) -> Vec<String> {
    configured
        .iter()
        .filter_map(|spec| find_mapped_destination(source, source_ref, spec))
        .collect()
}
