const PREFERENCES_DOMAIN: &str = "com.apple.java.util.prefs";
const SKIPPED_WORDS: [&str; 6] = ["sudo", "env", "exec", "time", "nohup", "command"];
const DOMAIN_READERS: [&str; 13] = [
    "defaults", "plutil", "cat", "less", "more", "head", "tail", "strings", "xxd", "hexdump", "od",
    "bat", "open",
];
const WINDOW_REFUSAL: &str = "BLOCKED by capture-guard: screencapture without -l<window id> records other windows; capture one window.";
const DOMAIN_REFUSAL: &str = "BLOCKED by capture-guard: the shared JVM preferences domain may only be exported to a file or imported; diff the files and print key names only.";

fn is_shell_space(symbol: char) -> bool {
    symbol.is_whitespace() && symbol != '\u{85}'
}

fn extract_command_word(segment: &str) -> &str {
    let candidates = segment.split([' ', '\t']);
    let mut unwrapped = candidates.map(|word| word.strip_prefix('(').unwrap_or(word));
    let word = unwrapped
        .find(|word| !word.is_empty() && !word.contains('=') && !SKIPPED_WORDS.contains(word));
    word.and_then(|word| word.rsplit('/').next())
        .unwrap_or_default()
}

fn has_window_option(segment: &str) -> bool {
    segment.match_indices('-').any(|found| {
        let (before, option) = segment.split_at(found.0);
        let starts_word = before.chars().next_back().is_none_or(is_shell_space);
        let mut letters = option.chars().skip(1).take_while(char::is_ascii_alphabetic);
        starts_word && letters.any(|letter| letter == 'l')
    })
}

fn strip_spaces(text: &str) -> Option<&str> {
    let stripped = text.trim_start_matches(is_shell_space);
    (stripped.len() < text.len()).then_some(stripped)
}

fn find_transfer_length(text: &str) -> Option<usize> {
    let command = text.strip_prefix("defaults")?;
    let verb = strip_spaces(command)?;
    let exported = verb.strip_prefix("export");
    let operands = exported.or_else(|| verb.strip_prefix("import"))?;
    let domain = strip_spaces(operands)?;
    let tail = domain.strip_prefix(PREFERENCES_DOMAIN)?;
    let file = strip_spaces(tail)?;
    if file.starts_with(|first: char| first == '-' || is_shell_space(first)) || file.is_empty() {
        return None;
    }
    let rest = file.trim_start_matches(|symbol: char| !is_shell_space(symbol));
    Some(text.len() - rest.len())
}

fn strip_transfers(segment: &str) -> String {
    let mut kept = String::new();
    let mut rest = segment;
    loop {
        if let Some(length) = find_transfer_length(rest) {
            rest = rest.split_at(length).1;
            continue;
        }
        let mut symbols = rest.chars();
        let Some(symbol) = symbols.next() else {
            return kept;
        };
        kept.push(symbol);
        rest = symbols.as_str();
    }
}

fn find_segment_refusal(segment: &str) -> Option<&'static str> {
    let word = extract_command_word(segment);
    if word == "screencapture" && !has_window_option(segment) {
        return Some(WINDOW_REFUSAL);
    }
    let reads_domain = DOMAIN_READERS.contains(&word) && segment.contains(PREFERENCES_DOMAIN);
    if reads_domain && strip_transfers(segment).contains(PREFERENCES_DOMAIN) {
        return Some(DOMAIN_REFUSAL);
    }
    None
}

pub(crate) fn find_capture_refusal(command: &str) -> Option<&'static str> {
    command
        .split([';', '|', '&', '\n'])
        .find_map(find_segment_refusal)
}
