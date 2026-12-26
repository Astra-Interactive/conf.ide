use crate::shell::util::{is_shell, quote_words};
use crate::util::{StrExt, split_base_name};
use serde_json::Value;

pub(crate) fn format_argument_list(arguments: &[Value]) -> String {
    let parts: Vec<String> = arguments
        .iter()
        .map(|argument| match argument {
            Value::String(text) => text.clone(),
            Value::Null => "None".to_owned(),
            Value::Bool(true) => "True".to_owned(),
            Value::Bool(false) => "False".to_owned(),
            other => other.to_string(),
        })
        .collect();
    if let [program, flag, script] = parts.as_slice() {
        let is_shell_program = is_shell(split_base_name(program));
        if is_shell_program && flag.has_short_letter('c') {
            return script.clone();
        }
    }
    quote_words(&parts)
}
