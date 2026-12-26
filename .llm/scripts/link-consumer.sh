#!/bin/bash
# Links every consumer repository under the given directories to this conf.ide checkout:
#   .llm/scripts/link-consumer.sh <directory> [<directory> ...]
#
# A directory with .git is a repository; the search does not go inside a repository, nor into a
# symlinked directory, node_modules, build, target or vendor. A main checkout (.git is a directory)
# brings every worktree of it that still exists; a worktree given on its own (.git is a file) is linked
# alone; the new-feature skill links each worktree it creates that way. This checkout, its worktrees and
# every other conf.ide checkout (a repository that holds this script itself, not through a link) are
# skipped: each one builds its own files with install.
#
# Runs .llm/bin/generate of this checkout first, then ensures these absolute-target symlinks in each
# repository and worktree:
#   .llm/{docs,skills}, CLAUDE.md, AGENTS.md
#   .claude/{agents,skills,settings.json}
#   .codex/agents
#   .agents/{agents,rules,skills,hooks.json}
# .claude/rules gets copies: Claude Code does not load a rule with paths: through a link that leaves the
# project. A rule file that carries the generator's marker line is a copy of ours: a run refreshes it and
# removes it when its source is gone. A run is also what brings a consumer's copies up to date.
# The old .claude/docs, .claude/hooks, AGENTS.kt.md and AGENTS.rs.md links into this checkout are removed,
# with a dangling .codex/hooks.json link into it, and the AGENTS.*.md lines of the consumer's .gitignore.
# A .gitignore that lists .claude gets the other linked paths git neither ignores nor tracks.
#
# A link is replaced only when it points into this checkout, or at the same path inside another conf.ide
# checkout. A dangling link counts as such only when its target names one: a folder conf.ide or a worktree
# under conf.ide/.claude/worktrees. A file, a directory or any other link is the consumer's own: it is named
# on stderr and kept. The hooks run from this checkout by absolute path; nothing else of .llm is linked, and a
# link to the whole of it is replaced.
# Idempotent; prints only what it changed; exits 1 when a link does not resolve, a write fails or a directory
# holds no repository. The owner commits each consumer. Written for bash 3.2.

set -u

CONF=$(cd -P "$(dirname "$0")/../.." && pwd)
CONF_PHYSICAL=$(cd "$CONF" && pwd -P)
LINKS=".llm/docs .llm/skills CLAUDE.md AGENTS.md .claude/agents .claude/skills .claude/settings.json .codex/agents .agents/agents .agents/rules .agents/skills .agents/hooks.json"
OLD_LINKS=".claude/docs .claude/hooks"
STALE="AGENTS.kt.md AGENTS.rs.md"
IGNORED=".llm .agents .codex AGENTS.md CLAUDE.md"

# Prints the physical git common directory of a repository or worktree: the same for all its worktrees.
common_dir() {
    (cd "$1" && cd "$(git rev-parse --git-common-dir)" && pwd -P) 2>/dev/null
}

find_repositories() {
    local directory="$1" child
    if [ -e "$directory/.git" ]; then
        printf '%s\n' "$directory"
        return
    fi
    for child in "$directory"/*/; do
        child="${child%/}"
        [ -d "$child" ] && [ ! -L "$child" ] || continue
        case "${child##*/}" in
            node_modules | build | target | vendor) continue ;;
        esac
        find_repositories "$child"
    done
}

# Prints the repository, then, for a main checkout, each other worktree whose directory still exists.
trees_of() {
    local repo="$1" main line tree
    printf '%s\n' "$repo"
    [ -d "$repo/.git" ] || return
    main=$(cd "$repo" && pwd -P)
    git -C "$repo" worktree list --porcelain | while IFS= read -r line; do
        case "$line" in
            "worktree "*) tree="${line#worktree }" ;;
            *) continue ;;
        esac
        [ -e "$tree/.git" ] || continue
        [ "$(cd "$tree" && pwd -P)" = "$main" ] && continue
        printf '%s\n' "$tree"
    done
}

is_rules_checkout() {
    # A consumer may still link the whole .llm and see the script through it; an older checkout keeps it in scripts.
    { [ ! -L "$1/.llm" ] && [ -f "$1/.llm/scripts/link-consumer.sh" ]; } || [ -f "$1/scripts/link-consumer.sh" ]
}

keep() {
    echo "$1: $2 is the repository's own; kept" >&2
}

# Succeeds when the directory of the path inside the repository is a link: a write or a removal through it
# would land somewhere else.
behind_link() {
    case "$2" in
        */*) [ -L "$1/${2%/*}" ] ;;
        *) return 1 ;;
    esac
}

points_here() {
    [ -L "$1" ] || return 1
    case "$(readlink "$1")" in
        "$CONF"/* | "$CONF_PHYSICAL"/*) return 0 ;;
    esac
    return 1
}

replaceable() {
    local path="$1" rel="$2" target checkout
    points_here "$path" && return 0
    target=$(readlink "$path")
    case "$target" in
        /*) ;;
        *) return 1 ;;
    esac
    checkout="${target%/"$rel"}"
    [ "$checkout" != "$target" ] || return 1
    is_rules_checkout "$checkout" && return 0
    [ -e "$path" ] && return 1
    case "$checkout" in
        */conf.ide | */conf.ide/.claude/worktrees/*) return 0 ;;
    esac
    return 1
}

drop_link() {
    local repo="$1" rel="$2"
    behind_link "$repo" "$rel" && return
    points_here "$repo/$rel" || return
    rm "$repo/$rel" && echo "$repo: removed $rel"
}

# Fails when the path is not linked because something of the consumer's is there.
link_path() {
    local repo="$1" rel="$2" path="$1/$2" target="$CONF/$2"
    if behind_link "$repo" "$rel"; then
        echo "$repo: $rel is not linked: ${rel%/*} is a link; kept" >&2
        return 1
    fi
    if [ ! -L "$path" ] || [ "$(readlink "$path")" != "$target" ]; then
        if [ -L "$path" ] && replaceable "$path" "$rel"; then
            rm -f "$path"
        fi
        if [ ! -L "$path" ] && [ -e "$path" ]; then
            keep "$repo" "$rel"
            return 1
        fi
        mkdir -p "$(dirname "$path")" || { status=1; return 1; }
        # -n keeps ln from descending into a link to a directory, which another run may have just made.
        if ln -sn "$target" "$path" 2>/dev/null; then
            echo "$repo: $rel -> $target"
        elif [ "$(readlink "$path")" != "$target" ]; then
            if [ -L "$path" ]; then
                keep "$repo" "$rel"
            else
                echo "$repo: $rel could not be linked to $target" >&2
                status=1
            fi
            return 1
        fi
    fi
    if [ ! -e "$path" ]; then
        echo "$repo: $rel does not resolve to $target" >&2
        status=1
    fi
}

is_generated_rule() {
    awk '
        NR == 1 && $0 == "---" { inside = 1; next }
        inside { if ($0 == "---") inside = 0; next }
        NF { found = /^# Generated from [^ ]+ by (generate|\.claude\/hooks\/generate-rules\.py);/; exit }
        END { exit !found }
    ' "$1"
}

copy_rules() {
    local repo="$1" directory="$1/.claude/rules" source rule temporary
    if behind_link "$repo" .claude/rules; then
        echo "$repo: .claude/rules is not copied: .claude is a link; kept" >&2
        return
    fi
    if [ -L "$directory" ] && replaceable "$directory" .claude/rules; then
        rm "$directory" && echo "$repo: removed the .claude/rules link"
    fi
    if [ -L "$directory" ] || { [ -e "$directory" ] && [ ! -d "$directory" ]; }; then
        keep "$repo" .claude/rules
        return
    fi
    mkdir -p "$directory" || { status=1; return; }

    for source in "$CONF"/.claude/rules/*.md; do
        [ -f "$source" ] || continue
        rule="$directory/${source##*/}"
        if [ -L "$rule" ] || [ -e "$rule" ]; then
            if [ -L "$rule" ] || [ ! -f "$rule" ] || ! is_generated_rule "$rule"; then
                keep "$repo" ".claude/rules/${source##*/}"
                continue
            fi
            cmp -s "$source" "$rule" && continue
        fi
        temporary=$(mktemp "$directory/.rule.XXXXXX") || { status=1; continue; }
        if cat "$source" > "$temporary" && chmod 644 "$temporary" && mv "$temporary" "$rule"; then
            echo "$repo: copied .claude/rules/${source##*/}"
        else
            rm -f "$temporary"
            status=1
        fi
    done

    for rule in "$directory"/*.md; do
        [ -f "$rule" ] && [ ! -L "$rule" ] || continue
        [ -e "$CONF/.claude/rules/${rule##*/}" ] && continue
        is_generated_rule "$rule" || continue
        rm "$rule" && echo "$repo: removed .claude/rules/${rule##*/}"
    done
}

drop_ignore_line() {
    local repo="$1" rel="$2" ignore="$1/.gitignore" link temporary
    [ ! -e "$repo/$rel" ] && [ ! -L "$repo/$rel" ] || return
    [ -f "$ignore" ] && grep -q -x -F "$rel" "$ignore" || return
    while [ -L "$ignore" ]; do
        link=$(readlink "$ignore")
        case "$link" in
            /*) ignore="$link" ;;
            *) ignore="${ignore%/*}/$link" ;;
        esac
    done
    temporary=$(mktemp "${ignore%/*}/.gitignore.XXXXXX") || { status=1; return; }
    # The copy carries the file's mode to the rename.
    if cp -p "$ignore" "$temporary"; then
        grep -v -x -F "$rel" "$ignore" > "$temporary"
        # grep exits 1 when no line is left, which is still a successful drop.
        if [ $? -le 1 ] && ! grep -q -x -F "$rel" "$temporary" && mv -f "$temporary" "$ignore"; then
            echo "$repo: dropped $rel from .gitignore"
            return
        fi
    fi
    rm -f "$temporary"
    echo "$repo: could not drop $rel from .gitignore" >&2
    status=1
}

add_ignore_lines() {
    local repo="$1" ignore="$1/.gitignore" rel
    [ -f "$ignore" ] && [ ! -L "$ignore" ] || return
    grep -q -x -E '/?\.claude/?' "$ignore" || return
    for rel in $IGNORED; do
        [ -e "$repo/$rel" ] || continue
        case "$rel" in
            *.md) points_here "$repo/$rel" || continue ;;
        esac
        git -C "$repo" check-ignore -q "$rel" && continue
        [ -z "$(git -C "$repo" ls-files -- "$rel")" ] || continue
        if [ -n "$(tail -c 1 "$ignore")" ]; then
            echo >> "$ignore" || { status=1; return; }
        fi
        echo "$rel" >> "$ignore" || { status=1; return; }
        echo "$repo: added $rel to .gitignore"
    done
}

link_repository() {
    local repo="$1" rel
    if [ -L "$repo/.llm" ] && replaceable "$repo/.llm" .llm; then
        rm "$repo/.llm" && echo "$repo: removed the .llm link"
    fi
    for rel in $LINKS; do
        link_path "$repo" "$rel"
    done
    copy_rules "$repo"

    for rel in $OLD_LINKS; do
        drop_link "$repo" "$rel"
    done
    [ -e "$repo/.codex/hooks.json" ] || drop_link "$repo" .codex/hooks.json
    for rel in $STALE; do
        drop_link "$repo" "$rel"
        drop_ignore_line "$repo" "$rel"
    done
    add_ignore_lines "$repo"
}

[ $# -ge 1 ] || { echo "usage: $0 <directory> [<directory> ...]" >&2; exit 2; }

GENERATE="$CONF/.llm/bin/generate"
if [ ! -x "$GENERATE" ]; then
    echo "$GENERATE is missing; build it first:" >&2
    echo "  cargo run --release --manifest-path \"$CONF/.llm/hooks/Cargo.toml\" --bin generate -- install" >&2
    exit 1
fi
"$GENERATE" || exit 1
CONF_COMMON=$(common_dir "$CONF")

status=0
for directory in "$@"; do
    root=$(cd "$directory" 2>/dev/null && pwd) || { echo "$directory: not a directory" >&2; status=1; continue; }
    found=0
    while IFS= read -r repo; do
        found=1
        [ "$(cd "$repo" && pwd -P)" = "$CONF_PHYSICAL" ] && continue
        common=$(common_dir "$repo")
        [ -n "$common" ] && [ "$common" = "$CONF_COMMON" ] && continue
        if is_rules_checkout "$repo" || is_rules_checkout "${common%/.git}"; then
            echo "$repo: a conf.ide checkout of its own; skipped" >&2
            continue
        fi
        while IFS= read -r tree; do
            link_repository "$tree"
        done < <(trees_of "$repo")
    done < <(find_repositories "$root")
    [ $found -eq 1 ] || { echo "$root: no git repositories" >&2; status=1; }
done
exit $status
