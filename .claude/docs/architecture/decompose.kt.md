---
paths:
  - "**/*Component.kt"
---
## Kotlin: Decompose components

How a screen built on Decompose divides its work between the component and its state holder. The kinds and
their packages (`component` for the Decompose proxy, `feature` or `viewmodel` for the state holder) are in
`arch-package.kt.md`, Entry points, use cases and the platform; `Render()` and state hoisting in the `compose-hoisting` skill; the
composables in `compose.kt.md`; scopes and dispatchers in `.claude/docs/architecture/coroutines.kt.md`;
`StateFlow` reads and writes in `.claude/docs/lint/coroutines.kt.md`; component outputs in
`no-callbacks.kt.md`, Handlers and outputs that stay.

### The component is a proxy

- A component is the UI layer's proxy to the logic: it delegates `ComponentContext` and owns navigation, back
  handling, `stateKeeper`, its child components and `Render()`. It holds no mutable state: no
  `MutableStateFlow`, `Channel`, `Job` or `var`. A component is recreated on a configuration change; what it
  held is lost.
- The screen's state lives in a state holder that implements `InstanceKeeper.Instance` and that the component
  obtains with `instanceKeeper.getOrCreate { featureFactory.invoke() }`, so it survives the recreation. The
  keyless `getOrCreate { }` keys the instance by its type, so state holders of different types share one
  `instanceKeeper`; two of the same type need explicit keys.
- The state holder is created through its nested `fun interface Factory`, which the component receives and a
  DI module implements (`arch-domain.md`, Factory: an object created once per screen lifetime), one instance
  per screen; it is never a singleton of a DI module, and the component never calls its constructor
  (`di-manual-constructors.kt.md`).
- A resource only one screen uses (a preloaded asset) is likewise an `InstanceKeeper.Instance` the component
  owns, never an application singleton that other classes warm up; it is freed when the screen closes. It
  loads as a flow shared eagerly in its own scope, so `Render()` reads `.value` without a loading flash after
  recreation:

  ```kotlin
  val compositions = flow { emit(compositionLoader.load()) }.stateIn(scope, SharingStarted.Eagerly, null)
  ```
- Work that must outlive the screen (an upload the user may leave) is not held by the screen's state holder:
  it belongs to an application-scoped service with its own state, and the state holder only exposes that
  state. Whether leaving the screen must cancel the work decides which of the two holds it.

### One state

- A component exposes one state model for its screen (`state: StateFlow<CheckoutState>`), combining its state
  holders and the preferences the screen shows, beside its `on<Event>` handlers and its outputs. A second
  `StateFlow` property for the same screen is folded into that model. Fields that mean different things stay
  different fields inside it: the query the list applies and the text the user is typing are two fields.
- A state holder with several fields keeps one `MutableStateFlow<State>` of a state model, not one flow per
  field (`.claude/docs/lint/coroutines.kt.md` for writing it).
- `init` is one block per action (back handling, the initial load, one flow collection each), not one block
  for all.

### Coroutines in a component and a state holder

- When a component collects a flow, its scope is a `private val` field (`.claude/docs/architecture/coroutines.kt.md`), built from the
  component's lifecycle with the lifecycle-bound `coroutineScope(…)` extension and passed to `launchIn`:

  ```kotlin
  private val mainCoroutineScope = coroutineScope(Dispatchers.Main.immediate)
  ```
- A state holder runs on the main dispatcher; the I/O and long computations it starts name the IO dispatcher
  or scope at the call (`.claude/docs/architecture/coroutines.kt.md`).

### Dialogs

- A dialog with a flow and state of its own (a sign-in with steps) is its own child component, hosted by the
  component of the screen that opens it, not by the root.
- A one-off confirmation or precondition prompt is shown from the component that already owns the flow,
  through the project's existing dialog mechanism; it gets no component, navigation configuration or screen
  of its own.
