## Kotlin: coroutine scopes and guards

Which scope a class owns, where its work runs, how a launch from a user action is guarded and how shared state
is guarded. The line-level rules of coroutine code (`StateFlow` reads and writes, the pure `update` lambda, the
launch mode of a single-job scope, `runBlocking`, thread locks, the form of a child scope) are in
`.claude/docs/lint/coroutines.kt.md`, where the linter enforces them or the reviewer judges them.

- A coroutine launched from a user action is guarded atomically against a second launch; a flag in the
  state such as `isBusy` is what the UI shows, not a lock: two fast clicks both read `false`. In order:
  1. the project's single-job scope when its library has one (`viewModelScope.asSingleJobScope()`; its launch
     mode in `.claude/docs/lint/coroutines.kt.md`). A scope derived from the class's own lifecycle scope is
     not a dependency to inject; the DI rule on constructors does not apply to it;
  2. otherwise a compare-and-set on the state through `getAndUpdate` with a pure transition, as the `update`
     point of `.claude/docs/lint/coroutines.kt.md` writes it: the guard and the `isBusy` display are one write;
  3. as the fallback `Mutex.withLock {}`, which queues the second click instead of skipping it, so the block
     re-checks the state before acting.

  ```kotlin
  // Bad: a second click launches a second purchase
  fun onPurchase() {
      viewModelScope.launch { checkoutRepository.purchase(order) }
  }

  // Good
  private val purchaseScope = viewModelScope.asSingleJobScope()

  fun onPurchase() {
      purchaseScope.launch(SingleJobMode.SKIP_IF_RUNNING) {
          withContext(dispatchers.io) { checkoutRepository.purchase(order) }
      }
  }
  ```

- A result that arrives later is a `suspend fun`, things that happen are a `Flow`, and a library's callback is
  bridged once at its boundary: `no-callbacks.kt.md`.
- Each subscriber collects things that happen in its own scope (`no-callbacks.kt.md`), the main scope for UI
  and orchestration: `.onEach { event -> … }.launchIn(mainScope)`, where the handler reads the event and the
  platform's main-thread API. Code that runs on the main dispatcher (that
  handler, a view model, a state holder) names the IO scope or dispatcher where it starts I/O or a long
  computation: `ioScope.launch { }` or `withContext(dispatchers.io) { }`. A `suspend` repository call, a
  main-safe one included, is never made directly from a main-dispatcher coroutine: the call site shows that
  the work leaves the main thread. A platform handler that must run synchronously keeps the listener form
  of `no-callbacks.kt.md`.

  ```kotlin
  // Bad: the save runs in the main-scope coroutine
  playerJoinEvents
      .onEach { event -> visitRepository.save(event.playerId) }
      .launchIn(mainScope)

  // Good
  playerJoinEvents
      .onEach { event -> ioScope.launch { visitRepository.save(event.playerId) } }
      .launchIn(mainScope)
  ```

- A coroutine scope a class owns is a `private val` field named for its dispatcher or purpose
  (`mainCoroutineScope`, `moduleIoScope`, `purchaseScope`), and `launch`/`launchIn` receive that field; a scope
  is never created inline at the call (`.launchIn(coroutineScope())`), which hides the lifecycle it is bound
  to. A scope derived from a lifecycle-bound scope (`viewModelScope`, a component's lifecycle) ends with that
  lifecycle; a scope the class builds otherwise is cancelled by its owner's `lifecycle` (`di-manual.kt.md`).
- State in a `MutableStateFlow` is written with `update` or `getAndUpdate`
  (`.claude/docs/lint/coroutines.kt.md`). Where other shared mutable state needs a lock, the coroutine
  replacement of the thread locks that file bans is a `Mutex` with `withLock` inside `suspend` functions, the
  state's API then `suspend` (`suspend fun findCode(id: UserId): Code? = mutex.withLock { codes[id] }`) and
  never called through `runBlocking` from blocking code. A test fake runs single-threaded under `runTest` and
  needs no guard.
