const READONLY_COMMANDS: &str = "git [ -C path ] status|log|diff|show|blame|rev-parse|ls-files without --output, git branch \
    --show-current, git symbolic-ref [--short] [one ref], git remote -v, git worktree list \
    [--porcelain|-v|-z]; gh pr view|list|checks|diff, gh issue view|list, gh run view|list, gh \
    api with GET only (no -X or --method other than GET, no -f, -F, --field, --raw-field or \
    --input); ksrc; jscpd without -c, --config, -o, --output, --baseline, --badge, --store or \
    file-writing --reporters; head, tail, wc, cut, jq, tr; sort without -o, --output or \
    --compress-program; uniq with at most one file; sed -n '<N>p' or '<N>,<M>p' [files]; awk \
    [-F sep] [-v var=value] '<program>' [files], the program without system, getline, close, \
    fflush, |, > or @; ls, cat, sleep, pwd, which, echo, true; date [+format] [-u] without -s \
    or --set; rg (without --pre or --hostname-bin), grep, and find without -exec, -execdir, \
    -ok, -okdir, -delete, -fprint, -fprint0, -fprintf or -fls; cd <git top level, written as an \
    absolute path> followed by &&";
const READONLY_SYNTAX: &str = "Options are checked after quote removal. A $NAME or ${NAME} parameter or an unquoted *, ?, \
    [ or leading ^ appears only in the arguments of echo, ls, cat, sleep, head, tail, wc, grep, \
    cut, tr, jq and which; other ${...} forms and variable assignments are not allowed, except \
    the unquoted prefix GRADLE_OPTS=-Dorg.gradle.isolated-projects=false directly before ksrc. \
    |, ||, &&, ; and newlines inside quotes do not separate commands. No $(...), backticks, \
    <(...), >(...), =(...), unquoted ( ) { }, # comment, here-document (<<) or lone &. No \
    output redirection except 2>&1, >&2 and 2>/dev/null as whole words, no tee, nothing else.";
const GRADLE_COMMANDS: &str = "; ./gradlew, and <git top level>/gradlew from a directory of its working tree, without -I, \
    --init-script, -p, --project-dir, -c, --settings-file, -b, --build-file, -g, \
    --gradle-user-home, --include-build or --project-cache-dir; ";
const CARGO_COMMANDS: &str = "; cargo [ +toolchain ] build|check|test|clippy|klibs-rules, cargo [ +toolchain ] fmt \
    --check, with no argument starting with --fix, --config, --manifest-path, --target-dir, \
    --artifact-dir, --out-dir or -Z; ";
const DOCKER_COMMANDS: &str = "; docker compose config (without -o or --output), docker compose ps, docker \
    ps|logs|inspect, docker network ls|inspect";

fn format_build_root_cd(command: &str, entry: &str) -> String {
    format!(
        "cd <build root> followed by && before {command}, the root being the git top level of this \
    repository, a worktree or another repository, written out as git -C <directory> rev-parse \
    --show-toplevel prints it, or a directory inside that working tree holding {entry}, written \
    as its physical absolute path without symlinks, . or .. or a trailing slash; quoted when it \
    holds spaces or glob characters; no other cd"
    )
}

fn format_mode_commands(mode: &str) -> String {
    match mode {
        "gradle" => {
            let build_root = format_build_root_cd("./gradlew", "an executable gradlew");
            format!("{GRADLE_COMMANDS}{build_root}")
        }
        "cargo" => {
            let build_root = format_build_root_cd("cargo", "Cargo.toml");
            format!("{CARGO_COMMANDS}{build_root}")
        }
        "docker" => DOCKER_COMMANDS.to_owned(),
        _ => String::new(),
    }
}

pub fn format_allowlist(mode: &str) -> String {
    let mode_commands = format_mode_commands(mode);
    format!("{READONLY_COMMANDS}{mode_commands}. {READONLY_SYNTAX}")
}
