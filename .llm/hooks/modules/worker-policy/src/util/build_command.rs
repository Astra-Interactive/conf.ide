const GRADLE_INFO_ARGUMENTS: [&str; 5] = ["--version", "-v", "--help", "-h", "-?"];
const CARGO_VALUE_OPTIONS: [&str; 5] = ["--color", "--config", "-Z", "-C", "--explain"];
const CARGO_BUILD_COMMANDS: [&str; 12] = [
    "build",
    "b",
    "check",
    "c",
    "test",
    "t",
    "clippy",
    "klibs-rules",
    "run",
    "r",
    "bench",
    "nextest",
];

pub(crate) fn is_gradle_build(words: &[String]) -> bool {
    let Some((program, arguments)) = words.split_first() else {
        return false;
    };
    let is_gradle = program == "gradle" || program == "gradlew" || program.ends_with("/gradlew");
    let asks_information = arguments
        .iter()
        .all(|argument| GRADLE_INFO_ARGUMENTS.contains(&argument.as_str()));
    is_gradle && (arguments.is_empty() || !asks_information)
}

pub(crate) fn is_cargo_build(arguments: &[String]) -> bool {
    let mut rest = arguments;
    if rest.first().is_some_and(|word| word.starts_with('+')) {
        rest = rest.get(1..).unwrap_or_default();
    }
    while let Some(option) = rest.first().filter(|word| word.starts_with('-')) {
        let length = if CARGO_VALUE_OPTIONS.contains(&option.as_str()) {
            2
        } else {
            1
        };
        rest = rest.get(length..).unwrap_or_default();
    }
    let Some((command, options)) = rest.split_first() else {
        return false;
    };
    if CARGO_BUILD_COMMANDS.contains(&command.as_str()) {
        return true;
    }
    command == "fmt" && options.iter().any(|option| option == "--check")
}
