#!/bin/bash
# Doc gate (Claude Code only; Codex has no Write tool): an agent reads the architecture decision documents
# that govern a kind of file before it creates a file of that kind. One script, dispatched on hook_event_name.
# The documents are .claude/docs/architecture/*.md that open with a `paths:` frontmatter of quoted globs (the
# format generate-rules.py reads). They are found from this script's physical location, so a consumer
# repository whose .claude is a symlink uses the conf.ide checkout. Globs follow Claude Code rules: `**/`
# any directories, `*` within a segment, `?`, `{a,b}`.
# PreToolUse, Write: when tool_input.file_path does not exist yet, its path relative to the project root
#   (CLAUDE_PROJECT_DIR, else cwd; symlinks resolved) is matched against each document's globs. For every
#   matching document without a marker for (session_id, agent_id or "main", document) the marker is created
#   and the Write is denied (exit 2, reason on stderr) naming those documents; the same Write repeated
#   passes. One deny per (session, agent, document).
# PostToolUse, Read: the read file's matching documents get their marker (the path rule loaded them), and so
#   does a document that is itself the file read.
# SessionStart with source compact or clear: the session's markers are deleted, since the documents left
#   the context.
# Markers are <scratch>/docgate-<session_id>/<agent>--<document>, scratch.sh as in asked-marker.sh.
# Fails open: any error, a missing jq or python3, unparseable input, a path outside the project, a directory
# that is not a git repository exits 0. Only a Write of a new matching file is ever blocked.
# Written for bash 3.2.

INPUT=$(cat)
command -v jq > /dev/null 2>&1 || exit 0
command -v python3 > /dev/null 2>&1 || exit 0
field() { printf '%s' "$INPUT" | jq -r "$1 // empty" 2> /dev/null; }
safe() { printf '%s' "$1" | tr -c 'A-Za-z0-9._-' '_'; }

EVENT=$(field .hook_event_name)
SESSION=$(field .session_id)
[ -z "$EVENT" ] || [ -z "$SESSION" ] && exit 0
SESSION=$(safe "$SESSION")
AGENT=$(field .agent_id)
AGENT=$(safe "${AGENT:-main}")
CWD=$(field .cwd)
[ -d "$CWD" ] || CWD=.

SCRATCH=$(bash "$(dirname "$0")/scratch.sh" "$CWD") || exit 0
STATE="$SCRATCH/docgate-$SESSION"

HOOKS=$(cd "$(dirname "$0")" && pwd -P) || exit 0
CONF=$(cd "$HOOKS/../.." && pwd -P) || exit 0

# Prints the file's path relative to the project root, then the repository-relative path of each
# architecture document that governs it. Mode "write" matches the globs; "read" also matches a document read itself.
matching() {
    python3 - "$1" "$2" "$CONF" "$CWD" "${CLAUDE_PROJECT_DIR:-}" << 'PY'
import os
import re
import sys
from pathlib import Path

mode, target, conf, cwd, project = sys.argv[1:6]
FRONTMATTER = re.compile(r'\A---\npaths:\n((?:  - "[^"\n]+"\n)+)---\n')
DOCS = Path(conf) / ".claude" / "docs" / "architecture"


def to_regex(glob):
    out, depth, i = [], 0, 0
    while i < len(glob):
        if glob.startswith("**/", i):
            out.append("(?:.*/)?")
            i += 3
            continue
        if glob.startswith("**", i):
            out.append(".*")
            i += 2
            continue
        char = glob[i]
        if char == "*":
            out.append("[^/]*")
        elif char == "?":
            out.append("[^/]")
        elif char == "{":
            out.append("(?:")
            depth += 1
        elif char == "}" and depth:
            out.append(")")
            depth -= 1
        elif char == "," and depth:
            out.append("|")
        else:
            out.append(re.escape(char))
        i += 1
    if depth:
        raise ValueError(glob)
    return re.compile("".join(out) + r"\Z")


if not os.path.isabs(target):
    target = os.path.join(cwd, target)
real = os.path.realpath(target)
relative = None
for root in (project, cwd):
    if not root:
        continue
    base = os.path.realpath(root)
    if real == base or real.startswith(base + os.sep):
        relative = os.path.relpath(real, base)
        break

found = []
for doc in sorted(DOCS.glob("*.md")):
    try:
        text = doc.read_text()
        match = FRONTMATTER.match(text)
        if not match:
            continue
        globs = re.findall(r'"([^"\n]+)"', match.group(1))
        hit = relative is not None and any(to_regex(glob).match(relative) for glob in globs)
        if mode == "read" and os.path.realpath(doc) == real:
            hit = True
        if hit:
            found.append(f".claude/docs/architecture/{doc.name}")
    except (OSError, ValueError):
        continue

if found:
    print(relative if relative is not None else os.path.basename(real))
    for path in found:
        print(path)
PY
}

# Creates the marker of each document in $2 (the output of matching, first line skipped) and, when $1 is
# "unmarked", prints the documents that had none.
mark() {
    local report="$1" first=1 line name
    while IFS= read -r line; do
        if [ "$first" = 1 ]; then
            first=0
            continue
        fi
        [ -z "$line" ] && continue
        name="$STATE/$AGENT--$(basename "$line")"
        if [ ! -e "$name" ]; then
            mkdir -p "$STATE" && : > "$name" || return 1
            [ "$report" = unmarked ] && printf '%s\n' "$line"
        fi
    done
    return 0
}

case "$EVENT" in
    SessionStart)
        case "$(field .source)" in
            compact | clear) rm -rf "$STATE" ;;
        esac
        exit 0
        ;;
    PreToolUse)
        [ "$(field .tool_name)" = Write ] || exit 0
        FILE=$(field .tool_input.file_path)
        [ -n "$FILE" ] || exit 0
        case "$FILE" in
            /*) ;;
            *) FILE="$CWD/$FILE" ;;
        esac
        [ -e "$FILE" ] && exit 0
        MATCHED=$(matching write "$FILE") || exit 0
        [ -n "$MATCHED" ] || exit 0
        RELATIVE=$(printf '%s\n' "$MATCHED" | head -n 1)
        UNMARKED=$(printf '%s\n' "$MATCHED" | mark unmarked) || exit 0
        [ -n "$UNMARKED" ] || exit 0
        LIST=$(printf '%s\n' "$UNMARKED" | paste -sd, - | sed 's/,/, /g')
        printf 'Before creating %s, read %s (decisions for this kind of file), then repeat the Write.\n' \
            "$RELATIVE" "$LIST" >&2
        exit 2
        ;;
    PostToolUse)
        [ "$(field .tool_name)" = Read ] || exit 0
        FILE=$(field .tool_input.file_path)
        [ -n "$FILE" ] || exit 0
        case "$FILE" in
            /*) ;;
            *) FILE="$CWD/$FILE" ;;
        esac
        [ -f "$FILE" ] || exit 0
        MATCHED=$(matching read "$FILE") || exit 0
        printf '%s\n' "$MATCHED" | mark quiet > /dev/null
        exit 0
        ;;
esac
exit 0
