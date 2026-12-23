Use this index to load the rules for your role and the mechanisms the task changes.
All paths are relative to the repository root.

Before choosing project mechanisms, read `AGENTS.project.md` in the current repository/worktree root
if it exists. It is an optional consumer-owned file, not relative to this file's physical symlink target.
Its project-specific conventions specialize the shared defaults; current user instructions take precedence.
Neither document grants tool permissions or overrides the execution environment or secret-handling rules.
An absent project file is not a blocker and is not a request to create one.

On first use, read the General documents that govern your actions and the Agents document for delegation.
Before a source edit or review, load the shared and its language's clean-code rules, then the entries whose
conditions match the changed mechanisms. A review of source changes reads the Linter-enforced documents of
that language as their section says. Follow a loaded rule's references when they govern a decision you are
making. An unchanged adjacent mechanism alone does not require its documents.

The coordinator passes the goal, acceptance conditions, paths, revision and applicable rule references.
Each agent reads those sources once. On resume, load changed instructions and newly affected mechanisms.
Use the existing source and evidence when their revision and scope still match.

Claude Code receives path-conditioned pointers generated from this index. A document that opens with a
`paths:` frontmatter keeps its pointer and also gets a generated rule of its own, which loads it whole on
those paths. Antigravity receives the same generated rules under `.agents/rules` (`trigger: glob`). Codex
reads the applicable entries here directly. All load the same rule sources on demand.
Claude Code and Antigravity also deny, once per agent, the first Write of a new file that a `paths:` document in
`.claude/docs/architecture` governs and that the agent has not loaded, naming the documents to read
(`.claude/hooks/doc-gate.sh`, wrapped for Antigravity by `.claude/hooks/agy-hook.py`).
Keep each new document in its section with a condition for loading it and its group's suffix (`.kt.md`, `.rs.md`).

## General

- [.claude/docs/rules/git-commits.md](.claude/docs/rules/git-commits.md) — changing files or publishing work.
- [.claude/docs/rules/secrets.md](.claude/docs/rules/secrets.md) — all work.
- [.claude/docs/rules/no-workarounds.md](.claude/docs/rules/no-workarounds.md) — diagnosing or correcting failures.
- [.claude/docs/rules/apply-patch.md](.claude/docs/rules/apply-patch.md) — editing files.
- [.claude/docs/rules/owner-interaction.md](.claude/docs/rules/owner-interaction.md) — reading or answering a user request.
- [.claude/docs/rules/verify-sources.md](.claude/docs/rules/verify-sources.md) — stating facts or following an instruction that evidence contradicts.

## Agents (always)

- [.claude/docs/rules/subagents.md](.claude/docs/rules/subagents.md)

## Graphify (on demand)

- Read [.claude/docs/navigation/graphify.md](.claude/docs/navigation/graphify.md) when tracing a documented decision to code or preparing an architecture map to share.

## Code

- [.claude/docs/rules/clean-code.md](.claude/docs/rules/clean-code.md) — every source edit or review.
- [.claude/docs/architecture/arch-package.md](.claude/docs/architecture/arch-package.md) — adding, moving or deleting source files, packages or units.
- [.claude/docs/architecture/arch-domain.md](.claude/docs/architecture/arch-domain.md) — writing or editing an entity, value object, repository or its storage implementation, use case, factory, input validation or a rule in `model`, `usecase`, `api` or `util`.
- [.claude/docs/architecture/arch-context.md](.claude/docs/architecture/arch-context.md) — changing dependencies, APIs or cross-unit data flow.
- [.claude/docs/navigation/codebase-memory.md](.claude/docs/navigation/codebase-memory.md) — structural exploration and impact analysis.
- [.claude/docs/rules/tests.md](.claude/docs/rules/tests.md) — deciding whether tests are written, and before writing or changing one.
- [.claude/docs/rules/comments.md](.claude/docs/rules/comments.md) — deciding whether a doc comment or a comment is written, and before writing or changing one.

## Kotlin (`.kt`, `.kts`)

- [.claude/docs/architecture/arch-package.kt.md](.claude/docs/architecture/arch-package.kt.md) — adding, moving or deleting Kotlin files, packages or modules.
- [.claude/docs/architecture/arch-domain.kt.md](.claude/docs/architecture/arch-domain.kt.md) — writing or editing a Kotlin entity, value object, repository or its storage implementation, use case, factory, input validation or a rule in `model`, `usecase`, `api` or `util`.
- [.claude/docs/rules/clean-code.kt.md](.claude/docs/rules/clean-code.kt.md) — every Kotlin edit or review.
- [.claude/docs/architecture/coroutines.kt.md](.claude/docs/architecture/coroutines.kt.md) — changing asynchronous work, flow or coroutine lifetime.
- [.claude/docs/architecture/decompose.kt.md](.claude/docs/architecture/decompose.kt.md) — changing Decompose components or their state holders.
- [.claude/docs/architecture/di-manual.kt.md](.claude/docs/architecture/di-manual.kt.md) — changing dependency assembly or ownership.
- [.claude/docs/architecture/di-manual-constructors.kt.md](.claude/docs/architecture/di-manual-constructors.kt.md) — changing dependency constructors.
- [.claude/docs/navigation/ksrc.kt.md](.claude/docs/navigation/ksrc.kt.md) — inspecting dependency APIs or sources.
- [.claude/docs/navigation/lsp.kt.md](.claude/docs/navigation/lsp.kt.md) — semantic navigation or diagnostics.

## Rust (`.rs`, `Cargo.toml`)

- [.claude/docs/architecture/arch-package.rs.md](.claude/docs/architecture/arch-package.rs.md) — adding, moving or deleting Rust files, packages or crates.
- [.claude/docs/architecture/arch-domain.rs.md](.claude/docs/architecture/arch-domain.rs.md) — writing or editing a Rust entity, value object, repository or its storage implementation, use case, factory, input validation or a rule in `model`, `usecase`, `api` or `util`.
- [.claude/docs/rules/clean-code.rs.md](.claude/docs/rules/clean-code.rs.md) — every Rust edit or review.
- [.claude/docs/navigation/dependency-sources.rs.md](.claude/docs/navigation/dependency-sources.rs.md) — inspecting dependency APIs or sources.
- [.claude/docs/architecture/di-manual.rs.md](.claude/docs/architecture/di-manual.rs.md) — changing dependency assembly or ownership.
- [.claude/docs/architecture/di-manual-constructors.rs.md](.claude/docs/architecture/di-manual-constructors.rs.md) — changing dependency constructors.
- [.claude/docs/navigation/lsp.rs.md](.claude/docs/navigation/lsp.rs.md) — semantic navigation or diagnostics.

## XML (`.xml`)

- [.claude/docs/navigation/xmlstarlet.md](.claude/docs/navigation/xmlstarlet.md) — editing or validating XML.

## Linter-enforced

The linter checks these; a document may keep points that only a reviewer judges. Read them in a review of
source changes, when diagnosing a finding, and when the applicable linter cannot cover the changed code.
Reuse the runner's evidence for the reviewed revision.

- [.claude/docs/lint/data-class-default-values.kt.md](.claude/docs/lint/data-class-default-values.kt.md)
- [.claude/docs/lint/imports.kt.md](.claude/docs/lint/imports.kt.md)
- [.claude/docs/lint/no-it.kt.md](.claude/docs/lint/no-it.kt.md)
- [.claude/docs/lint/serial-name.kt.md](.claude/docs/lint/serial-name.kt.md)
- [.claude/docs/lint/annotation-placement.kt.md](.claude/docs/lint/annotation-placement.kt.md)
- [.claude/docs/lint/multiline-call-chain-wrapping.kt.md](.claude/docs/lint/multiline-call-chain-wrapping.kt.md)
- [.claude/docs/lint/function-reference.kt.md](.claude/docs/lint/function-reference.kt.md)
- [.claude/docs/lint/no-pair.kt.md](.claude/docs/lint/no-pair.kt.md)
- [.claude/docs/lint/no-print.kt.md](.claude/docs/lint/no-print.kt.md)
- [.claude/docs/lint/code-ordering.kt.md](.claude/docs/lint/code-ordering.kt.md)
- [.claude/docs/lint/error-handling.kt.md](.claude/docs/lint/error-handling.kt.md)
- [.claude/docs/lint/no-callbacks.kt.md](.claude/docs/lint/no-callbacks.kt.md)
- [.claude/docs/lint/coroutines.kt.md](.claude/docs/lint/coroutines.kt.md)
- [.claude/docs/lint/time-api.kt.md](.claude/docs/lint/time-api.kt.md)
- [.claude/docs/lint/compose.kt.md](.claude/docs/lint/compose.kt.md)
- [.claude/docs/lint/function-naming.kt.md](.claude/docs/lint/function-naming.kt.md)
- [.claude/docs/lint/expression-layout.kt.md](.claude/docs/lint/expression-layout.kt.md)
- [.claude/docs/lint/function-body.kt.md](.claude/docs/lint/function-body.kt.md)
- [.claude/docs/lint/package-layout.kt.md](.claude/docs/lint/package-layout.kt.md)
- [.claude/docs/lint/domain-shape.kt.md](.claude/docs/lint/domain-shape.kt.md)
- [.claude/docs/lint/closure-naming.rs.md](.claude/docs/lint/closure-naming.rs.md)
- [.claude/docs/lint/imports.rs.md](.claude/docs/lint/imports.rs.md)
- [.claude/docs/lint/function-reference.rs.md](.claude/docs/lint/function-reference.rs.md)
- [.claude/docs/lint/no-print.rs.md](.claude/docs/lint/no-print.rs.md)
- [.claude/docs/lint/no-tuples.rs.md](.claude/docs/lint/no-tuples.rs.md)
- [.claude/docs/lint/code-ordering.rs.md](.claude/docs/lint/code-ordering.rs.md)
- [.claude/docs/lint/error-handling.rs.md](.claude/docs/lint/error-handling.rs.md)
- [.claude/docs/lint/no-callbacks.rs.md](.claude/docs/lint/no-callbacks.rs.md)
- [.claude/docs/lint/time-api.rs.md](.claude/docs/lint/time-api.rs.md)
- [.claude/docs/lint/async.rs.md](.claude/docs/lint/async.rs.md)
- [.claude/docs/lint/struct-default-values.rs.md](.claude/docs/lint/struct-default-values.rs.md)
- [.claude/docs/lint/exceptions.rs.md](.claude/docs/lint/exceptions.rs.md)
- [.claude/docs/lint/toolchain.rs.md](.claude/docs/lint/toolchain.rs.md)
- [.claude/docs/lint/function-naming.rs.md](.claude/docs/lint/function-naming.rs.md)
- [.claude/docs/lint/expression-layout.rs.md](.claude/docs/lint/expression-layout.rs.md)
- [.claude/docs/lint/function-body.rs.md](.claude/docs/lint/function-body.rs.md)
- [.claude/docs/lint/package-layout.rs.md](.claude/docs/lint/package-layout.rs.md)
- [.claude/docs/lint/domain-shape.rs.md](.claude/docs/lint/domain-shape.rs.md)
- [.claude/docs/lint/region.md](.claude/docs/lint/region.md)
- [.claude/docs/lint/unit-dependencies.md](.claude/docs/lint/unit-dependencies.md)
- [.claude/docs/lint/package-layout.md](.claude/docs/lint/package-layout.md)
- [.claude/docs/lint/domain-shape.md](.claude/docs/lint/domain-shape.md)
