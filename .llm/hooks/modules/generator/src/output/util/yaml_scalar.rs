pub(crate) fn quote_text(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub(crate) fn format_description(value: &str) -> String {
    if value.contains(": ") {
        quote_text(value)
    } else {
        value.to_owned()
    }
}
