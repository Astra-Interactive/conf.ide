## Kotlin: Function body

How a function builds a local result and when a private function is written inline. Each section ends with the
rule of the architecture detekt rule set that enforces it and what that rule reports; what it does not report is
the reviewer's call.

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
than following a name. It stays a function only where a rule extracts it: a body over the `LongMethod` or
`NestedBlockDepth` limit (`clean-code.kt.md`, Functions), a `when` branch that is its own `@Composable`
(`compose.kt.md`, Branches), a screen-level composable (the `compose-hoisting` skill), a pure transition in `util`
(`arch-domain.md`, Rules live in `util`).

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
