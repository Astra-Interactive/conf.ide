use crate::model::GlobError;
use regex::Regex;

fn translate_glob(rest: &str, open_braces: usize) -> Option<String> {
    let Some(symbol) = rest.chars().next() else {
        return (open_braces == 0).then(String::new);
    };
    if let Some(after) = rest.strip_prefix("**/") {
        let translated = translate_glob(after, open_braces)?;
        return Some(format!("(?:.*/)?{translated}"));
    }
    if let Some(after) = rest.strip_prefix("**") {
        let translated = translate_glob(after, open_braces)?;
        return Some(format!(".*{translated}"));
    }
    let is_braced = open_braces > 0;
    let piece = match symbol {
        '*' => "[^/]*".to_owned(),
        '?' => "[^/]".to_owned(),
        '{' => "(?:".to_owned(),
        '}' if is_braced => ")".to_owned(),
        ',' if is_braced => "|".to_owned(),
        _ => regex::escape(symbol.encode_utf8(&mut [0; 4])),
    };
    let depth = match symbol {
        '{' => open_braces + 1,
        '}' if is_braced => open_braces - 1,
        _ => open_braces,
    };
    let translated = translate_glob(&rest[symbol.len_utf8()..], depth)?;
    Some(format!("{piece}{translated}"))
}

pub(crate) fn compile_glob(glob: &str) -> Result<Regex, GlobError> {
    let Some(expression) = translate_glob(glob, 0) else {
        return Err(GlobError::Unbalanced {
            glob: glob.to_owned(),
        });
    };
    Regex::new(&format!(r"\A{expression}\z")).map_err(|error| GlobError::Pattern {
        source: error.into(),
    })
}
