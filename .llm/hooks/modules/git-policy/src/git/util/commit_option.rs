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

fn check_forbidden_commit_option(argument: &str) -> Result<(), DenialReason> {
    if argument == "-a" || argument == "--all" {
        return Err(DenialReason::CommitEverything);
    }
    if argument == "--author" || argument.starts_with("--author=") {
        return Err(DenialReason::Author);
    }
    Ok(())
}

fn check_next_skipped(argument: &str) -> Result<bool, DenialReason> {
    if VALUE_OPTIONS.contains(&argument) {
        return Ok(true);
    }
    let Some(letters) = find_letter_cluster(argument) else {
        return Ok(false);
    };
    let found = letters
        .char_indices()
        .find(|(_, letter)| "amFCct".contains(*letter));
    match found {
        Some((_, 'a')) => Err(DenialReason::CommitEverything),
        Some((position, _)) => Ok(position + 1 == letters.len()),
        None => Ok(false),
    }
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
        check_forbidden_commit_option(argument)?;
        if argument == "--amend" {
            is_amend = true;
        } else {
            is_skipped = check_next_skipped(argument)?;
        }
    }
    Ok(is_amend)
}
