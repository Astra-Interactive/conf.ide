use crate::util::split_words;
use std::collections::VecDeque;

const DROPPED_WORDS: [&str; 14] = [
    "command", "exec", "nohup", "time", "!", "{", "}", "if", "then", "else", "elif", "do", "while",
    "until",
];
const ENV_VALUE_OPTIONS: [&str; 5] = ["-u", "--unset", "-C", "--chdir", "-P"];
const TIMEOUT_VALUE_OPTIONS: [&str; 4] = ["-s", "-k", "--signal", "--kill-after"];
const NICE_VALUE_OPTIONS: [&str; 2] = ["-n", "--adjustment"];
const SUDO_VALUE_OPTIONS: [&str; 18] = [
    "-u",
    "--user",
    "-g",
    "--group",
    "-C",
    "--close-from",
    "-D",
    "--chdir",
    "-p",
    "--prompt",
    "-r",
    "--role",
    "-t",
    "--type",
    "-T",
    "--command-timeout",
    "-U",
    "--other-user",
];

fn is_name_start(symbol: char) -> bool {
    symbol.is_ascii_alphabetic() || symbol == '_'
}

fn is_assignment(word: &str) -> bool {
    let Some((name, _value)) = word.split_once('=') else {
        return false;
    };
    let starts_like_name = name.starts_with(is_name_start);
    let is_name = name
        .chars()
        .all(|symbol| symbol.is_ascii_alphanumeric() || symbol == '_');
    starts_like_name && is_name
}

fn find_value_options(wrapper: &str) -> Option<&'static [&'static str]> {
    match wrapper {
        "env" => Some(&ENV_VALUE_OPTIONS),
        "timeout" => Some(&TIMEOUT_VALUE_OPTIONS),
        "nice" => Some(&NICE_VALUE_OPTIONS),
        "sudo" => Some(&SUDO_VALUE_OPTIONS),
        _ => None,
    }
}

fn drop_options(words: &mut VecDeque<String>, value_options: &[&str], splits_strings: bool) {
    let is_option = |word: &&String| word.starts_with('-') && *word != "--";
    while let Some(option) = words.front().filter(is_option).cloned() {
        words.pop_front();
        if splits_strings && matches!(option.as_str(), "-S" | "--split-string") {
            let Some(script) = words.pop_front() else {
                continue;
            };
            for word in split_words(&script).words.into_iter().rev() {
                words.push_front(word);
            }
        } else if value_options.contains(&option.as_str()) {
            words.pop_front();
        }
    }
    if words.front().is_some_and(|word| word == "--") {
        words.pop_front();
    }
}

pub(crate) fn resolve_command_words(words: Vec<String>) -> Vec<String> {
    let mut words = VecDeque::from(words);
    while let Some(first) = words.front().cloned() {
        let name = first.as_str();
        if is_assignment(name) || DROPPED_WORDS.contains(&name) {
            words.pop_front();
        } else if let Some(value_options) = find_value_options(name) {
            words.pop_front();
            drop_options(&mut words, value_options, name == "env");
            if name == "timeout" {
                words.pop_front();
            }
        } else {
            break;
        }
    }
    words.into()
}
