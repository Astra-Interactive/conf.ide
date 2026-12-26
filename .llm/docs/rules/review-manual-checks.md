## Review manual checks

When the project's configured linter (`architectureLint` and `detekt` in Kotlin; `cargo clippy` and
`cargo klibs-rules` in Rust) is green for the reviewed files, `code-reviewer` checks this document instead
of reading every file under `.llm/docs/lint/`. Open an individual `lint/*.md` document only when a check
reports its `RuleId` or when the linter could not run on the changed files.

### Architecture, patterns and reuse (Kotlin and Rust)

- **No `util/` dumping:** every function in `util/` is a stateless, general operation (`<=35` non-empty,
  non-comment lines, `<4` non-trivial `when`/`match` branches and `<=6` non-trivial branches; pure one-line
  lookup tables exempt). Branching policies, pipelines, codecs, parsers or stateful helpers belong in a role
  class (`policy/`, `strategy/`, `pipeline/`, `codec/`, `parser/`, `formatter/`, `resolver/`, `paginator/`,
  `spec/`, `builder/`) or behind a contract (`patterns.md`, `arch-domain.md`).
- **No copy-pasted logic:** check for duplicated business rules, repeated mapping chains or parallel
  helpers across touched files. When `jscpd` is installed, run
  `jscpd --baseline-from-ref <base> --fail-on-new-clones .` in read-only mode; if `jscpd` is absent,
  record clone checking as unavailable and inspect the diff manually (`definition-of-done`).
- **Reuse before inventing:** verify new helpers, storage wrappers, paginators, coroutine utilities or
  lifecycle mechanisms do not duplicate an existing project utility or dependency (for Astra-Interactive
  repositories using `ru.astrainteractive.*`, check `ecosystem-catalog.md`).
- **Justified abstractions:** every new interface or trait satisfies one of the six triggers
  (`arch-package.md`, Contracts and implementations); reject speculative wrappers, pass-through delegates
  and forbidden `adapter/` packages (`patterns.md`).
- **Existing code untouched without approval:** no unapproved move, rename, merge or deletion of existing
  units, packages, files or DI wiring (`arch-package.md`, Existing code).

### Clean code, naming and constructors (Kotlin and Rust)

- **Verb naming:** value-returning functions use a plain verb from `clean-code.kt.md` / `clean-code.rs.md`,
  never a bare noun (`titleStyle()`) or vague verb (`get`, `map`, `make`, `do`, `handle`, `process`);
  `FunctionVerb` is not linter-enforced.
- **No hidden dependencies or test seams:** concrete dependencies are never instantiated inside
  constructors, default parameters, `Default` impls, fields or methods (`di-manual-constructors.kt.md`,
  `di-manual-constructors.rs.md`). Check for function-typed constructor parameters hidden behind a
  `typealias` (use a named `fun interface` in Kotlin: `patterns.md`) and visibility widened only for tests.
- **Exhaustive error boundaries:** `runCatching` wraps only third-party/I/O code you do not own, rethrows
  `CancellationException` first in `suspend` code and maps every reachable exception explicitly; caught
  `Throwable` parameters use `t` except for a second throwable in scope or an `override`
  (`error-handling.kt.md`).
- **Comments and tests:** no unrequested KDoc/rustdoc or code comments beyond `comments.md`; requested
  tests verify meaningful project behaviour rather than language or framework trivia (`testing-kotlin`,
  `testing-rust`).

### Compose UI (Kotlin — `compose.kt.md`)

- No `Dp` or `TextUnit` constants in `val`, `private object`, `theme` or `<Component>Defaults`.
- Values derived from screen state live in the state (`data class` body property or `util/<State>Ext.kt`),
  not computed inside `@Composable` functions.
- Every visible state change is animated (`AnimatedVisibility`, `AnimatedContent`, `Crossfade`,
  `animate*AsState`); flag hard cuts and note visual verification needs.
- Resources are read through `asPainter()` and `asComposableString()`, never `painterResource` or
  `stringResource` directly.
- Timings use `Duration`, never `Int` or `Long` `_MS` constants.
- Composable inputs are named `<Thing>Content` in the UI unit's `model/` and never duplicate a domain type
  with identical fields; `composable/` sub-packages use singular names (`screen`, `component`, `layout`,
  project words), never `components`.
- Value-returning `@Composable` functions without `remember` take a verb (`resolve…`, `select…`), never a
  bare noun; `remember…` actually calls `remember`.
- Preview constants start with `PREVIEW_` and preview vals with `Preview`; non-trivial constants are
  extracted on second use or when the name adds meaning.
- Only private extensions whose receiver resolves to a Compose type (`androidx.compose.*`,
  `org.jetbrains.compose.*`) and that are steps of that composable stay in the composable file; general
  operations (including non-Compose types such as `String` or general `DrawScope` helpers) go to
  `util/<Subject>Ext.kt` even with a single caller (`compose.kt.md`, Packages of a UI unit;
  `arch-package.md`, Files).

### Async and concurrency (Rust — `async.rs.md`)

- State holders update `watch::Sender` with `send_modify`, `send_if_modified` or `send_replace`, never
  `send`.
- Any `watch` `Ref` guard is dropped before the next `.await`.
- Tasks triggered by user actions are guarded atomically against duplicate starts in the documented order.
- One `TaskScope` type per product (`core` or owning unit): callers invoke `spawn` only, while the owner
  alone calls `abort` and `reload`.
- `std::sync::Mutex`, `std::sync::RwLock` and `PoisonError` appear under `disallowed-types` in
  `clippy.toml` with an explicit reason.
