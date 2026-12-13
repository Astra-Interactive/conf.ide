#!/bin/bash
# Links every consumer repository under the given directories to this conf.ide checkout:
#   scripts/link-consumer.sh <directory> [<directory> ...]
#
# A directory with .git is a repository; the search does not go inside a repository, nor into a
# symlinked directory, node_modules, build, target or vendor. A main checkout (.git is a directory)
# brings every worktree of it that still exists; a worktree given on its own (.git is a file) is linked
# alone; the new-feature skill links each worktree it creates that way. This checkout and its worktrees
# are skipped: they carry the files themselves.
#
# Runs the generator first, then ensures these absolute-target symlinks in each repository and worktree:
#   CLAUDE.md, AGENTS.md
#   .claude/{agents,docs,hooks,rules,skills,settings.json}
#   .codex/agents
#   .agents/{agents,rules,skills,hooks.json}
# Whatever is in the way is replaced: a stale link, a file or a directory, tracked in the consumer's
# git or not. The old AGENTS.kt.md and AGENTS.rs.md links are removed, and their lines dropped from
# the consumer's .gitignore. Then checks that each link points here and resolves, and names on stderr
# each one that does not. Idempotent; prints only what it changed; exits 1 when a link does not
# resolve or a directory holds no repository. The owner commits each consumer. Written for bash 3.2.

set -u

CONF=$(cd "$(dirname "$0")/.." && pwd)
CONF_PHYSICAL=$(cd "$CONF" && pwd -P)
LINKS="CLAUDE.md AGENTS.md .claude/agents .claude/docs .claude/hooks .claude/rules .claude/skills .claude/settings.json .codex/agents .agents/agents .agents/rules .agents/skills .agents/hooks.json"
STALE="AGENTS.kt.md AGENTS.rs.md"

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

link_repository() {
    local repo="$1" rel target path ignore
    for rel in $LINKS; do
        target="$CONF/$rel"
        path="$repo/$rel"
        [ -L "$path" ] && [ "$(readlink "$path")" = "$target" ] && continue
        rm -rf "$path"
        mkdir -p "$(dirname "$path")"
        ln -s "$target" "$path"
        echo "$repo: $rel -> $target"
    done

    for rel in $STALE; do
        path="$repo/$rel"
        if [ -L "$path" ]; then
            rm "$path"
            echo "$repo: removed $rel"
        fi
        ignore="$repo/.gitignore"
        if [ -f "$ignore" ] && grep -q -x -F "$rel" "$ignore"; then
            # grep exits 1 when no line is left, which is still a successful drop.
            if grep -v -x -F "$rel" "$ignore" > "$ignore.tmp" || [ $? -eq 1 ]; then
                mv "$ignore.tmp" "$ignore"
                echo "$repo: dropped $rel from .gitignore"
            fi
        fi
    done
}

verify_repository() {
    local repo="$1" rel path result=0
    for rel in $LINKS; do
        path="$repo/$rel"
        if [ ! -L "$path" ] || [ "$(readlink "$path")" != "$CONF/$rel" ] || [ ! -e "$path" ]; then
            echo "$repo: $rel does not resolve to $CONF/$rel" >&2
            result=1
        fi
    done
    return $result
}

[ $# -ge 1 ] || { echo "usage: $0 <directory> [<directory> ...]" >&2; exit 2; }

bash "$CONF/.claude/hooks/generate.sh" || exit 1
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
        while IFS= read -r tree; do
            link_repository "$tree"
            verify_repository "$tree" || status=1
        done < <(trees_of "$repo")
    done < <(find_repositories "$root")
    [ $found -eq 1 ] || { echo "$root: no git repositories" >&2; status=1; }
done
exit $status
