#!/bin/bash
# Regenerates the files that are not in git: .claude/rules and .agents/rules from .claude/docs,
# .codex/agents and .agents/agents from .claude/agents, plus .agents/skills and .agents/hooks.json.
# Runs at session start and from scripts/link-consumer.sh. Resolves its physical path, so a consumer
# repository whose .claude/hooks is a symlink regenerates the conf.ide checkout.

set -u

HOOKS=$(cd "$(dirname "$0")" && pwd -P)
CONF=$(cd "$HOOKS/../.." && pwd)

python3 "$CONF/.claude/hooks/generate-rules.py" || exit 1
python3 "$CONF/scripts/generate-agents.py" || exit 1

mkdir -p "$CONF/.agents" || exit 1
if [ ! -L "$CONF/.agents/skills" ] || [ "$(readlink "$CONF/.agents/skills")" != "../.claude/skills" ]; then
    rm -rf "$CONF/.agents/skills"
    ln -s "../.claude/skills" "$CONF/.agents/skills" || exit 1
fi

HOOKS_SRC="$CONF/.claude/hooks/agy-hooks.json"
HOOKS_DST="$CONF/.agents/hooks.json"
if [ ! -f "$HOOKS_DST" ] || ! cmp -s "$HOOKS_SRC" "$HOOKS_DST"; then
    TMP="$HOOKS_DST.$$"
    cp "$HOOKS_SRC" "$TMP" && mv "$TMP" "$HOOKS_DST" || { rm -f "$TMP"; exit 1; }
fi
