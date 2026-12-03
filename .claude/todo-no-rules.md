# Document points with no linter rule

Points of `.claude/docs/lint/compose.kt.md` and `.claude/docs/lint/async.rs.md` that the linter in
`rules-architecture` does not check, so only a reviewer judges them. Found by comparing the documents with
the rule catalogues (the root `README.md` for Kotlin, `rules-rust/README.md` for Rust); the rule sources were
not read, so confirm each point against the code before writing a rule.

## compose.kt.md (Kotlin)

- A `Dp` or `TextUnit` value is never a constant (Constants of a composable).
- A value derived from a screen state is computed in the state, not in the composable (Derived values).
- Every visible state change is animated (State changes are animated).
- A resource is read through `asPainter()` and `asComposableString()`, never `painterResource` or `stringResource` (Resources).
- A timing is a `Duration`, never an `Int` or `Long` under an `_MS` name (Packages of a UI unit).
- The input of a composable is `<Thing>Content`, in the UI unit's `model` (Packages of a UI unit).
- The sub-packages of `composable` are the singular `screen`, `component`, `layout` and the project's own words, never `components`.
- A value-returning `@Composable` without `remember` takes a verb (`resolve…`, `select…`), never a bare noun (Naming).
- Preview constants start with `PREVIEW_`, preview vals with `Preview`; `PreviewBlockLast` checks only the position and the `…Preview` function names (Previews).
- The placement of an extension of a type the project does not declare: `private` in the one file that uses it, `util` when several do.
- Extracting a constant on a second use or when the name adds meaning (the reviewer's call by the document itself).

## async.rs.md (Rust)

- `watch::Sender::send` is never called on a state holder; `send_modify`, `send_if_modified` or `send_replace` instead.
- A `watch` `Ref` is dropped before the next `.await`.
- A task started by a user action is guarded atomically against a second start, in the order the document gives.
- `TaskScope`: one type of that name per product, declared in `core` or in the unit that needs it; a type that starts tasks calls `spawn` and nothing else on it; the owner alone calls `abort` and `reload`.
- `std::sync::Mutex`, `std::sync::RwLock` and `PoisonError` are listed under `disallowed-types` in `clippy.toml`: the catalogue states that `disallowed-types` needs a reason, but the content of the required `clippy.toml` was not checked.
