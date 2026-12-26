use crate::model::DenialReason;

const VALUE_OPTIONS: [&str; 16] = [
    "-m",
    "-F",
    "-C",
    "-c",
    "-t",
    "--message",
    "--file",
    "--reuse-message",
    "--reedit-message",
    "--template",
    "--date",
    "--cleanup",
    "--fixup",
    "--squash",
    "--trailer",
    "--pathspec-from-file",
];

fn find_letter_cluster(argument: &str) -> Option<&str> {
    let letters = argument.strip_prefix('-')?;
    let is_cluster = letters.chars().all(|letter| letter.is_ascii_alphabetic());
    (!letters.is_empty() && is_cluster).then_some(letters)
}

pub(crate) fn scan_for_amend(arguments: &[String]) -> Result<bool, DenialReason> {
    let mut is_amend = false;
    let mut is_skipped = false;
    for argument in arguments {
        if is_skipped {
            is_skipped = false;
            continue;
        }
        if argument == "--" {
            break;
        }
        if argument == "-a" || argument == "--all" {
            return Err(DenialReason::CommitEverything);
        }
        if argument == "--author" || argument.starts_with("--author=") {
            return Err(DenialReason::Author);
        }
        if argument == "--amend" {
            is_amend = true;
        } else if VALUE_OPTIONS.contains(&argument.as_str()) {
            is_skipped = true;
        } else if let Some(letters) = find_letter_cluster(argument) {
            let found = letters
                .char_indices()
                .find(|(_, letter)| "amFCct".contains(*letter));
            match found {
                Some((_, 'a')) => return Err(DenialReason::CommitEverything),
                Some((position, _)) => is_skipped = position + 1 == letters.len(),
                None => {}
            }
        }
    }
    Ok(is_amend)
}
