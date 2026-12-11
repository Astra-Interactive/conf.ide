## Kotlin: Function body

How long and how deep a function is, which type it asks for, how it builds a local result and when a private
function is written inline. Each section ends with the rule that enforces it, of detekt or of the architecture
detekt rule set, and what that rule reports; what it does not report is the reviewer's call.

### Size

A function is small and keeps its logic shallowly nested, an interface is small, and a line is no knot of nested
scope functions or chained calls. The limits are the project's detekt values, these when the project sets none:

- `LongMethod` reports a function over 60 lines;
- `NestedBlockDepth` reports a function nested deeper than 4 levels;
- `ComplexInterface` reports an interface with more than 10 non-private members, its companion's not counted;
- `NestedScopeFunctions` reports `apply`, `run`, `with`, `let` or `also` called inside another of them;
- `MaxChainedCallsOnSameLine` reports more than 5 chained calls on one line;
- `LargeClass` reports a class over 600 lines;
- `TooManyFunctions` reports a file, class, interface, object or enum with more than 11 functions, private ones
  counted; functions annotated `@Preview` or a standard multipreview annotation (`compose.kt.md`, Previews) are not
  counted; the remedy is `arch-package.md`, Files.

### A function asks for the exact type

A function asks in its signature for the exact type it needs. It never accepts a broader type and then checks or
casts it inside (`is`, `as`, `as?`, `tryCast`) to pick a behaviour or fall back to a default: a failed cast
silently changes behaviour instead of failing to compile.

```kotlin
// Bad: a recipient without a locale silently gets the default text
fun Message.format(recipient: Recipient): String {
    val locale = recipient.tryCast<LocaleOwner>()?.locale ?: defaultLocale
    return render(locale)
}

// Good
fun Message.format(recipient: LocaleOwner): String = render(recipient.locale)
```

Two checks are not this rule's case, because every case is known and handled: narrowing a sealed hierarchy over its
own variants (`if (state !is CheckoutState.Content) return state`), and mapping a caught `Throwable` to domain
errors (`error-handling.kt.md`, Boundaries).

`ParameterTypeCast` reports `is`, `!is`, `as`, `as?` or `tryCast<T>()` on a value parameter of a named function
inside that function. It does not report a parameter of a sealed type or of `Throwable` and its subtypes, a check
that does not narrow the type (an `is` that only tests a nullable parameter for `null`), a parameter of an
`override` (`equals(other: Any?)`), nor a lambda, constructor or `catch` parameter, a property or a local.

### A local result is one expression

A local result is one expression (`map`, `fold`, `sumOf`, `buildList`, `joinToString`), never a `var` that a
loop or a chain of `if`s reassigns.

```kotlin
// Bad
var total = Money.ZERO
for (line in cart.lines) {
    total += line.price
}

// Good
val total = cart.lines.fold(Money.ZERO) { sum, line -> sum + line.price }
```

`ReassignedLocalVar` reports a local `var` whose every assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `++`, `--`)
sits in the body of a `for`, `while` or `do`-`while` loop or in an `if` or `when` branch. It does not report:

- a `var` also assigned anywhere else: in straight-line code, inside a lambda (`forEach { total += … }`) or a
  local function or class;
- a `var` that a loop assigning it also reads other than as the target of its own assignment: a cursor
  (`while (node != null) { node = node.next }`), a value carried from one pass to the next, and
  `total = total + line.price`, whose right side reads `total` (`total += line.price` is reported);
- a name declared again in the same scope, a delegated local, a `var` that is never assigned, a property.

### A private function called from one place is inline

A private function called from one place is written inline at its call site; reading the steps in place is easier
than following a name. A private function stays a function only where a rule extracts it: a body over the
`LongMethod` or `NestedBlockDepth` limit (Size), a `when` branch that is its own `@Composable`
(`compose.kt.md`, Branches), a screen-level composable (the `compose-hoisting` skill), a pure transition in `util`
(`arch-domain.md`, Rules live in `util`). The placement rule for a step of a class (`arch-package.md`, Files) says
where a step lives once it is a function; it does not ask for one to be extracted.

`SingleUsePrivateFunction` reports a `private` top-level or member function with a body that its file calls from
exactly one place inside another named function. Calls are matched by name alone: `this.name()`, `other.name()`
and a call of an imported function of the same name all count, so a second such call silences the rule and a
lone one stands in for the private function's call. It does not report:

- an annotated function (`@Composable` included), an `override`, `operator`, `infix`, `inline`, `tailrec`,
  `external`, `expect` or `actual` function, an extension, a generic function, a local function;
- a file in a `util` package, a test source;
- a name that another function of the file shares (an overload), a function used as `::name`, a recursive one;
- a function with a `return` other than its last statement;
- a call outside a named function's body (a property initializer, an `init` block) or inside a local or anonymous
  class or object in the caller;
- a call where the caller and the function together pass the project's `LongMethod` lines (60 when none is set),
  or where the nesting at the call plus the function's own pass `NestedBlockDepth` (4). Both are approximated from
  the line counts and the nested `if`, loop, `when` and `try` expressions.
