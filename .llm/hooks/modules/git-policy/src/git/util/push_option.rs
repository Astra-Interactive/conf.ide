use crate::git::model::PushArguments;
use crate::model::DenialReason;

const EVERY_BRANCH_OPTIONS: [&str; 4] = ["--all", "--branches", "--mirror", "--prune"];

const VALUE_OPTIONS: [&str; 6] = [
    "-o",
    "--push-option",
    "--repo",
    "--receive-pack",
    "--exec",
    "--recurse-submodules",
];

const LONG_OPTIONS: [&str; 36] = [
    "--all",
    "--branches",
    "--mirror",
    "--prune",
    "--force",
    "--force-with-lease",
    "--force-if-includes",
    "--delete",
    "--no-delete",
    "--tags",
    "--follow-tags",
    "--dry-run",
    "--porcelain",
    "--set-upstream",
    "--thin",
    "--progress",
    "--quiet",
    "--verbose",
    "--verify",
    "--atomic",
    "--signed",
    "--ipv4",
    "--ipv6",
    "--push-option",
    "--repo",
    "--receive-pack",
    "--exec",
    "--recurse-submodules",
    "--no-verify",
    "--no-thin",
    "--no-atomic",
    "--no-signed",
    "--no-force-with-lease",
    "--no-follow-tags",
    "--no-recurse-submodules",
    "--no-force-if-includes",
];

fn resolve_long_option(argument: &str) -> &str {
    let name = argument.split_once('=').map_or(argument, |(name, _)| name);
    if LONG_OPTIONS.contains(&name) {
        return name;
    }
    let mut matches = LONG_OPTIONS
        .iter()
        .filter(|option| option.starts_with(name));
    match matches.next() {
        Some(option) if matches.next().is_none() => option,
        Some(_) | None => name,
    }
}

fn check_long_option(option: &str) -> Result<(), DenialReason> {
    if option == "--force" || option == "--force-with-lease" {
        return Err(DenialReason::ForcedPush);
    }
    if option == "--receive-pack" || option == "--exec" {
        return Err(DenialReason::RemoteProgram {
            option: option.to_owned(),
        });
    }
    if EVERY_BRANCH_OPTIONS.contains(&option) {
        return Err(DenialReason::EveryBranch {
            option: option.to_owned(),
        });
    }
    Ok(())
}

fn check_refspecs(positional: &[String]) -> Result<(), DenialReason> {
    if positional.len() < 2 {
        return Err(DenialReason::UnnamedBranch);
    }
    let dynamic = ['$', '`', '{', '}', '*', '?', '[', ']', '~', '^'];
    if positional.iter().any(|spec| spec.contains(dynamic)) {
        return Err(DenialReason::DynamicRefspec);
    }
    for spec in positional.iter().skip(1) {
        if spec.starts_with('+') {
            return Err(DenialReason::ForcedPush);
        }
        if spec == ":" {
            return Err(DenialReason::MatchingRefspec);
        }
    }
    Ok(())
}

fn is_positional_argument(argument: &str, is_options_done: bool) -> bool {
    is_options_done || !argument.starts_with('-') || argument == "-"
}

fn scan_long_option(argument: &str, is_delete: &mut bool) -> Result<bool, DenialReason> {
    let option = resolve_long_option(argument);
    check_long_option(option)?;
    if option == "--delete" || option == "--no-delete" {
        *is_delete = option == "--delete";
    }
    Ok(VALUE_OPTIONS.contains(&option) && !argument.contains('='))
}

fn scan_short_options(argument: &str, is_delete: &mut bool) -> Result<bool, DenialReason> {
    let length = argument.chars().count();
    for (position, letter) in argument.chars().skip(1).enumerate() {
        if letter == 'f' {
            return Err(DenialReason::ForcedPush);
        }
        *is_delete = *is_delete || letter == 'd';
        if letter == 'o' {
            return Ok(position + 2 == length);
        }
    }
    Ok(false)
}

fn scan_option_argument(argument: &str, is_delete: &mut bool) -> Result<bool, DenialReason> {
    if argument.starts_with("--") {
        scan_long_option(argument, is_delete)
    } else {
        scan_short_options(argument, is_delete)
    }
}

pub(crate) fn parse_push_arguments(arguments: &[String]) -> Result<PushArguments, DenialReason> {
    let is_built = |argument: &String| argument.contains(['$', '`', '{', '}']);
    if arguments.iter().any(is_built) {
        return Err(DenialReason::DynamicArgument);
    }
    let mut positional = Vec::new();
    let mut is_value_pending = false;
    let mut is_options_done = false;
    let mut is_delete = false;
    for argument in arguments {
        if is_value_pending {
            is_value_pending = false;
        } else if is_positional_argument(argument, is_options_done) {
            positional.push(argument.clone());
        } else if argument == "--" {
            is_options_done = true;
        } else {
            is_value_pending = scan_option_argument(argument, &mut is_delete)?;
        }
    }
    check_refspecs(&positional)?;
    let refspecs = positional.split_off(1);
    Ok(PushArguments {
        remote: positional.concat(),
        refspecs,
        is_delete,
    })
}
