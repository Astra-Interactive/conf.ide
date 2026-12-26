# Architecture audit

Audit a Kotlin or Rust repository for architectural drift — `util/` bloat, duplicated logic, missed
patterns and reinvented library primitives — and produce ranked, owner-reviewable proposals under
`docs/extraction-proposals/`.

Read `.llm/docs/architecture/patterns.md`, `.llm/docs/architecture/arch-package.md` and
`.llm/docs/architecture/arch-domain.md` before auditing. When the repository uses `ru.astrainteractive.*`
libraries, also read `.llm/docs/architecture/ecosystem-catalog.md`.

## Steps

### 1. Index code and ecosystem

1. Record the target commit SHA (`git rev-parse --short HEAD`) and scope (whole repo or listed units).
2. Ensure the target repository is indexed in `codebase-memory-mcp` (`index_status`, then
   `index_repository` if missing or stale).
3. When local clones of `klibs.*`, `AstraLibs` or `rules-architecture` exist on disk and the repository
   uses `ru.astrainteractive.*`, index them using:
   ```sh
   .llm/skills/architecture-audit/scripts/index-ecosystem.sh <git-root>
   ```
   If the script reports that the MCP daemon handles indexing directly, call `index_repository` through
   `codebase-memory-mcp` for the paths it prints.

### 2. Scan four audit axes

Collect evidence across all four axes without editing source files:

1. **`util/` bloat:** find production functions in `util/` (excluding tests/fixtures) exceeding
   `UtilComplexity` thresholds (`>35` non-empty, non-comment lines, `>=4` non-trivial `when`/`match`
   branches, or `>6` non-trivial branches) or holding state, and directories in `util/` (outside
   `core/util`) accumulating `>15` functions. Map each candidate to its target role kind (`policy/`,
   `strategy/`, `pipeline/`, `codec/`, `parser/`, `formatter/`, `resolver/`, `paginator/`, `spec/`,
   `builder/`) or `decorator/` (`patterns.md`).
2. **Code duplication:** if `jscpd` is installed, run a read-only scan (e.g.
   `jscpd --silent --reporters consoleFull .` or `jscpd --baseline-from-ref <base> --fail-on-new-clones .`
   without file-output flags); otherwise mark `jscpd` unavailable and locate repeated flows via
   `codebase-memory-mcp` (`search_graph`, `search_code`). Distinguish true duplicated business rules from
   incidental syntax similarity.
3. **Missed patterns and layout smells:** identify repeated conditional dispatch over modes/policies,
   cross-cutting retry/cache/metric wrappers duplicated across implementations (`decorator/`), forbidden
   packages (`adapter/`, `helpers/`, `common/`), or interfaces lacking one of the six triggers
   (`arch-package.md`, Contracts and implementations).
4. **Reinvented ecosystem primitives (Astra-Interactive repos only):** compare local storage wrappers,
   paginators, coroutine/flow helpers and plugin lifecycle/menu/command glue against `ecosystem-catalog.md`
   and the project's version catalog (never propose introducing `validation/` packages or project `*Validator`
   types, which remain banned by `arch-domain.md`, Validation, even when `mikro-validation`'s `Validator`
   `fun interface` is used inline). Verify exact APIs via `ksrc` or the indexed ecosystem graph before
   proposing replacement; never propose discontinued `klibs.kdi`.

### 3. Write ranked proposals

Write one markdown report per audit run under `docs/extraction-proposals/<YYYY-MM-DD>-<scope>.md`.
Every proposal includes:

- **Category & Priority** (`P1` high leverage / active pain, `P2` clear drift, `P3` cleanup);
- **Evidence**: exact `path:line` or symbol FQN, measured lines/branches or clone token counts, and
  caller count from `trace_path`;
- **Proposed change**: target pattern (`patterns.md`) or verified library symbol (`ecosystem-catalog.md`),
  plus a concrete "before → after" file tree ready for owner approval (`arch-package.md`, Existing code);
- **Risk & Migration cost**: affected units, dependency edges (`unit-dependencies.md`), and whether any
  existing public API changes.

## Completion criteria

The audit is complete when every scoped unit was checked across all four axes, every finding carries
verified file/line or graph evidence, unavailable tools (such as `jscpd`) are recorded explicitly, no
files outside `docs/extraction-proposals/` were modified, and the proposal file is written and summarized.
