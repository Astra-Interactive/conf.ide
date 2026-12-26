use std::path::Path;

pub(crate) fn find_relative_path(path: &Path, base: &Path) -> Option<String> {
    let path_text = path.to_string_lossy();
    let base_text = base.to_string_lossy();
    if path_text == base_text {
        return Some(".".to_owned());
    }
    let below_base = path_text.strip_prefix(&*base_text)?;
    below_base.strip_prefix('/').map(str::to_owned)
}
