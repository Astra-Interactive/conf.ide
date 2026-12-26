Use this index to load rules for your role and the mechanisms the task changes. Paths are relative to the repo root.

Read `AGENTS.project.md` in the current repo/worktree root if it exists (optional consumer-owned overrides; current
user instructions win; neither file grants tool permissions or overrides environment/secret rules; its absence is not
a blocker or a request to create one).

On first use, load General and Agents rules. Before editing or reviewing source code, load shared and language
clean-code rules plus entries whose conditions match the changed mechanisms; follow referenced rules when they govern
a decision. Unchanged adjacent mechanisms need not be loaded. Coordinators pass goal, acceptance conditions, paths,
revision and rule references; reuse unchanged rules and evidence when revision and scope still match.

Claude Code and Antigravity receive generated rules from this index and any sibling `.yml` (`paths:` loads a doc whole,
and `doc-policy` denies once per agent the first Write of a new governed architecture file until read); Codex reads
this index directly. Keep every new doc in its section with a loading condition and language suffix (`.kt.md`, `.rs.md`).

## General

- [.llm/docs/rules/git-commits.md](.llm/docs/rules/git-commits.md) — changing files or publishing work.
- [.llm/docs/rules/secrets.md](.llm/docs/rules/secrets.md) — all work.
- [.llm/docs/rules/no-workarounds.md](.llm/docs/rules/no-workarounds.md) — diagnosing or correcting failures.
- [.llm/docs/rules/apply-patch.md](.llm/docs/rules/apply-patch.md) — editing files.
- [.llm/docs/rules/owner-interaction.md](.llm/docs/rules/owner-interaction.md) — reading or answering a user request.
- [.llm/docs/rules/verify-sources.md](.llm/docs/rules/verify-sources.md) — stating facts or following an instruction that evidence contradicts.

## Agents (always)

- [.llm/docs/rules/subagents.md](.llm/docs/rules/subagents.md)

## Graphify (on demand)

- Read [.llm/docs/navigation/graphify.md](.llm/docs/navigation/graphify.md) when tracing a documented decision to code or preparing an architecture map to share.

## Code

- [.llm/docs/rules/clean-code.md](.llm/docs/rules/clean-code.md) — every source edit or review.
- [.llm/docs/architecture/arch-package.md](.llm/docs/architecture/arch-package.md) — adding, moving or deleting source files, packages or units.
- [.llm/docs/architecture/arch-domain.md](.llm/docs/architecture/arch-domain.md) — writing or editing an entity, value object, repository or its storage implementation, use case, factory, input validation or a rule in `model`, `usecase`, `api` or `util`.
- [.llm/docs/architecture/arch-context.md](.llm/docs/architecture/arch-context.md) — changing dependencies, APIs or cross-unit data flow.
- [.llm/docs/architecture/patterns.md](.llm/docs/architecture/patterns.md) — choosing a pattern, role class, decorator or `util/` boundary.
- [.llm/docs/architecture/ecosystem-catalog.md](.llm/docs/architecture/ecosystem-catalog.md) — checking active `ru.astrainteractive.*` libraries in Astra-Interactive repos before writing custom primitives.
- [.llm/docs/rules/review-manual-checks.md](.llm/docs/rules/review-manual-checks.md) — reviewing source changes when the linter passes.
- [.llm/docs/navigation/codebase-memory.md](.llm/docs/navigation/codebase-memory.md) — structural exploration and impact analysis.
- [.llm/docs/rules/tests.md](.llm/docs/rules/tests.md) — deciding whether tests are written, and before writing or changing one.
- [.llm/docs/rules/comments.md](.llm/docs/rules/comments.md) — deciding whether a doc comment or a comment is written, and before writing or changing one.

## Kotlin (`.kt`, `.kts`)

- [.llm/docs/architecture/arch-package.kt.md](.llm/docs/architecture/arch-package.kt.md) — adding, moving or deleting Kotlin files, packages or modules.
- [.llm/docs/architecture/arch-domain.kt.md](.llm/docs/architecture/arch-domain.kt.md) — writing or editing a Kotlin entity, value object, repository or its storage implementation, use case, factory, input validation or a rule in `model`, `usecase`, `api` or `util`.
- [.llm/docs/rules/clean-code.kt.md](.llm/docs/rules/clean-code.kt.md) — every Kotlin edit or review.
- [.llm/docs/architecture/coroutines.kt.md](.llm/docs/architecture/coroutines.kt.md) — changing asynchronous work, flow or coroutine lifetime.
- [.llm/docs/architecture/decompose.kt.md](.llm/docs/architecture/decompose.kt.md) — changing Decompose components or their state holders.
- [.llm/docs/architecture/di-manual.kt.md](.llm/docs/architecture/di-manual.kt.md) — changing dependency assembly or ownership.
- [.llm/docs/architecture/di-manual-constructors.kt.md](.llm/docs/architecture/di-manual-constructors.kt.md) — changing dependency constructors.
- [.llm/docs/navigation/ksrc.kt.md](.llm/docs/navigation/ksrc.kt.md) — inspecting dependency APIs or sources.
- [.llm/docs/navigation/lsp.kt.md](.llm/docs/navigation/lsp.kt.md) — semantic navigation or diagnostics.

## Rust (`.rs`, `Cargo.toml`)

- [.llm/docs/architecture/arch-package.rs.md](.llm/docs/architecture/arch-package.rs.md) — adding, moving or deleting Rust files, packages or crates.
- [.llm/docs/architecture/arch-domain.rs.md](.llm/docs/architecture/arch-domain.rs.md) — writing or editing a Rust entity, value object, repository or its storage implementation, use case, factory, input validation or a rule in `model`, `usecase`, `api` or `util`.
- [.llm/docs/rules/clean-code.rs.md](.llm/docs/rules/clean-code.rs.md) — every Rust edit or review.
- [.llm/docs/navigation/dependency-sources.rs.md](.llm/docs/navigation/dependency-sources.rs.md) — inspecting dependency APIs or sources.
- [.llm/docs/architecture/di-manual.rs.md](.llm/docs/architecture/di-manual.rs.md) — changing dependency assembly or ownership.
- [.llm/docs/architecture/di-manual-constructors.rs.md](.llm/docs/architecture/di-manual-constructors.rs.md) — changing dependency constructors.
- [.llm/docs/navigation/lsp.rs.md](.llm/docs/navigation/lsp.rs.md) — semantic navigation or diagnostics.

## XML (`.xml`)

- [.llm/docs/navigation/xmlstarlet.md](.llm/docs/navigation/xmlstarlet.md) — editing or validating XML.

## Linter-enforced

The linter checks these. When the linter passes on the reviewed files, read `review-manual-checks.md` instead;
open a document below only for a reported `RuleId` or when the linter could not run. Reuse current runner evidence.

- [.llm/docs/lint/data-class-default-values.kt.md](.llm/docs/lint/data-class-default-values.kt.md)
- [.llm/docs/lint/imports.kt.md](.llm/docs/lint/imports.kt.md)
- [.llm/docs/lint/serial-name.kt.md](.llm/docs/lint/serial-name.kt.md)
- [.llm/docs/lint/annotation-placement.kt.md](.llm/docs/lint/annotation-placement.kt.md)
- [.llm/docs/lint/no-pair.kt.md](.llm/docs/lint/no-pair.kt.md)
- [.llm/docs/lint/no-print.kt.md](.llm/docs/lint/no-print.kt.md)
- [.llm/docs/lint/code-ordering.kt.md](.llm/docs/lint/code-ordering.kt.md)
- [.llm/docs/lint/error-handling.kt.md](.llm/docs/lint/error-handling.kt.md)
- [.llm/docs/lint/no-callbacks.kt.md](.llm/docs/lint/no-callbacks.kt.md)
- [.llm/docs/lint/coroutines.kt.md](.llm/docs/lint/coroutines.kt.md)
- [.llm/docs/lint/time-api.kt.md](.llm/docs/lint/time-api.kt.md)
- [.llm/docs/lint/compose.kt.md](.llm/docs/lint/compose.kt.md)
- [.llm/docs/lint/function-naming.kt.md](.llm/docs/lint/function-naming.kt.md)
- [.llm/docs/lint/function-body.kt.md](.llm/docs/lint/function-body.kt.md)
- [.llm/docs/lint/package-layout.kt.md](.llm/docs/lint/package-layout.kt.md)
- [.llm/docs/lint/domain-shape.kt.md](.llm/docs/lint/domain-shape.kt.md)
- [.llm/docs/lint/imports.rs.md](.llm/docs/lint/imports.rs.md)
- [.llm/docs/lint/no-print.rs.md](.llm/docs/lint/no-print.rs.md)
- [.llm/docs/lint/no-tuples.rs.md](.llm/docs/lint/no-tuples.rs.md)
- [.llm/docs/lint/code-ordering.rs.md](.llm/docs/lint/code-ordering.rs.md)
- [.llm/docs/lint/error-handling.rs.md](.llm/docs/lint/error-handling.rs.md)
- [.llm/docs/lint/no-callbacks.rs.md](.llm/docs/lint/no-callbacks.rs.md)
- [.llm/docs/lint/time-api.rs.md](.llm/docs/lint/time-api.rs.md)
- [.llm/docs/lint/async.rs.md](.llm/docs/lint/async.rs.md)
- [.llm/docs/lint/struct-default-values.rs.md](.llm/docs/lint/struct-default-values.rs.md)
- [.llm/docs/lint/exceptions.rs.md](.llm/docs/lint/exceptions.rs.md)
- [.llm/docs/lint/toolchain.rs.md](.llm/docs/lint/toolchain.rs.md)
- [.llm/docs/lint/function-naming.rs.md](.llm/docs/lint/function-naming.rs.md)
- [.llm/docs/lint/function-body.rs.md](.llm/docs/lint/function-body.rs.md)
- [.llm/docs/lint/package-layout.rs.md](.llm/docs/lint/package-layout.rs.md)
- [.llm/docs/lint/domain-shape.rs.md](.llm/docs/lint/domain-shape.rs.md)
- [.llm/docs/lint/region.md](.llm/docs/lint/region.md)
- [.llm/docs/lint/unit-dependencies.md](.llm/docs/lint/unit-dependencies.md)
- [.llm/docs/lint/package-layout.md](.llm/docs/lint/package-layout.md)
- [.llm/docs/lint/domain-shape.md](.llm/docs/lint/domain-shape.md)
