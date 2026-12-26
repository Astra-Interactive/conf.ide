## Code ordering rules

Order declarations predictably inside each class and file (`DeclarationOrder` and `TopLevelConstant`).

### Layout of a file or scope

1. `val` / `var` declarations, configuration, and shared state come first, before any function. A secondary
   constructor follows them, before the functions (`DeclarationOrder`). In a type-free file (such as a `util`
   or composable file), top-level constants stay at the top before functions (`DeclarationOrder`); in any
   non-composable file that declares a class, interface, enum or object, top-level constants are forbidden
   (`TopLevelConstant`) and move into the type's `companion object` (or into the `object`).
2. **Retired.** Callee-before-caller function ordering (`CalleeBeforeCaller`) is no longer required; functions
   still sit after properties and secondary constructors (rule 1) and before `init` blocks (rule 3) (number
   left unused to preserve rule IDs).
3. `init` blocks follow the last function; only nested types and the `companion object` come after them.
   Every property sits above the functions (rule 1), so it is initialized before any `init` block runs
   (`DeclarationOrder`).
4. **Retired.** Private helpers may sit in any order alongside the functions that call them (number left
   unused to preserve rule IDs).
5. Preserve this ordering when refactoring existing code.

```kotlin
class CartViewModel(
    private val cartRepository: CartRepository,
    private val ioDispatcher: CoroutineDispatcher
) : ViewModel() {
    private val state = MutableStateFlow<CartState>(CartState.Loading)

    private suspend fun loadCart() {
        state.value = withContext(ioDispatcher) { cartRepository.loadCart() }
    }

    init {
        viewModelScope.launch { loadCart() }
    }

    init {
        cartRepository.cartChanges
            .onEach { _ -> loadCart() }
            .launchIn(viewModelScope)
    }
}
```

### Exception: `companion object` is always last

Inside a class the `companion object` is the last declaration, and class-level constants (`const val`,
shared defaults, keys, limits) live there. Rule 1 covers instance properties and top-level properties
only; it does not pull constants to the top of the class.

This holds for a DI module and for an `interface` too: both keep their constants in a `companion object`. A
top-level constant (`TopLevelConstant`) or a `private object` beside a class that only holds that class's
constants is forbidden; move class-owned constants into its `companion object`. A composable file declares
no class; its top-level constants and `private object` of constants follow `compose.kt.md`, Constants of a
composable.

```kotlin
// Bad
private object FeatureFlagModuleDefaults {
    val ReloadInterval = 1.minutes
}

internal class FeatureFlagModule(coreModule: CoreModule) {
    val featureFlagReloader = IntervalFeatureFlagReloader(FeatureFlagModuleDefaults.ReloadInterval, coreModule.ioScope)
}

// Good
internal class FeatureFlagModule(coreModule: CoreModule) {
    val featureFlagReloader = IntervalFeatureFlagReloader(RELOAD_INTERVAL, coreModule.ioScope)

    companion object {
        private val RELOAD_INTERVAL = 1.minutes
    }
}
```

```kotlin
class OrderPricing(
    private val taxRate: Double
) {
    private val priceCache = mutableMapOf<OrderId, Money>()

    private fun applyTax(subtotal: Money): Money = subtotal * (1 + taxRate)

    fun computePrice(order: Order): Money {
        if (order.items.size > MAX_ITEMS) return Money.ZERO
        return priceCache.getOrPut(order.id) { applyTax(order.subtotal) }
    }

    fun computeRefund(order: Order): Money = applyTax(order.refundableSubtotal)

    companion object {
        private const val MAX_ITEMS = 100
    }
}
```

### Exception: the preview block of a composable file

Previews close a composable file, and everything that only previews use (constants, fixtures, helper
composables) sits in that block, before the first function that uses it, never at the top of the file. The
Compose rule (`compose.kt.md`) gives the shape.
