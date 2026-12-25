"""Compare a local plugin YAML file with the reference copy shipped inside the plugin's jar.

Usage: python3 -I yaml_key_diff.py <reference.yml> <local.yml>
Flattens both trees to dotted keys (a.b.c), lists are leaf values, and prints three sections:
missing (in the reference, not local), dead (local, not in the reference) and differing values.
Exits 0 when the key sets match, 1 when a key is missing or dead, 2 on a usage or parse error.
Needs PyYAML; reads both files with safe_load and writes nothing.
"""

import sys

import yaml


def flatten(node, prefix, out):
    if isinstance(node, dict) and node:
        for key, value in node.items():
            flatten(value, f"{prefix}.{key}" if prefix else str(key), out)
    elif prefix or not isinstance(node, dict):
        out[prefix] = node
    return out


def load(path):
    with open(path, encoding="utf-8") as file:
        return flatten(yaml.safe_load(file) or {}, "", {})


def section(title, lines):
    print(f"## {title} ({len(lines)})")
    for line in lines:
        print(line)
    print()


def main(argv):
    if len(argv) != 3:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    try:
        reference = load(argv[1])
        local = load(argv[2])
    except (OSError, yaml.YAMLError) as error:
        print(f"cannot read: {error}", file=sys.stderr)
        return 2
    missing = sorted(key for key in reference if key not in local)
    dead = sorted(key for key in local if key not in reference)
    differing = sorted(key for key in reference if key in local and reference[key] != local[key])
    section("missing locally", missing)
    section("dead locally", dead)
    section("differing", [f"{key}: {reference[key]!r} -> {local[key]!r}" for key in differing])
    return 1 if missing or dead else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
