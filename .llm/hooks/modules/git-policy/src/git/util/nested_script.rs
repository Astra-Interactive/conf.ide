use crate::shell::util::quote_words;

pub(crate) fn collect_rebase_scripts(arguments: &[String]) -> Vec<String> {
    let mut scripts = Vec::new();
    for (index, argument) in arguments.iter().enumerate() {
        let is_separate = argument == "-x" || argument == "--exec";
        let following = arguments.get(index + 1).filter(|_| is_separate);
        let joined = argument.strip_prefix("-x");
        let attached = joined.filter(|script| !script.is_empty());
        if let Some(script) = following {
            scripts.push(script.clone());
        } else if let Some(script) = argument.strip_prefix("--exec=") {
            scripts.push(script.to_owned());
        } else if let Some(script) = attached {
            scripts.push(script.to_owned());
        }
    }
    scripts
}

pub(crate) fn find_trigger_script(subcommand: &str, arguments: &[String]) -> Option<String> {
    let is_submodule = subcommand == "submodule";
    let trigger = if is_submodule { "foreach" } else { "run" };
    let start = arguments.iter().position(|argument| argument == trigger)?;
    let rest: Vec<String> = arguments[start + 1..]
        .iter()
        .filter(|argument| !argument.starts_with('-'))
        .cloned()
        .collect();
    if is_submodule {
        return Some(rest.join(" "));
    }
    Some(quote_words(&rest))
}
