#!/usr/bin/env python3
"""Generates .codex/agents/*.toml and .agents/agents/*.md from .claude/agents/*.md.

The markdown agents are the source of truth; the generated directories are not in git. The SessionStart
hook .claude/hooks/generate.sh runs this (and .claude/hooks/generate-rules.py for the rules) at every
session start and scripts/link-consumer.sh runs it before linking a repository.
Codex and Antigravity have no per-agent hooks, so the guards a Claude agent gets from its
frontmatter (block-edits.sh, readonly-guard.sh, tools) are written into instructions as
text. The allowlist below mirrors .claude/hooks/readonly-guard.sh; change both together.
"""

from __future__ import annotations

import os
import re
import sys
import tempfile
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:
    tomllib = None

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / ".claude" / "agents"
TARGET = ROOT / ".codex" / "agents"
AGY_TARGET = ROOT / ".agents" / "agents"
HEADER = "# Generated from .claude/agents/{name}.md by scripts/generate-agents.py; edit the .md and rerun.\n"

MODELS = {
    "opus": "gpt-6-astra",
    "claude-opus-5-5": "gpt-6-astra",
    "claude-fable-5-1": "gpt-6-astra",
    "sonnet": "gpt-6.1-sol",
    "haiku": "gpt-6-luna",
    "inherit": None,
}

AGY_MODELS = {
    "opus": "inherit",
    "claude-opus-5-5": "inherit",
    "claude-fable-5-1": "inherit",
    "sonnet": "pro",
    "haiku": "flash_lite",
    "inherit": "inherit",
}

AGY_NATIVE_TOOLS = {
    "Read": ["read_file"],
    "Glob": ["read_file"],
    "Grep": ["read_file"],
    "Edit": ["edit_file"],
    "MultiEdit": ["edit_file"],
    "Write": ["write_file"],
    "Bash": ["run_command", "manage_task"],
    "WebSearch": ["search_web"],
    "WebFetch": ["search_web"],
    "Agent": ["invoke_subagent", "manage_subagents"],
    "SendMessage": ["send_message"],
}

AGY_DEFAULT_NATIVE_TOOLS = [
    "read_file",
    "edit_file",
    "write_file",
    "run_command",
    "manage_task",
    "search_web",
    "invoke_subagent",
    "manage_subagents",
    "send_message",
]

AGY_TOOL_NAMES = {
    "Read": "read_file",
    "Edit": "edit_file",
    "Write": "write_file",
    "MultiEdit": "edit_file",
    "Bash": "run_command",
    "LSP": "LSP / MCP code navigation tools",
    "WebSearch": "search_web",
    "WebFetch": "web fetch",
    "Agent": "invoke_subagent / manage_subagents, for the helpers the helper ownership policy in subagents.md "
             "gives this agent and no other role",
    "SendMessage": "send_message to its helpers",
}

READONLY_COMMANDS = (
    "git [ -C path ] status|log|diff|show|blame|rev-parse|ls-files without --output, git branch --show-current, "
    "git symbolic-ref [--short] [one ref], git remote -v, git worktree list [--porcelain|-v|-z]; "
    "gh pr view|list|checks|diff, gh issue view|list, gh run view|list, gh api with GET only (no -X or --method "
    "other than GET, no -f, -F, --field, --raw-field or --input); ksrc; head, tail, wc, cut, jq, tr; sort without "
    "-o, --output or --compress-program; uniq with at most one file; sed -n '<N>p' or '<N>,<M>p' [files]; "
    "awk [-F sep] [-v var=value] '<program>' [files], the program without system, getline, close, fflush, |, > "
    "or @; ls, pwd, which, echo, true; date [+format] [-u] without -s or --set"
)
READONLY_SYNTAX = (
    "Options are checked after quote removal. A $NAME or ${NAME} parameter or an unquoted *, ?, [ or leading ^ "
    "appears only in the arguments of echo, ls, head, tail, wc, grep, cut, tr, jq and which; other ${...} forms "
    "and variable assignments are not allowed, except the unquoted prefix "
    "GRADLE_OPTS=-Dorg.gradle.isolated-projects=false directly before ksrc. "
    "|, ||, &&, ; and newlines inside quotes do not separate commands. "
    "No $(...), backticks, <(...), >(...), =(...), unquoted ( ) { }, # comment, here-document (<<) or lone &. "
    "No output redirection except 2>&1 and >&2 as whole words, no tee, nothing else."
)
BUILD_ROOT_CD = (
    "cd <build root> only directly before && {command}, the root being the git top level of this repository, "
    "a worktree or another repository, written out as git -C <directory> rev-parse --show-toplevel prints it, "
    "or a directory inside that working tree holding {entry}, written as its physical absolute path without "
    "symlinks, . or .. or a trailing slash; quoted when it holds spaces or glob characters; no other cd"
)
READONLY_MODES = {
    "research": "",
    "gradle": "; ./gradlew, and <git top level>/gradlew from a directory of its working tree, without -I, "
    "--init-script, -p, --project-dir, -c, --settings-file, -b, --build-file, -g, --gradle-user-home, "
    "--include-build or --project-cache-dir; "
    + BUILD_ROOT_CD.format(command="./gradlew", entry="an executable gradlew")
    + "; rg (without --pre or --hostname-bin) and grep",
    "cargo": "; cargo [ +toolchain ] build|check|test|clippy|klibs-rules, cargo [ +toolchain ] fmt --check, with no "
    "argument starting with --fix, --config, --manifest-path, --target-dir, --artifact-dir, --out-dir or -Z; "
    + BUILD_ROOT_CD.format(command="cargo", entry="Cargo.toml")
    + "; rg (without --pre or --hostname-bin) and grep",
    "docker": "; docker compose config (without -o or --output), docker compose ps, docker ps|logs|inspect, "
    "docker network ls|inspect",
    "docs": "; rg (without --pre or --hostname-bin), grep, and find without -exec, -execdir, -ok, -okdir, "
    "-delete, -fprint, -fprint0, -fprintf or -fls",
}

TOOL_NAMES = {
    "Read": "file reads",
    "Edit": "apply_patch",
    "Write": "apply_patch",
    "MultiEdit": "apply_patch",
    "Bash": "shell",
    "LSP": "the lsp MCP server",
    "WebSearch": "web search",
    "WebFetch": "web fetch",
    "Agent": "the multi-agent tools (spawn_agent, wait_agent, send_message, followup_task, list_agents, "
             "interrupt_agent), for the helpers the helper ownership policy in subagents.md "
             "gives this agent and no other role",
    "SendMessage": "messages to its helpers",
}
MCP_SERVERS = {
    "codebase-memory-mcp": "codebase-memory-mcp",
    "claude_ai_Atlassian_Rovo": "atlassian",
}


def split_frontmatter(text: str) -> tuple[str, str]:
    match = re.match(r"\A---\n(.*?)\n---\n(.*)\Z", text, re.DOTALL)
    if not match:
        raise ValueError("no frontmatter")
    return match.group(1), match.group(2)


def top_level_fields(frontmatter: str) -> dict[str, str]:
    fields = {}
    for line in frontmatter.splitlines():
        match = re.match(r"^([A-Za-z]+):\s*(.*)$", line)
        if match:
            fields[match.group(1)] = unquote(match.group(2).strip())
    return fields


def unquote(value: str) -> str:
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        inner = value[1:-1]
        return inner.replace('\\"', '"') if value[0] == '"' else inner
    return value


def tool_scope(tools: str, tool_names: dict[str, str] = TOOL_NAMES) -> str:
    plain, servers = [], {}
    for tool in [t.strip() for t in tools.split(",") if t.strip()]:
        match = re.match(r"^mcp__([^_].*?)__(.+)$", tool)
        if match:
            server = MCP_SERVERS.get(match.group(1), match.group(1))
            servers.setdefault(server, []).append(match.group(2))
        else:
            name = tool_names.get(tool, tool)
            if name not in plain:
                plain.append(name)
    parts = plain + [f"{server} ({', '.join(names)})" for server, names in servers.items()]
    return ", ".join(parts)


def agy_tool_config(tools: str) -> tuple[list[str], bool]:
    """Returns (native Antigravity tools, inherit_mcp) for an agent's Claude tool declaration.

    Omitting `tools:` in Antigravity falls back to a minimal read-only default set, so every
    generated agent declares its mapped native tools explicitly and enables `inheritMcp: true`
    when MCP or LSP tools are declared.
    """
    raw = [t.strip() for t in tools.split(",") if t.strip()]
    if not raw:
        return list(AGY_DEFAULT_NATIVE_TOOLS), True
    inherit_mcp = any(t.startswith("mcp__") or t == "LSP" for t in raw)
    mapped: list[str] = []
    for tool in raw:
        for native in AGY_NATIVE_TOOLS.get(tool, ()):
            if native not in mapped:
                mapped.append(native)
    return mapped, inherit_mcp


def guards(fields: dict[str, str], frontmatter: str, *, edit_tool: str = "apply_patch",
           tool_names: dict[str, str] = TOOL_NAMES) -> list[str]:
    lines = []
    if "block-edits.sh" in frontmatter:
        lines.append(
            f"- You do not create, edit, delete or move files. {edit_tool} is off limits; "
            "you report, and another agent applies."
        )
    mode = re.search(r"readonly-guard\.sh\"?\s+(\w+)", frontmatter)
    if mode:
        extra = READONLY_MODES.get(mode.group(1), "")
        lines.append(
            "- The shell is for inspection only. Allowed commands: "
            f"{READONLY_COMMANDS}{extra}. {READONLY_SYNTAX}"
        )
    if "tools" in fields:
        lines.append(
            f"- Tool scope: {tool_scope(fields['tools'], tool_names)}. Use nothing outside this scope, "
            "even when the harness offers more."
        )
    skills = fields.get("skills")
    if skills:
        names = ", ".join(s.strip() for s in skills.strip("[]").split(","))
        lines.append(f"- Skills to use: {names} (installed under .agents/skills).")
    return lines


def yaml_string(value: str) -> str:
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def render_agy(name: str, fields: dict[str, str], frontmatter: str, body: str) -> str:
    model = fields.get("model", "inherit")
    if model not in AGY_MODELS:
        raise ValueError(f"unknown model {model!r}")
    guard_lines = guards(
        fields,
        frontmatter,
        edit_tool="write_file and edit_file",
        tool_names=AGY_TOOL_NAMES,
    )
    instructions = body.strip() + "\n"
    if guard_lines:
        instructions = (
            "Antigravity runs this subagent without per-agent hooks. The guards below are instructions "
            "and they bind you all the same:\n\n" + "\n".join(guard_lines) + "\n\n" + instructions
        )
    out = [
        "---\n",
        f"name: {name}\n",
        f"description: {yaml_string(fields['description'])}\n",
        f"model: {AGY_MODELS[model]}\n",
        "mainAgent: false\n",
        "subagent: true\n",
    ]
    native_tools, inherit_mcp = agy_tool_config(fields.get("tools", ""))
    if inherit_mcp:
        out.append("inheritMcp: true\n")
    if native_tools:
        out.append("tools:\n")
        for tool in native_tools:
            out.append(f"  - {tool}\n")
    out.append("---\n")
    out.append(f"<!-- Generated from .claude/agents/{name}.md by scripts/generate-agents.py; edit the .md and rerun. -->\n\n")
    out.append(instructions)
    return "".join(out)


def write_atomic(target: Path, content: str) -> bool:
    if target.exists() and target.read_text() == content:
        return False
    fd, tmp = tempfile.mkstemp(dir=target.parent, prefix=f".{target.name}.", suffix=".tmp")
    with os.fdopen(fd, "w") as handle:
        handle.write(content)
    os.chmod(tmp, 0o644)
    os.replace(tmp, target)
    return True


def toml_string(value: str) -> str:
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def render(name: str, fields: dict[str, str], frontmatter: str, body: str) -> str:
    model = fields.get("model", "inherit")
    if model not in MODELS:
        raise ValueError(f"unknown model {model!r}")
    guard_lines = guards(fields, frontmatter)
    instructions = body.strip() + "\n"
    if guard_lines:
        instructions = (
            "Codex runs this agent in the parent's sandbox. The guards below are instructions, "
            "not a sandbox, and they bind you all the same:\n\n" + "\n".join(guard_lines) + "\n\n" + instructions
        )
    if "'''" in instructions:
        raise ValueError("body contains ''' which cannot be embedded in a TOML literal string")
    out = [HEADER.format(name=name)]
    out.append(f"name = {toml_string(name)}\n")
    out.append(f"description = {toml_string(fields['description'])}\n")
    if MODELS[model]:
        out.append(f"model = {toml_string(MODELS[model])}\n")
    if "effort" in fields:
        out.append(f"model_reasoning_effort = {toml_string(fields['effort'])}\n")
    out.append(f"developer_instructions = '''\n{instructions}'''\n")
    tools = fields.get("tools", "")
    if tools and "Bash" not in [t.strip() for t in tools.split(",")]:
        out.append("\n[features]\nshell_tool = false\n")
    return "".join(out)


def main() -> int:
    TARGET.mkdir(parents=True, exist_ok=True)
    AGY_TARGET.mkdir(parents=True, exist_ok=True)
    generated = set()
    agy_generated = set()
    for source in sorted(SOURCE.glob("*.md")):
        frontmatter, body = split_frontmatter(source.read_text())
        fields = top_level_fields(frontmatter)
        name = fields["name"]
        content = render(name, fields, frontmatter, body)
        if tomllib is not None:
            tomllib.loads(content)
        target = TARGET / f"{name}.toml"
        if write_atomic(target, content):
            print(f"wrote {target.relative_to(ROOT)}")
        generated.add(target)

        agy_content = render_agy(name, fields, frontmatter, body)
        agy_target = AGY_TARGET / f"{name}.md"
        if write_atomic(agy_target, agy_content):
            print(f"wrote {agy_target.relative_to(ROOT)}")
        agy_generated.add(agy_target)
    for stale in TARGET.glob("*.toml"):
        if stale not in generated and stale.read_text().startswith("# Generated from .claude/agents/"):
            stale.unlink()
            print(f"removed {stale.relative_to(ROOT)}")
    for stale in AGY_TARGET.glob("*.md"):
        if stale not in agy_generated and "<!-- Generated from .claude/agents/" in stale.read_text():
            stale.unlink()
            print(f"removed {stale.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
