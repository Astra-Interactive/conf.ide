## Architecture patterns

Choose a pattern when concrete complexity demands it (`clean-code.md`, Design patterns). Before adding a
custom abstraction, check the project's existing code and dependencies (for Astra-Interactive repositories
using `ru.astrainteractive.*`, check `ecosystem-catalog.md`).

### Pattern map

| Symptom | Pattern | Kind / Package | Kotlin idiom | Rust idiom |
|---|---|---|---|---|
| Branching policy or selectable algorithm | Strategy / Policy | `policy/` or `strategy/` (built-in role kind); contract in `api/` when swappable | `fun interface` or `interface` in `api/`, `class` or `object` in `policy/` or `strategy/` | `trait` in `api/`, structs in `policy/` or `strategy/` |
| Cross-cutting behaviour around a contract (retry, cache, metrics, rate limit) | Decorator | `decorator/` (`Kind.IMPLEMENTATION`) | Class wrapping contract + extension factory in `decorator/<Contract>Ext.kt` returning the contract interface | Struct wrapping `Arc<dyn Contract>` + `trait <Contract>Ext` in `decorator/<contract>_ext.rs` returning `Arc<dyn Contract>` |
| Multi-step assembly with defaults or validation | Builder | `builder/` (built-in role kind) | Immutable builder or DSL class in `builder/` | Consuming or typestate builder struct in `builder/` |
| Ordered multi-stage transformation or filtering | Pipeline | `pipeline/` (built-in role kind) | Stage classes in `pipeline/` (implementing a stage contract in `api/` when extensible) | Stage structs or `Vec<Arc<dyn Stage>>` in `pipeline/` |
| Distinct lifecycle modes or rich state transitions | State | Types in `model/` (never a `state/` role kind); simple transitions in `util/`, state machine in `policy/` | `sealed interface` in `model/` + transitions in `util/<State>Ext.kt` or machine class in `policy/` | `enum` in `model/` + consuming transitions in `util/<state>_ext.rs` or machine struct in `policy/` |
| Translating an external library, API or protocol into project terms | Adapter | Technology package (`ktor/`, `exposed/`, `sqlx/`) or sub-context `integration-<system>`; never `adapter/` | Implementation class in technology package implementing the `api/` contract | Struct in technology module or standalone `impl Contract for ForeignType` in `<tech>/<type>_<contract>.rs` |
| Reusable pagination, caching or async fetch over a data source | Coordinator + Source | `core/` (2+ units) or existing library | Source interface + reusable coordinator class | Source trait + reusable coordinator struct |

Never create a package named `adapter/` (`package-layout.md`, Concepts and kinds 10): place adapters in
the technology package named after the external library or in an `integration-<system>` sub-context
(`arch-context.md`, The anti-corruption layer).

### Boundary between `util/` and role classes

Keep `util/` for short, pure, stateless operations on types and model rules (`arch-domain.md`, Rules live
in `util`). Move logic out of `util/` into a role class once any of these limits is crossed (enforced by
`UtilComplexity` and checked on write by `util-guard`):

- body length exceeds **35 non-empty, non-comment lines**;
- a `when` (Kotlin) or `match` (Rust) has **4 or more non-trivial branches** (a branch is non-trivial when
  its body has more than one statement or contains nested control flow; pure one-line lookup/dispatch
  tables stay allowed in `util/`);
- total non-trivial branches (`if`, `else if`, `for`/`while`/`loop`, `&&`, `||`, plus non-trivial
  `when`/`match` branches) exceed **6**.

Built-in role kinds (`DEFAULT_ROLE_KINDS` — 10 words, no extra config required):
`policy`, `strategy`, `builder`, `pipeline`, `codec`, `parser`, `formatter`, `resolver`, `paginator`,
`spec`. `state` is intentionally omitted so state types remain in `model/`. Add another role word to
`roleKinds` (Kotlin) or `role-kinds` (Rust) only when none of the 10 fits.

Role kinds may import `api`, `model`, `util` and other role kinds (`unit-dependencies.md`, Inside a unit),
so a class in `policy/` or `pipeline/` can implement a contract in `api/` or coordinate contracts without
becoming a `util` helper.

### `fun interface` in Kotlin constructors

`TestSeam` forbids bare function-typed constructor parameters (`(Order) -> Money`) in production code of
application and plugin units (`di-manual-constructors.kt.md`). When a class needs an injectable
single-method policy, predicate or transform, declare a named `fun interface` in `api/`:

```kotlin
// pricing/api/DiscountPolicy.kt
internal fun interface DiscountPolicy {
    fun computeDiscount(order: Order): Money
}

// pricing/policy/TierDiscountPolicy.kt
internal class TierDiscountPolicy(private val rates: Map<Tier, Double>) : DiscountPolicy {
    override fun computeDiscount(order: Order): Money = /* ... */
}
```

Wiring and tests can pass either a named implementation or a SAM lambda (`DiscountPolicy { order -> ... }`)
while keeping constructor signatures explicit and passing `TestSeam`.

### Decorators

Place contract wrappers in `decorator/` (`Kind.IMPLEMENTATION`). Name each decorator class by the
behaviour it adds, without a `Decorator` suffix (`RetryingPaymentGateway`, `CachingPriceResolver`).

Keep extension factories in a separate file `decorator/<Contract>Ext.kt` (Rust: a `trait <Contract>Ext`
in `decorator/<contract>_ext.rs`) returning the contract interface or trait so one type family stays per
file and concrete implementation visibility stays `internal` / `pub(crate)`:

```kotlin
// payment/decorator/PaymentGatewayExt.kt
internal fun PaymentGateway.withRetry(maxAttempts: Int): PaymentGateway =
    RetryingPaymentGateway(delegate = this, maxAttempts = maxAttempts)
```
