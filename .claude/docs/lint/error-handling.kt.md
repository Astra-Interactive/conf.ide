## Kotlin: Error Handling — `Result`

### Choosing the failure type

| Situation                                                                               | Use                             |
|-----------------------------------------------------------------------------------------|---------------------------------|
| Absence is the only meaningful failure                                                  | nullable type                   |
| Caller needs to know that it failed and why, but does not branch on the kind of failure | `Result<T>`                     |
| Caller must handle several outcomes differently                                         | per-use-case `sealed interface` |
| Programmer error or broken invariant (`require`, `check`, unreachable branch)           | throw                           |

Never throw for an expected business or validation failure. Throwing is reserved for bugs, with one
exception: a framework that takes a failure only as a thrown exception (a command framework's
`CommandException`). There the exception extends the framework's type, lives in `model`, is thrown only
inside that framework's entry point (`command`), and the handler that turns it into a reply lives in `error`.

### Contract when `Result` is chosen

Choose the failure type from the table above: absence alone uses a nullable type, and outcomes the caller
handles differently use a sealed result. This section applies when that choice is `Result<T>`.
Kotlin's `Result` has a single type parameter, so the failure is always a `Throwable`.
Model domain errors as a sealed hierarchy of exception classes. They
are a payload for `Result.failure`; your own code never throws them.

```kotlin
// model/OrderError.kt: the sealed class and every subclass, one file
sealed class OrderError(message: String, cause: Throwable?) : Exception(message, cause)

class OrderParseError(message: String) : OrderError(message, null)
class OrderClosedError(message: String) : OrderError(message, null)
class OrderNotFoundError(message: String) : OrderError(message, null)
class OrderTimeoutError(message: String, cause: Throwable) : OrderError(message, cause)
class OrderUnknownError(message: String, cause: Throwable) : OrderError(message, cause)
```

```kotlin
fun parseOrder(raw: String): Result<Order> {
    if (raw.isBlank()) return Result.failure(OrderParseError("Order payload is blank"))
    return Result.success(Order(/* ... */))
}

// util/OrderExt.kt
fun Order.ensureOpen(): Result<Order> {
    if (closed) return Result.failure(OrderClosedError("Order ${id.value} is closed"))
    return Result.success(this)
}
```

### Where error types live

- An error type that a contract's signature names, or that its implementations return in `Result.failure`,
  lives in the `model/` package of that contract's level, in one file with its whole hierarchy:
  `model/OrderError.kt` holds `OrderError` and every subclass.
- A per-use-case sealed result (`CreateOrderResult`) lives in the same `model/`, with its failure variants
  nested next to the success ones.
- Any other error type, or error hierarchy with its subclasses, is its own file in the `model/` of the level
  that uses it, even one that never leaves one class, never a private class inside the file that returns or
  throws it.
- An old `exception/` package stays as it is; new error types of its concept still go to `model/`.

### Boundaries: converting exceptions

`runCatching` is allowed only around code you do not own that throws: third-party clients, I/O,
serialization. Translate the caught exception into a domain error right there, so inner layers never
see library exceptions.

The mapping is exhaustive:

1. Before writing it, list every exception that can reach it: the exception classes of the library and
   every `throw`, `error(…)`, `require` and `check` on the path of the wrapped call (read with `ksrc`,
   `ksrc.kt.md`), the exceptions its documentation names, and every throw site of the code inside the block.
2. Each listed exception gets its own branch and maps to its own specific domain error with its own message.
3. The last branch maps any other `Throwable` to the family's unknown error, which carries it as the cause:
   nothing is dropped, so this branch is not the broad catch `no-workarounds.md` forbids. In `suspend` code
   `CancellationException` is rethrown before the mapping (Coroutines), so this branch never wraps it.
4. The mapping itself calls nothing that can throw.

```kotlin
import kotlin.Result.Companion.success

fun fetchOrder(id: OrderId): Result<Order> {
    return runCatching { thirdPartyClient.fetchOrder(id.value).toOrder() }
        .fold(
            onSuccess = ::success,
            onFailure = { t ->
                val orderError = when (t) {
                    is ThirdPartyNotFoundException -> OrderNotFoundError("No order ${id.value}")
                    is ThirdPartyTimeoutException -> OrderTimeoutError("Order ${id.value} timed out", t)
                    else -> OrderUnknownError("Could not load order ${id.value}", t)
                }
                Result.failure(orderError)
            }
        )
}
```

`mapCatching` and `recoverCatching` are boundary tools in the same sense: use them only when the
transformation or the fallback calls code you do not own that throws.

Do not wrap your own logic in `runCatching`, `mapCatching` or `recoverCatching`. If your code needs
them, it is throwing where it should return `Result.failure`. Never `throw` inside these blocks to
re-label an error; use `fold` as above.

### Coroutines

`runCatching` catches `CancellationException` and breaks structured concurrency. In `suspend` code
rethrow it before doing anything else with the result, through mikro-core's
`Result<T>.propagateCancellationException()` (`ru.astrainteractive.klibs.mikro.core.coroutines`):

```kotlin
import ru.astrainteractive.klibs.mikro.core.coroutines.propagateCancellationException
import kotlin.Result.Companion.success

suspend fun fetchOrder(id: OrderId): Result<Order> {
    return runCatching { thirdPartyClient.fetchOrder(id.value).toOrder() }
        .propagateCancellationException()
        .fold(
            onSuccess = ::success,
            onFailure = { t -> Result.failure(/* the exhaustive mapping of Boundaries */) }
        )
}
```

When mikro-core is in the project's version catalog but the unit does not depend on it yet, add the
catalog's mikro-core alias to the unit's dependencies: the version is already the project's choice. Only in
a project with no mikro in its version catalog is the check written inline, and then as
`.onFailure { t -> if (t is CancellationException) throw t }` right after `runCatching`.

### Composing fallible steps

`Result` has no `flatMap`. Chain steps with `getOrElse` and an early return; the happy path stays
flat and nothing is thrown.

```kotlin
fun computeOrderTotal(raw: String): Result<Money> {
    val order = parseOrder(raw).getOrElse { t -> return Result.failure(t) }
    val openOrder = order.ensureOpen().getOrElse { t -> return Result.failure(t) }
    return Result.success(openOrder.total)
}
```

Use `map` for a pure transformation of the success value and `recover` for a fallback value:

```kotlin
val total: Result<Money> = parseOrder(raw).map(Order::total)

val totalOrZero: Result<Money> = total.recover { _ -> Money.ZERO }
```

### Consuming a `Result`

Use `fold` when you need one final value, and `onSuccess`/`onFailure` for side effects such as
logging:

```kotlin
val response: HttpResponse = result.fold(
    onSuccess = HttpResponse::ok,
    onFailure = { t -> HttpResponse.badRequest(t.message ?: "Invalid order") }
)

result
    .onSuccess { order -> logger.info("Loaded order ${order.id}") }
    .onFailure { t -> logger.warn("Could not load order", t) }
```

`getOrThrow` is allowed only where throwing is the intended contract: tests, startup validation, or
integration with an API that requires exceptions. Never use it to skip handling a failure.

Log a failure once, at the call site that has enough context. Do not log and rethrow, and do not
discard a `Result` without consuming it.

### Naming a `Throwable`

A variable or parameter that holds a `Throwable` is named `t`: a `catch` parameter
(`catch (t: IOException)`), a lambda parameter (`getOrElse { t -> … }`, `onFailure { t -> … }`,
`CoroutineExceptionHandler { _, t -> … }`), a function parameter (`fun toOrderError(t: Throwable)`) and a
test local holding an exception. It is short and never shadows the logger's `error { }`. This is the one
exception to the descriptive names of `no-it.kt.md`. A name keeps its role instead:

- a second throwable in the same scope (`cause` in a cause chain, `ioException` beside `t`);
- a parameter of an `override`, which keeps its supertype's name (`no-it.kt.md`);
- a field or a lambda parameter of a domain type that is not a `Throwable` (`failure: PaymentFailure`).

`ThrowableName` of the architecture detekt rule set reports a `catch` parameter, a lambda parameter and a function
parameter whose type is `Throwable` or a subtype, nullable included, and whose name is neither `t` nor `_`. It
skips a parameter of an `override` function, and one inside a `catch`, a function or a lambda that already has a
parameter named `t`; a second throwable declared another way is the reviewer's. It needs type resolution, so it
reports only in `architectureLint`, and a lambda parameter whose type does not resolve is not reported. A
constructor parameter, a property and a local `val`, the test local holding an exception included, are not
checked.
