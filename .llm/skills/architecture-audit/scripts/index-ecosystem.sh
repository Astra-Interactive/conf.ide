#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $(basename "$0") <git-root>" >&2
    echo "Locate local Astra-Interactive ecosystem clones (klibs.*, AstraLibs, rules-architecture)" >&2
    echo "under <git-root> and index them into codebase-memory-mcp." >&2
}

encode_repo_payload() {
    local path="$1"
    if command -v python3 >/dev/null 2>&1; then
        python3 -c 'import json, sys; print(json.dumps({"repo_path": sys.argv[1]}))' "$path"
    else
        local escaped
        escaped="${path//\\/\\\\}"
        escaped="${escaped//\"/\\\"}"
        printf '{"repo_path":"%s"}\n' "$escaped"
    fi
}

shell_single_quote() {
    local value="$1"
    printf "'%s'" "${value//\'/\'\\\'\'}"
}

if [[ $# -ne 1 ]]; then
    usage
    exit 2
fi

GIT_ROOT="$1"
if [[ ! -d "$GIT_ROOT" ]]; then
    echo "Error: directory not found: $GIT_ROOT" >&2
    exit 2
fi

GIT_ROOT="$(cd "$GIT_ROOT" && pwd)"

REPOS=()
repo_count=0
while IFS= read -r repo_dir; do
    base="$(basename "$repo_dir")"
    if [[ "$base" == "klibs.kdi" ]]; then
        continue
    fi
    if [[ -e "$repo_dir/.git" ]]; then
        REPOS+=("$repo_dir")
        repo_count=$((repo_count + 1))
    fi
done < <(
    find "$GIT_ROOT" -maxdepth 3 \
        \( -name .git -o -name .claude -o -name worktrees -o -name target -o -name build -o -name node_modules \) -prune -o \
        -type d \( -name 'klibs.*' -o -name 'AstraLibs' -o -name 'astralibs' -o -name 'rules-architecture' \) -print \
        | sort -u
)

if [[ "$repo_count" -eq 0 ]]; then
    echo "No local ecosystem repositories (klibs.*, AstraLibs, rules-architecture) found under: $GIT_ROOT"
    exit 0
fi

echo "Found ${repo_count} ecosystem repository(ies) under $GIT_ROOT:"
for repo in ${REPOS[@]+"${REPOS[@]}"}; do
    echo "  - $repo"
done

if ! command -v codebase-memory-mcp >/dev/null 2>&1; then
    echo ""
    echo "codebase-memory-mcp binary not found in PATH. Call index_repository via MCP for each payload:"
    for repo in ${REPOS[@]+"${REPOS[@]}"}; do
        payload="$(encode_repo_payload "$repo")"
        echo "  index_repository $payload"
    done
    exit 0
fi

echo ""
indexed=0
deferred=()
deferred_count=0
for repo in ${REPOS[@]+"${REPOS[@]}"}; do
    payload="$(encode_repo_payload "$repo")"
    if codebase-memory-mcp cli index_repository "$payload" >/dev/null 2>&1; then
        echo "Indexed: $repo"
        indexed=$((indexed + 1))
    else
        echo "CLI indexing deferred (daemon lock or CLI unavailable): $repo"
        deferred+=("$repo")
        deferred_count=$((deferred_count + 1))
    fi
done

if [[ "$deferred_count" -gt 0 ]]; then
    echo ""
    echo "Run these commands once the MCP server is reachable (or invoke via MCP tool):"
    for repo in ${deferred[@]+"${deferred[@]}"}; do
        payload="$(encode_repo_payload "$repo")"
        echo "  codebase-memory-mcp cli index_repository $(shell_single_quote "$payload")"
    done
fi

echo ""
echo "Summary: ${indexed}/${repo_count} indexed directly, ${deferred_count} deferred."
