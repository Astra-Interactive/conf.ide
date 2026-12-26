## Kotlin: Function body

How long and how deep a function is and which type it asks for. Each section names the rule of detekt or of the
architecture detekt rule set that enforces it; what it does not report is the reviewer's call.

### Size

A function is small and keeps its logic shallowly nested, an interface is small, and a line is no knot of nested
scope functions or chained calls. The limits are the project's detekt values, these when the project sets none:

- `LongMethod` reports a function over 60 lines;
- `NestedBlockDepth` reports a function nested deeper than 4 levels;
- `ComplexInterface` reports an interface with more than 10 non-private members, its companion's not counted;
- `NestedScopeFunctions` reports `apply`, `run`, `with`, `let` or `also` called inside another of them;
- `MaxChainedCallsOnSameLine` reports more than 5 chained calls on one line;
- `LargeClass` reports a class over 600 lines;
- `TooManyFunctions` uses `ignorePrivate = true` (private functions and functions annotated `@Preview` or a
  standard multipreview annotation are not counted: `compose.kt.md`, Previews) and reports more than **15**
  non-private functions in a file or class (`allowedFunctionsPerFile = 15`, `allowedFunctionsPerClass = 15`),
  or more than **11** in an interface, object or enum (`allowedFunctionsPerInterface`,
  `allowedFunctionsPerObject`, `allowedFunctionsPerEnum = 11`); the remedy is `arch-package.md`, Files;
- `LongParameterList` allows up to 10 constructor parameters and ignores parameters with default values;
- `MagicNumber` ignores property declarations, local variable declarations, ranges and enums;
- `UtilComplexity` reports a production `util/` function with more than 35 non-empty, non-comment body lines,
  4 or more non-trivial `when` branches, or more than 6 non-trivial branches (`domain-shape.kt.md`, Util
  functions; `patterns.md`).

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
