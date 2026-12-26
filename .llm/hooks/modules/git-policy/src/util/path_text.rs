pub(crate) fn join_path(base: &str, name: &str) -> String {
    if name.starts_with('/') {
        return name.to_owned();
    }
    if base.is_empty() || base.ends_with('/') {
        return format!("{base}{name}");
    }
    format!("{base}/{name}")
}

pub(crate) fn split_base_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}
