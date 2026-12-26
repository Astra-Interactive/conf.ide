use crate::git::model::GlobalOptions;
use crate::model::{GitOverride, HomeDirectory, Invocation};
use crate::util::join_path;

const VALUE_OPTIONS: [&str; 6] = [
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--super-prefix",
    "--config-env",
];

const ASSIGNED_PREFIXES: [&str; 4] = [
    "--git-dir=",
    "--work-tree=",
    "--namespace=",
    "--config-env=",
];

fn is_override_option(option: &str) -> bool {
    let is_assigned = ASSIGNED_PREFIXES
        .iter()
        .any(|prefix| option.starts_with(prefix));
    VALUE_OPTIONS.contains(&option) || is_assigned
}

fn build_override(option: &str, following: Option<&String>) -> GitOverride {
    let (name, setting) = match option.split_once('=') {
        Some((name, setting)) => (name, setting),
        None => (option, following.map_or("", String::as_str)),
    };
    GitOverride {
        name: name.to_owned(),
        setting: setting.to_owned(),
    }
}

pub(crate) fn scan_global_options(invocation: &Invocation, home: &HomeDirectory) -> GlobalOptions {
    let words = &invocation.words;
    let mut repository = invocation.directory.clone();
    let mut overrides = invocation.overrides.clone();
    let mut index = 1;
    while let Some(option) = words.get(index).filter(|word| word.starts_with('-')) {
        let following = words.get(index + 1);
        if let Some(path) = following.filter(|_| option == "-C") {
            if path.contains(['$', '`', '{', '}', '*', '?', '[', ']', '~', '^']) {
                overrides.push(GitOverride {
                    name: "-C".to_owned(),
                    setting: path.clone(),
                });
            }
            repository = join_path(&repository, &home.expand(path));
            index += 2;
            continue;
        }
        if !is_override_option(option) {
            index += 1;
            continue;
        }
        overrides.push(build_override(option, following));
        index += usize::from(!option.contains('=')) + 1;
    }
    GlobalOptions {
        repository,
        overrides,
        subcommand_index: index,
    }
}

pub(crate) fn has_command_line_alias(overrides: &[GitOverride]) -> bool {
    overrides
        .iter()
        .filter(|setting| setting.name == "-c" || setting.name == "--config-env")
        .any(|setting| {
            let assigned = setting.setting.split_once('=');
            let key = assigned.map_or(setting.setting.as_str(), |(key, _)| key);
            let key = key.to_lowercase();
            ["alias.", "include.", "includeif."]
                .iter()
                .any(|prefix| key.starts_with(prefix))
        })
}
