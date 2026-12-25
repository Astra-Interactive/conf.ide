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

pub(crate) fn scan_global_options(invocation: &Invocation, home: &HomeDirectory) -> GlobalOptions {
    let words = &invocation.words;
    let mut repository = invocation.directory.clone();
    let mut overrides = invocation.overrides.clone();
    let mut index = 1;
    while let Some(option) = words.get(index).filter(|word| word.starts_with('-')) {
        let following = words.get(index + 1);
        let changed_to = following.filter(|_| option == "-C");
        if let Some(path) = changed_to {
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
        let is_assigned = ASSIGNED_PREFIXES
            .iter()
            .any(|prefix| option.starts_with(prefix));
        if !VALUE_OPTIONS.contains(&option.as_str()) && !is_assigned {
            index += 1;
            continue;
        }
        let (name, setting, width) = match option.split_once('=') {
            Some((name, setting)) => (name, setting, 1),
            None => (option.as_str(), following.map_or("", String::as_str), 2),
        };
        overrides.push(GitOverride {
            name: name.to_owned(),
            setting: setting.to_owned(),
        });
        index += width;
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
