#!/usr/bin/env python3
"""Generates .claude/rules/{kotlin,rust,code,xml}.md and .agents/rules/*.md as conditional pointers, plus one rule
per document that declares its own paths.

The documents in .claude/docs are the source of truth; the generated directories are not in git.
AGENTS.md owns loading conditions and .claude/docs owns the rule bodies. Claude Code loads
.claude/rules/*.md when a matching path is read or edited; Antigravity loads .agents/rules/*.md via
`trigger: glob`; Codex uses AGENTS.md directly.
A document that opens with a `paths:` frontmatter becomes <rules>/<document name> with those paths and
the document's body, and its group's pointer line names those paths. Generated files no longer produced are deleted.
Every markdown document under .claude/docs must be linked from AGENTS.md by its repository path, or the run fails.
generate.sh runs this at session start; a write is a temp file renamed over the target.
"""

import os
import re
import sys
import tempfile
from pathlib import Path
from typing import Optional

ROOT = Path(__file__).resolve().parent.parent.parent
DOCS = ROOT / ".claude" / "docs"
NAVIGATION = DOCS / "navigation"
DOC_RULES = DOCS / "rules"
ARCHITECTURE = DOCS / "architecture"
RULES = ROOT / ".claude" / "rules"
AGY_RULES = ROOT / ".agents" / "rules"
GENERATOR = ".claude/hooks/generate-rules.py"
HEADER = f"# Generated from AGENTS.md by {GENERATOR}; edit the index and rerun.\n"
FRONTMATTER = re.compile(r'\A---\npaths:\n((?:  - "[^"\n]+"\n)+)---\n')

CODE_DOCS = ("clean-code.md", "arch-package.md", "arch-domain.md", "arch-context.md", "codebase-memory.md", "tests.md",
             "comments.md")

GROUPS = {
    "kotlin": (["**/*.{kt,kts}"], lambda p: p.name.endswith(".kt.md")),
    "rust": (["**/*.rs", "**/Cargo.toml"], lambda p: p.name.endswith(".rs.md")),
    "code": (["**/*.{kt,kts,rs}", "**/Cargo.toml"], lambda p: p.name in CODE_DOCS),
    "xml": (["**/*.xml"], lambda p: p.name == "xmlstarlet.md"),
}

GROUP_DESCRIPTIONS = {
    "kotlin": "Pointers to Kotlin architecture, clean-code and navigation rules.",
    "rust": "Pointers to Rust architecture, clean-code and navigation rules.",
    "code": "Pointers to shared code, architecture, testing and comment rules.",
    "xml": "Pointers to XML editing and validation rules.",
}


def frontmatter(paths: list[str]) -> list[str]:
    return ["---\n", "paths:\n", *(f'  - "{pattern}"\n' for pattern in paths), "---\n"]


def expand_braces(pattern: str) -> list[str]:
    match = re.search(r"\{([^{}]+)\}", pattern)
    if not match:
        return [pattern]
    prefix, suffix = pattern[:match.start()], pattern[match.end():]
    expanded = []
    for option in match.group(1).split(","):
        expanded.extend(expand_braces(prefix + option + suffix))
    return expanded


def yaml_quote(value: str) -> str:
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def agy_frontmatter(paths: list[str], description: str) -> list[str]:
    globs = ", ".join(pattern for raw in paths for pattern in expand_braces(raw))
    return [
        "---\n",
        "trigger: glob\n",
        f"globs: {yaml_quote(globs)}\n",
        f"description: {yaml_quote(description)}\n",
        "---\n",
    ]


def own_paths(doc: Path) -> Optional[list[str]]:
    text = doc.read_text()
    if not text.startswith("---\n"):
        return None
    match = FRONTMATTER.match(text)
    if not match:
        raise ValueError(f"{doc.relative_to(ROOT)}: frontmatter must be only a paths list of quoted globs")
    return re.findall(r'"([^"\n]+)"', match.group(1))


def own_rule(doc: Path, paths: list[str]) -> str:
    text = doc.read_text()
    source = doc.relative_to(ROOT).as_posix()
    header = f"# Generated from {source} by {GENERATOR}; edit the document and rerun.\n\n"
    return "".join(frontmatter(paths)) + header + text[FRONTMATTER.match(text).end():]


def agy_own_rule(doc: Path, paths: list[str], condition: str) -> str:
    text = doc.read_text()
    source = doc.relative_to(ROOT).as_posix()
    header = f"# Generated from {source} by {GENERATOR}; edit the document and rerun.\n\n"
    return "".join(agy_frontmatter(paths, condition)) + header + text[FRONTMATTER.match(text).end():]


def pointer(doc: Path, pointers: dict[str, str], own_rules: dict[Path, list[str]]) -> str:
    line = pointers[doc.name]
    if doc not in own_rules:
        return line
    globs = ", ".join(f"`{pattern}`" for pattern in own_rules[doc])
    return f"{line.rstrip('.')}; loads automatically on {globs}."


def is_generated(rule: Path) -> bool:
    return any(line.startswith("# Generated from ") and f" by {GENERATOR};" in line
               for line in rule.read_text().splitlines())


def render(paths: list[str], docs: list[Path], pointers: dict[str, str], own_rules: dict[Path, list[str]]) -> str:
    out = frontmatter(paths)
    out.append(HEADER)
    out.append("\nRead the linked rule sources whose conditions match the task. "
               "Reuse unchanged instructions already read in this agent.\n")
    for doc in docs:
        out.append(pointer(doc, pointers, own_rules) + "\n")
    return "".join(out)


def render_agy(name: str, paths: list[str], docs: list[Path], pointers: dict[str, str],
               own_rules: dict[Path, list[str]]) -> str:
    out = agy_frontmatter(paths, GROUP_DESCRIPTIONS[name])
    out.append(HEADER)
    out.append("\nRead the linked rule sources whose conditions match the task. "
               "Reuse unchanged instructions already read in this agent.\n")
    for doc in docs:
        out.append(pointer(doc, pointers, own_rules) + "\n")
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


def main() -> int:
    index = (ROOT / "AGENTS.md").read_text()
    pointers = {}
    conditions = {}
    for line in index.splitlines():
        match = re.match(r"^- \[.*?\]\(\.claude/docs/(?:(?:navigation|rules|architecture)/)?([^/]+\.md)\) — (.+)$", line)
        if match:
            pointers[match.group(1)] = line
            conditions[match.group(1)] = match.group(2)
    linked = set(re.findall(r"\]\((\.claude/docs/[^)\s]+\.md)\)", index))
    unlinked = sorted(path for path in (doc.relative_to(ROOT).as_posix() for doc in DOCS.rglob("*.md"))
                      if path not in linked)
    for path in unlinked:
        print(f"AGENTS.md has no link to {path}", file=sys.stderr)
    if unlinked:
        return 1
    try:
        own_rules = {doc: paths for doc in sorted(DOCS.rglob("*.md")) if (paths := own_paths(doc)) is not None}
    except ValueError as error:
        print(error, file=sys.stderr)
        return 1
    group_files = {f"{name}.md" for name in GROUPS}
    names = [doc.name for doc in own_rules]
    clashes = sorted({name for name in names if name in group_files or names.count(name) > 1})
    if clashes:
        print(f"own rule names clash with a group or each other: {', '.join(clashes)}", file=sys.stderr)
        return 1
    RULES.mkdir(parents=True, exist_ok=True)
    AGY_RULES.mkdir(parents=True, exist_ok=True)
    expected = group_files | set(names)
    for directory in (RULES, AGY_RULES):
        for stale in sorted(directory.glob("*.md")):
            if stale.name not in expected and is_generated(stale):
                stale.unlink()
                print(f"removed {stale.relative_to(ROOT)}")
    for doc, paths in own_rules.items():
        target = RULES / doc.name
        if write_atomic(target, own_rule(doc, paths)):
            print(f"wrote {target.relative_to(ROOT)}")
        agy_target = AGY_RULES / doc.name
        condition = conditions.get(doc.name, f"Rules from {doc.name}")
        if write_atomic(agy_target, agy_own_rule(doc, paths, condition)):
            print(f"wrote {agy_target.relative_to(ROOT)}")
    for name, (paths, belongs) in GROUPS.items():
        docs = sorted((p for p in (*DOCS.glob("*.md"), *NAVIGATION.glob("*.md"), *DOC_RULES.glob("*.md"), *ARCHITECTURE.glob("*.md")) if belongs(p)), key=lambda p: p.name)
        if not docs:
            print(f"no documents for group {name}", file=sys.stderr)
            return 1
        missing = [doc.name for doc in docs if doc.name not in pointers]
        if missing:
            print(f"missing AGENTS.md loading conditions: {', '.join(missing)}", file=sys.stderr)
            return 1
        target = RULES / f"{name}.md"
        if write_atomic(target, render(paths, docs, pointers, own_rules)):
            print(f"wrote {target.relative_to(ROOT)}")
        agy_target = AGY_RULES / f"{name}.md"
        if write_atomic(agy_target, render_agy(name, paths, docs, pointers, own_rules)):
            print(f"wrote {agy_target.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
