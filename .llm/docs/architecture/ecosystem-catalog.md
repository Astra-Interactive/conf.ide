## Ecosystem catalog (`ru.astrainteractive.*`)

> **Scope:** applies only to Astra-Interactive repositories that already use or target
> `ru.astrainteractive.*` libraries. Repositories outside this ecosystem skip this catalog and consult
> their own dependency catalog instead.

Before writing a storage wrapper, paginator, coroutine helper or Minecraft plugin lifecycle/menu/command
abstraction from scratch, check whether the project's version catalog already exposes one of the active
libraries below. Verify exact method signatures against the resolved version with `ksrc` (`ksrc.kt.md`) or
an indexed `codebase-memory-mcp` graph before calling them.

### Active libraries

#### `ru.astrainteractive.klibs:kstorage` (`5.4.0`)

Modules: `kstorage`, `lock`.

- Core types: `Krate<T>`, `MutableKrate<T>`, `CachedKrate<T>`, `CachedMutableKrate<T>`,
  `StateFlowMutableKrate<T>`.
- Factories and decorators: `asCachedKrate()`, `asCachedMutableKrate()`, `asStateFlowMutableKrate()`,
  `withDefault {}`.
- Use for: typed file/preference/key-value persistence, cached read-through wrappers and `StateFlow`-backed
  settings instead of hand-rolling cached storage wrappers or manual state-flow synchronization.

#### `ru.astrainteractive.klibs:paging` (`2.12.0`)

Module: `paging`.

- Core types: `PagedListDataSource`, `PagingCollector`, `DefaultPagingCollector`, `IntPagerCollector`,
  `PagingState`, `PageResult`, `PageContext`.
- Use for: incremental pagination, cursor/page-index state management and paged list loading instead of
  writing ad-hoc paginator state machines or page-merging logic in `util/` or view models.

#### `ru.astrainteractive.klibs:mikro-*` (`1.29.1`)

Modules: `mikro-core`, `mikro-extensions`, `mikro-platform`, `mikro-locale`, `mikro-validation`.

- Coroutines and flow: `propagateCancellationException()`, `CoroutineFeature`,
  `CoroutineScope.launch(mutex)`, `launchOnCompletion`, `mapCached`, `throttleLatest`.
- Types and platform: `tryCast<T>()`, `StringProvider`, `LocaleProvider`, `Validator` (a library `fun interface`
  from `mikro-validation`, used inline where a project already integrates with `mikro-validation`; it does
  **not** exempt project code from the ban on `validation/` packages and project `*Validator` types in
  `arch-domain.md`, Validation, and `RolelessClassName`).
- Use for: structured cancellation propagation after `runCatching` (`error-handling.kt.md`, Coroutines),
  mutex-serialized coroutine launches, single-feature coroutine state holders, flow caching/throttling and
  multiplatform locale/string access.

#### `ru.astrainteractive.astralibs:*` (`3.52.0`)

Modules: `core`, `core-bukkit`, `core-neoforge`, `core-forge`, `core-minecraft`, `localization`,
`menu-bukkit`, `command`, `command-bukkit`.

- Core abstractions: `Lifecycle`, `flowEvent<T>()`, Brigadier DSL, Menu/Slot DSL, `PlatformServer`,
  localization utilities.
- Use for: plugin lifecycle wiring (`di-manual.kt.md`), reactive event streams (`no-callbacks.kt.md`),
  Brigadier command registration, inventory GUI menus/slots, platform-free server access inside `api`
  units (`arch-package.kt.md`, Entry points, use cases and the platform) and plugin localization.

#### `ru.astrainteractive.klibs.rules:*` / `klibs-rules`

- Shared architecture linters: Kotlin Gradle plugin (Detekt, Konsist and structure rules) and Rust CLI
  (`cargo klibs-rules`).
- Use the repository's configured linter version; report suspected false positives to the linter
  repository rather than suppressing or working around them (`no-workarounds.md`).

### Discontinued libraries (do not use)

- **`klibs.kdi` is discontinued.** Never add `klibs.kdi` to new modules, never introduce new usages in
  existing modules and never suggest migrating to it. Use manual DI modules (`di-manual.kt.md`) or extend
  the project's existing DI setup.

### Indexing local ecosystem clones

When local clones of `klibs.*`, `AstraLibs` or `rules-architecture` are available on disk, index them into
`codebase-memory-mcp` so symbols can be queried directly across repositories:

```sh
.llm/skills/architecture-audit/scripts/index-ecosystem.sh <git-root>
```

Pass the root directory that holds the local clones (for example the parent organization folder). The
script locates matching local repositories and indexes them via `codebase-memory-mcp`, or prints the exact
index commands when the MCP daemon handles indexing directly.
