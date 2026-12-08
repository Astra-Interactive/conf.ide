## Kotlin: coroutine calls

How a `StateFlow` is read and written, how a single-job scope and `runBlocking` are called, and which thread
locks and child-scope forms are written. Which scope a class owns, where its work runs and how a launch is
guarded are in `.claude/docs/architecture/coroutines.kt.md`. Each point names the linter check that enforces
it; a point the linter does not check is the reviewer's call and says so.

- A `StateFlow` always holds a value. Read it with `.value`, or with `first()` in `suspend` code, never
  inside `withTimeout` or `withTimeoutOrNull`: the read cannot wait, so the timeout never fires and only
  hides what the code does. A timeout wraps a call that can actually wait: a network call, a `SharedFlow`
  without replay, `first { predicate }` on a flow whose current value may not match. The linter's
  `StateFlowTimeout` check reports an argument-less `first()` on a receiver typed `StateFlow` or
  `MutableStateFlow` inside `withTimeout` or `withTimeoutOrNull`; any other read of a `StateFlow` inside a
  timeout is the reviewer's call.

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
  belong to `SharedFlow`. The linter's `MutableStateFlowEmit` check reports `emit` and `tryEmit` on a property
  of the enclosing class or file declared as `MutableStateFlow<…>` or initialised with `MutableStateFlow(…)`;
  any other `MutableStateFlow` receiver, and the choice between `update` and `.value =`, is the reviewer's
  call.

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
  equals the current one. The linter's `ImpureUpdateLambda` check reports an assignment in the lambda to a
  name declared outside it; the rest of this point is the reviewer's call.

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

- Every `launch` on a single-job scope (`viewModelScope.asSingleJobScope()`) is passed its mode, never left to
  the default: skip while running for a purchase, cancel the previous for a search. The linter's
  `SingleJobLaunchMode` check reports a `launch` without a mode on a scope declared directly as
  `… .asSingleJobScope()`; any other single-job scope is the reviewer's call.
- `runBlocking` appears only in a `main` function and, inside a technology package, where the platform
  demands a blocking callback. The linter's `RunBlockingOutsideBoundary` check reports `runBlocking` in main
  sources outside a top-level `main` function and outside a technology package; whether a call inside a
  technology package answers a blocking callback is the reviewer's call. A test runs
  coroutines in `runTest`, never in `runBlocking` (the `testing-kotlin` skill); the linter's
  `RunBlockingInTest` check enforces it.
- Shared mutable state is never guarded by a thread lock: `synchronized`, `@Synchronized`, `@Volatile` and
  `java.util.concurrent.locks` are not used; what guards it instead is in
  `.claude/docs/architecture/coroutines.kt.md`. No linter check covers this point: it is the reviewer's call.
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
  says the same in a form that is harder to read and is not written. No linter check covers this point: it is
  the reviewer's call.
