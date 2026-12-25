const FREE_FORM_COMMANDS: [&str; 14] = [
    "echo", "ls", "cat", "sleep", "head", "tail", "wc", "grep", "cut", "tr", "jq", "which", "pwd",
    "true",
];
const GIT_HISTORY_COMMANDS: [&str; 7] = [
    "status",
    "log",
    "diff",
    "show",
    "blame",
    "rev-parse",
    "ls-files",
];
const GH_FIELD_OPTIONS: [&str; 3] = ["--field", "--raw-field", "--input"];
const GRADLE_REDIRECTING_OPTIONS: [&str; 7] = [
    "--init-script",
    "--project-dir",
    "--settings-file",
    "--build-file",
    "--gradle-user-home",
    "--include-build",
    "--project-cache-dir",
];
const CARGO_REFUSED_OPTIONS: [&str; 7] = [
    "--fix",
    "--config",
    "--manifest-path",
    "--target-dir",
    "--artifact-dir",
    "--out-dir",
    "-Z",
];
const AWK_REFUSED_FRAGMENTS: [&str; 7] = ["system", "getline", "close", "fflush", "|", ">", "@"];

pub(crate) fn is_free_form_command(name: &str) -> bool {
    FREE_FORM_COMMANDS.contains(&name)
}

fn starts_with_any(word: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|prefix| word.starts_with(prefix))
}

fn has_prefixed(arguments: &[&str], prefixes: &[&str]) -> bool {
    arguments.iter().any(|word| starts_with_any(word, prefixes))
}

fn has_short_option(word: &str, letters: &str) -> bool {
    let Some(cluster) = word.strip_prefix('-') else {
        return false;
    };
    let has_letter = cluster.chars().any(|letter| letters.contains(letter));
    has_letter && !cluster.starts_with('-')
}

fn is_longer_option(word: &str) -> bool {
    word.starts_with('-') && word.chars().count() > 1
}

fn is_git_output_option(word: &str) -> bool {
    if word == "--ours" || word.starts_with("--output-indicator-") {
        return false;
    }
    word.starts_with("--ou")
}

fn is_readonly_symbolic_ref(options: &[&str]) -> bool {
    let mut dashed = options.iter().filter(|word| word.starts_with('-'));
    let has_refused_option = dashed.any(|word| *word != "--short");
    let reference_count = options.iter().filter(|word| !word.starts_with('-')).count();
    !has_refused_option && reference_count <= 1
}

fn is_readonly_worktree(options: &[&str]) -> bool {
    let ["list", flags @ ..] = options else {
        return false;
    };
    flags
        .iter()
        .all(|flag| matches!(*flag, "--porcelain" | "-v" | "--verbose" | "-z"))
}

fn is_readonly_git(arguments: &[&str]) -> bool {
    let command = match arguments {
        ["-C", directory, command @ ..] if !directory.is_empty() && !directory.starts_with('-') => {
            command
        }
        ["-C", ..] => return false,
        command => command,
    };
    let [subcommand, options @ ..] = command else {
        return false;
    };
    match *subcommand {
        name if GIT_HISTORY_COMMANDS.contains(&name) => {
            !options.iter().copied().any(is_git_output_option)
        }
        "branch" => options == ["--show-current"],
        "symbolic-ref" => is_readonly_symbolic_ref(options),
        "remote" => options == ["-v"],
        "worktree" => is_readonly_worktree(options),
        _ => false,
    }
}

fn is_gh_field_option(word: &str) -> bool {
    let name = word.split_once('=').map_or(word, |split| split.0);
    GH_FIELD_OPTIONS.contains(&name)
}

fn is_readonly_gh_api(options: &[&str]) -> bool {
    let mut words = options.iter().copied();
    while let Some(word) = words.next() {
        if is_gh_field_option(word) {
            return false;
        }
        let method = if let Some(method) = word.strip_prefix("--method=") {
            Some(method)
        } else if word == "--method" {
            Some(words.next().unwrap_or_default())
        } else if has_short_option(word, "fF") {
            return false;
        } else if has_short_option(word, "X") {
            let attached = word.split_once('X').map(|split| split.1);
            match attached {
                Some("") | None => Some(words.next().unwrap_or_default()),
                Some(method) => Some(method),
            }
        } else {
            None
        };
        if method.is_some_and(|method| method != "GET" && method != "get") {
            return false;
        }
    }
    true
}

fn is_readonly_gh(arguments: &[&str]) -> bool {
    match arguments {
        ["pr", "view" | "list" | "checks" | "diff", ..]
        | ["issue", "view" | "list", ..]
        | ["run", "view" | "list", ..] => true,
        ["api", options @ ..] => is_readonly_gh_api(options),
        _ => false,
    }
}

fn is_readonly_sort(arguments: &[&str]) -> bool {
    !arguments
        .iter()
        .any(|word| starts_with_any(word, &["--o", "--co"]) || has_short_option(word, "o"))
}

fn is_readonly_uniq(arguments: &[&str]) -> bool {
    let mut words = arguments.iter().copied();
    let mut reads_options = true;
    let mut operand_count = 0;
    while let Some(word) = words.next() {
        if reads_options {
            match word {
                "--" => {
                    reads_options = false;
                    continue;
                }
                "-f" | "-s" | "-w" | "--skip-fields" | "--skip-chars" | "--check-chars" => {
                    words.next();
                    continue;
                }
                option if is_longer_option(option) => continue,
                _ => {}
            }
        }
        operand_count += 1;
    }
    operand_count <= 1
}

fn is_line_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_print_range(script: &str) -> bool {
    let Some(range) = script.strip_suffix('p') else {
        return false;
    };
    match range.split_once(',') {
        Some((first, last)) => is_line_number(first) && (last == "$" || is_line_number(last)),
        None => is_line_number(range),
    }
}

fn is_readonly_sed(arguments: &[&str]) -> bool {
    let ["-n", script, files @ ..] = arguments else {
        return false;
    };
    is_print_range(script) && !has_prefixed(files, &["-"])
}

fn is_readonly_awk(arguments: &[&str]) -> bool {
    let mut words = arguments;
    loop {
        match words {
            ["--", rest @ ..] => {
                words = rest;
                break;
            }
            ["-F" | "-v", rest @ ..] => words = rest.get(1..).unwrap_or_default(),
            [option, rest @ ..] if starts_with_any(option, &["-F", "-v"]) => words = rest,
            [option, ..] if option.starts_with('-') => return false,
            _ => break,
        }
    }
    let [program, operands @ ..] = words else {
        return false;
    };
    let is_refused_program = AWK_REFUSED_FRAGMENTS
        .iter()
        .any(|fragment| program.contains(fragment));
    !is_refused_program && !operands.iter().copied().any(is_longer_option)
}

fn is_readonly_date(arguments: &[&str]) -> bool {
    arguments.iter().all(|word| {
        if word.starts_with("--s") {
            return false;
        }
        word.starts_with('+') || (word.starts_with('-') && !has_short_option(word, "s"))
    })
}

fn is_readonly_find(arguments: &[&str]) -> bool {
    if has_prefixed(arguments, &["-exec", "-ok", "-fprint"]) {
        return false;
    }
    !arguments
        .iter()
        .any(|word| matches!(*word, "-delete" | "-fls"))
}

fn is_toolchain(word: &str) -> bool {
    let Some(name) = word.strip_prefix('+') else {
        return false;
    };
    let has_only_name_symbols = name
        .chars()
        .all(|symbol| symbol.is_ascii_alphanumeric() || matches!(symbol, '.' | '_' | '-'));
    has_only_name_symbols && !name.is_empty()
}

fn is_readonly_cargo(arguments: &[&str]) -> bool {
    let command = match arguments {
        [toolchain, command @ ..] if toolchain.starts_with('+') => {
            if !is_toolchain(toolchain) {
                return false;
            }
            command
        }
        command => command,
    };
    let [subcommand, options @ ..] = command else {
        return false;
    };
    if has_prefixed(options, &CARGO_REFUSED_OPTIONS) {
        return false;
    }
    match *subcommand {
        "build" | "check" | "test" | "clippy" | "klibs-rules" => true,
        "fmt" => options.contains(&"--check"),
        _ => false,
    }
}

fn is_docker_output_option(word: &str) -> bool {
    if word == "--output" || word.starts_with("--output=") {
        return true;
    }
    has_short_option(word, "o")
}

fn is_readonly_docker(arguments: &[&str]) -> bool {
    match arguments {
        ["compose", "config", options @ ..] => {
            !options.iter().copied().any(is_docker_output_option)
        }
        ["compose", "ps", ..] | ["network", "ls" | "inspect", ..] => true,
        [command, ..] => matches!(*command, "ps" | "logs" | "inspect"),
        [] => false,
    }
}

pub(crate) fn is_readonly_call(name: &str, arguments: &[&str]) -> bool {
    match name {
        "git" => is_readonly_git(arguments),
        "gh" => is_readonly_gh(arguments),
        "ksrc" => true,
        "sort" => is_readonly_sort(arguments),
        "uniq" => is_readonly_uniq(arguments),
        "sed" => is_readonly_sed(arguments),
        "awk" => is_readonly_awk(arguments),
        "date" => is_readonly_date(arguments),
        "rg" => !has_prefixed(arguments, &["--pre", "--hostname-bin"]),
        "find" => is_readonly_find(arguments),
        "cargo" => is_readonly_cargo(arguments),
        "docker" => is_readonly_docker(arguments),
        _ => false,
    }
}

pub(crate) fn is_readonly_gradle(arguments: &[&str]) -> bool {
    arguments.iter().all(|word| {
        if starts_with_any(word, &GRADLE_REDIRECTING_OPTIONS) {
            return false;
        }
        starts_with_any(word, &["--", "-D", "-P"]) || !has_short_option(word, "Ipcbg")
    })
}
