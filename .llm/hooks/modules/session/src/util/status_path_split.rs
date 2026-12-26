pub(crate) fn split_status_paths(status: &[u8]) -> Vec<&[u8]> {
    let mut entries = status.split(|byte| *byte == 0);
    let mut paths = Vec::new();
    while let Some(entry) = entries.next() {
        if entry.len() < 4 {
            continue;
        }
        let (code, path) = entry.split_at(3);
        paths.push(path);
        let is_pair = code.iter().any(|letter| matches!(letter, b'R' | b'C'));
        if !is_pair {
            continue;
        }
        paths.extend(entries.next());
    }
    paths
}
