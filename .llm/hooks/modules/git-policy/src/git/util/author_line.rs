use crate::util::StrExt;

pub(crate) fn find_author_email(lines: &[String]) -> Option<String> {
    let line = lines.iter().find(|line| line.starts_with("author "))?;
    let after_name = line
        .rsplit_once('<')
        .map_or(line.as_str(), |(_, after)| after);
    let email = after_name
        .split_once('>')
        .map_or(after_name, |(email, _)| email);
    Some(email.strip_spaces().to_lowercase())
}
