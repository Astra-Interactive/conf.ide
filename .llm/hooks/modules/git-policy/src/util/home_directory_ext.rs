use crate::model::HomeDirectory;

impl HomeDirectory {
    pub(crate) fn expand(&self, path: &str) -> String {
        let Some(after_tilde) = path.strip_prefix('~') else {
            return path.to_owned();
        };
        let user_end = after_tilde.find('/').unwrap_or(after_tilde.len());
        let (user, rest) = after_tilde.split_at(user_end);
        let is_own = user.is_empty() || self.user.as_deref() == Some(user);
        let Some(directory) = self.path.as_deref().filter(|_| is_own) else {
            return path.to_owned();
        };
        let expanded = format!("{}{rest}", directory.trim_end_matches('/'));
        if expanded.is_empty() {
            return "/".to_owned();
        }
        expanded
    }
}
