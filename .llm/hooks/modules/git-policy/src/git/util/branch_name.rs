const PROTECTED_BRANCHES: [&str; 5] = ["main", "master", "dev", "develop", "release"];

pub(crate) fn find_branch_name(reference: &str) -> Option<&str> {
    let short = reference
        .strip_prefix("refs/heads/")
        .or_else(|| reference.strip_prefix("heads/"));
    match short {
        Some(name) => Some(name),
        None if reference.starts_with("refs/") => None,
        None => Some(reference),
    }
}

pub(crate) fn is_protected_branch(name: &str, heads: &[String]) -> bool {
    PROTECTED_BRANCHES.contains(&name)
        || heads.iter().any(|head| head == name)
        || name.starts_with("release/")
}
