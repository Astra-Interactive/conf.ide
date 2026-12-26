# conf.ide

IDE and LLM configurations

# Installation

A fresh clone or a new worktree has no agents, skills or hooks until install has run in it (Rust 1.93 or newer):

```bash
cargo run --release --manifest-path .llm/hooks/Cargo.toml --bin generate -- install
```

It builds the hooks into `.llm/bin` and writes `.claude`, `.codex` and `.agents`, which git ignores. Claude Code and
Antigravity regenerate them at every session start; Codex does not, so run `.llm/bin/generate` for it.
`.claude/settings.json` is overwritten each time: personal settings belong in `.claude/settings.local.json`.

`.llm/scripts/link-consumer.sh <directory> [<directory> ...]` links the repositories under each directory to this
checkout. Their `.claude/rules` are copies, so run it again after the rules change. A `.gitignore` that lists `.claude`
also gets the linked paths it misses, such as `.llm`. Of `.llm` a repository gets only `docs` and `skills`; the hooks
run from this checkout.

## Updating a linked checkout

Merging the `.llm` layout removes the tracked `settings.json` and hooks: until install runs, neither this checkout
nor a linked repository has any hook. Install writes the absolute path of this checkout into the hook commands, so rerun
it after moving the checkout. Close the open sessions and run in a terminal, from this checkout, as one command line:

```bash
cargo run --release --manifest-path .llm/hooks/Cargo.toml --bin generate -- install && .llm/scripts/link-consumer.sh <directory> [<directory> ...]
```

After every pull that adds or renames a hook, run install first too.

# Layout of `.llm`

| Path | Holds |
|---|---|
| `agents/<name>/` | `AGENT.md`, the prompt, and `AGENT.yml`, the configuration of each harness |
| `skills/<name>/` | `SKILL.md`, `SKILL.yml` and supporting files |
| `docs/<group>/` | rule documents linked from `AGENTS.md`; `<name>.yml` adds path conditions |
| `harness/` | settings of one harness |
| `hooks/` | the Rust workspace of the hooks and the generator |
| `bin/` | built binaries |
| `scripts/` | `link-consumer.sh`, which links repositories to this checkout, and other tools run by hand |

- **Agent:** add `agents/<name>/AGENT.md` and `AGENT.yml`, with its `claude`, `codex` and `antigravity` sections,
  then run `.llm/bin/generate`.
- **Skill:** add `skills/<name>/SKILL.md` and `SKILL.yml` (`name`, `description`), then run `.llm/bin/generate`.
  Neither Markdown file has a frontmatter. A skill that stays local is the same two files, plus a
  `.llm/skills/<name>/` line in the file `git rev-parse --git-path info/exclude` prints.
- **Hook:** add the logic as a crate in `hooks/modules/` and the binary as a crate in `hooks/instances/<name>/` with
  a `HOOK.yml` (events, timeout, what a failure means); the two folder names differ, such as `git-policy` and
  `git-guard`. List both in `hooks/Cargo.toml`, then run `.llm/bin/generate install`.

# Gratitude
- [mattpocock](https://github.com/mattpocock) for [grilling](https://github.com/mattpocock/skills/blob/main/skills/productivity/grilling/SKILL.md)
- [mattpocock](https://github.com/mattpocock) for [handoff](https://github.com/mattpocock/skills/blob/main/skills/productivity/handoff/SKILL.md)
- [mattpocock](https://github.com/mattpocock) for [wait-what](https://github.com/mattpocock/skills/blob/main/skills/productivity/wait-what/SKILL.md)
- [mattpocock](https://github.com/mattpocock) for [git-guardrails-claude-code](https://github.com/mattpocock/skills/blob/main/skills/misc/git-guardrails-claude-code/SKILL.md)
- [mattpocock](https://github.com/mattpocock) for [code-review](https://github.com/mattpocock/skills/blob/main/skills/engineering/code-review/SKILL.md)
- [mattpocock](https://github.com/mattpocock) for [retro](https://github.com/mattpocock/skills/blob/main/skills/engineering/retro/SKILL.md)
- [Programistich](https://github.com/Programistich) for [figma-pixel-verify](.llm/skills/figma-pixel-verify) (previously for iOS)
- [davila7](https://github.com/davila7) for [search-specialist](.llm/agents/search-specialist/AGENT.md), [debugger](.llm/agents/debugger/AGENT.md) and [test-triage](.llm/agents/test-triage/AGENT.md), adapted from [claude-code-templates](https://github.com/davila7/claude-code-templates)

# IntelliJ Plugins

- [Regexp Tester](https://plugins.jetbrains.com/plugin/2917-regexp-tester)
- [.​gitattributes support](https://plugins.jetbrains.com/plugin/26477--gitattributes-support)
- [Rainbow Brackets Lite - Free and OpenSource](https://plugins.jetbrains.com/plugin/20710-rainbow-brackets-lite--free-and-opensource)
- [JProfiler](https://plugins.jetbrains.com/plugin/253-jprofiler)
- [Mermaid](https://plugins.jetbrains.com/plugin/20146-mermaid)
- [CamelCase](https://plugins.jetbrains.com/plugin/7160-camelcase)
- [Kotlin Notebook](https://plugins.jetbrains.com/plugin/16340-kotlin-notebook)
- [Maven](https://plugins.jetbrains.com/plugin/27164-maven)
- [StringManipulation](https://plugins.jetbrains.com/plugin/2162-stringmanipulation)
- [Ini](https://plugins.jetbrains.com/plugin/6981-ini)
- [CSV Editor](https://plugins.jetbrains.com/plugin/10037-csv-editor)
- [Package Checker](https://plugins.jetbrains.com/plugin/18337-package-checker)
- [.​ignore](https://plugins.jetbrains.com/plugin/7495--ignore)
- [.​env files](https://plugins.jetbrains.com/plugin/9525--env-files)
- [Docker](https://plugins.jetbrains.com/plugin/7724-docker)
- [Ktor](https://plugins.jetbrains.com/plugin/16008-ktor)
- [WebP Support](https://plugins.jetbrains.com/plugin/15037-webp-support)
- [Kotlin Multiplatform](https://plugins.jetbrains.com/plugin/14936-kotlin-multiplatform)
- [Android](https://plugins.jetbrains.com/plugin/22989-android)
- [GitHub Actions Manager](https://plugins.jetbrains.com/plugin/19347-github-actions-manager/reviews)
- [Firebender](https://plugins.jetbrains.com/plugin/25224-firebender)
- [detekt](https://plugins.jetbrains.com/plugin/10761-detekt)
- [Better Highlights](https://plugins.jetbrains.com/plugin/12895-better-highlights)

---


# 💖 Support the project

<table>
<tr>
<td align="center" width="130">
<img src="https://cdn.simpleicons.org/telegram/26A5E4" width="25" alt="Telegram"/><br/>
<sub><b>Telegram</b></sub>
</td>
<td align="center">
<a href="https://t.me/makeevrserg">
<img width="70%" src="https://img.shields.io/badge/@makeevrserg-Message-26A5E4?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram @makeevrserg"/>
</a>
</td>
</tr>
<tr>
<td align="center" width="130">
<img src="https://cdn.simpleicons.org/boosty/F15F2C" width="25" alt="Boosty"/><br/>
<sub><b>Boosty</b></sub>
</td>
<td align="center">
<a href="https://boosty.to/empireprojekt/donate">
<img width="70%" src="https://img.shields.io/badge/Donate-Boosty-F15F2C?style=for-the-badge&logo=boosty&logoColor=white" alt="Donate on Boosty"/>
</a>
</td>
</tr>
<tr>
<td align="center" width="130">
<img src="https://cdn.simpleicons.org/tether/50AF95" width="25" alt="USDT"/><br/>
<sub><b>USDT</b></sub><br/>
<sub>Polygon (POL)</sub>
</td>
<td>

```text
0x3955abc6f5396e57b11a05b96f988bc60708c9b0
```

</td>
</tr>
<tr>
<td align="center" width="130">
<img src="https://cdn.simpleicons.org/tether/50AF95" width="25" alt="USDT"/><br/>
<sub><b>USDT</b></sub><br/>
<sub>TRC20</sub>
</td>
<td>

```text
TLYf28vZeuuHcEJMHSZtuYEzQ2DjNvNE3W
```

</td>
</tr>
<tr>
<td align="center" width="130">
<img src="https://cdn.simpleicons.org/tether/50AF95" width="25" alt="USDT"/><br/>
<sub><b>USDT</b></sub><br/>
<sub>Solana</sub>
</td>
<td>

```text
6sYK6Nss8cjLeeTp6u3t63JG4f1hFf8sDQ7nVtMNoyps
```

</td>
</tr>
<tr>
<td align="center" width="130">
<img src="https://cdn.simpleicons.org/ton/0098EA" width="25" alt="TON"/><br/>
<sub><b>TON</b></sub><br/>
<sub>TON network</sub>
</td>
<td>

```text
UQDfywxsnHI1ko_uqBYKED3RoMzoVm3mnxuS_-JVQc4mSSJt
```

</td>
</tr>
</table>
