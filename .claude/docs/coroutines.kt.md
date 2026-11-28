## Kotlin: coroutines

- A `StateFlow` always holds a value. Read it with `.value`, or with `first()` in `suspend` code, never
  inside `withTimeout` or `withTimeoutOrNull`: the read cannot wait, so the timeout never fires and only
  hides what the code does. A timeout wraps a call that can actually wait: a network call, a `SharedFlow`
  without replay, `first { predicate }` on a flow whose current value may not match.

  ```kotlin
  // Bad
  val content = withTimeoutOrNull(1.seconds) { state.first() }

  // Good
  val content = state.value
  ```

- Writing a `MutableStateFlow`: `update { current -> ... }` when the new value depends on the current one;
  `.value =` when it does not. `emit` and `tryEmit` are never called on a `MutableStateFlow`, in `suspend`
  code included: on a `StateFlow` they are the setter under a name that promises a suspension or
  back-pressure that does not exist (`emit` never suspends there, `tryEmit` always returns `true`). They
  belong to `SharedFlow`.

  ```kotlin
  state.update { current -> current.copy(isBusy = false) }   // depends on the current value
  state.value = CheckoutState.Finished                       // does not
  state.emit(CheckoutState.Finished)                         // never
  ```

- The lambda of `update`, `getAndUpdate` and `updateAndGet` is pure: it is a compare-and-set loop, so the
  lambda may run twice, and it cannot suspend. A `var` captured in it to carry a result out is forbidden.
  To know what was stored, call `getAndUpdate` and apply the same pure transition to the previous value
  again; the transition itself is an extension in `util`. `updateAndGet` returns the new value but cannot
  say whether it changed, and `compareAndSet` returns `true` without changing anything when the new value
  equals the current one.

  ```kotlin
  // Bad
  private fun startPayment(): CheckoutState.Content? {
      var started: CheckoutState.Content? = null
      state.update { current ->
          val content = current.tryCast<CheckoutState.Content>() ?: return@update current
          content.copy(isBusy = true).also { busy -> started = busy }
      }
      return started
  }

  // Good: checkout/util/CheckoutStateExt.kt, the pure transition
  internal fun CheckoutState.startPayment(): CheckoutState.Content? {
      if (this !is CheckoutState.Content) return null
      val isPaymentStage = stage == CheckoutStage.PAYMENT
      if (!isPaymentStage || isBusy) return null
      return copy(isBusy = true)
  }

  // Good: the view model
  private fun claimPayment(): CheckoutState.Content? {
      val previous = state.getAndUpdate { current -> current.startPayment() ?: current }
      return previous.startPayment()
  }
  ```

- A coroutine launched from a user action is guarded atomically against a second launch; a flag in the
  state such as `isBusy` is what the UI shows, not a lock: two fast clicks both read `false`. In order:
  1. the project's single-job scope when its library has one (`viewModelScope.asSingleJobScope()`; the mode
     is passed to every `launch`, never left to the default: skip while running for a purchase, cancel the
     previous for a search). A scope derived from the class's own lifecycle scope is not a dependency to
     inject; the DI rule on constructors does not apply to it;
  2. otherwise a compare-and-set on the state through `getAndUpdate` with a pure transition, as above: the
     guard and the `isBusy` display are one write;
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
- A child scope of an existing scope is built as a chain, the parent's context on the left of `plus`:

  ```kotlin
  private val moduleIoScope = coreModule.ioScope.coroutineContext.job
      .let(::SupervisorJob)
      .let(coreModule.ioScope.coroutineContext::plus)
      .let(::CoroutineScope)
  ```

  In `plus` the element on the right wins, so the new `SupervisorJob` replaces the parent's `Job` and stays its
  child. The reversed order (`SupervisorJob(parentJob).plus(parentContext)`) puts the parent's own `Job` back,
  and cancelling the child scope then cancels the parent. `CoroutineScope(context + SupervisorJob(context[Job]))`
  says the same in a form that is harder to read and is not written.
- Shared mutable state is never guarded by a thread lock: `synchronized`, `@Synchronized`, `@Volatile` and
  `java.util.concurrent.locks` are not used, and `runBlocking` appears only where `no-callbacks.kt.md`,
  Threads, allows it. State in a `MutableStateFlow` is written with `update` or `getAndUpdate` (above); where a
  lock is needed, its coroutine replacement is a `Mutex` with `withLock` inside `suspend` functions, the
  state's API then `suspend` (`suspend fun findCode(id: UserId): Code? = mutex.withLock { codes[id] }`) and
  never called through `runBlocking` from blocking code. A test fake runs single-threaded under `runTest` and
  needs no guard.
