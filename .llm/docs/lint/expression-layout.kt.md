## Kotlin: Expression layout

How a declaration, a guard, a condition and a call are laid out across lines, and how a call chain reads. Each
section ends with the rule of the architecture detekt rule set that enforces it and what that rule reports; what
it does not report is the reviewer's call.

### Expression bodies

An expression body (`fun f() = …`) is used only when the signature and the body are one line: `=` never ends a
line, `= when {`, `= transaction {` and the like are block bodies, and a signature that wraps takes a block body.
A body that would wrap after `=` is a block body with an explicit `return`.

```kotlin
// Bad
internal fun Modifier.cardCanvas(): Modifier =
    canvasAnchoredToCard(CARD_TOP_IN_CARD_ART)

// Good
internal fun Modifier.cardCanvas(): Modifier = canvasAnchoredToCard(CARD_TOP_IN_CARD_ART)
```

`ExpressionBodyOnOneLine` reports an expression-body function whose text, from its first modifier keyword (or
`fun`) to the end of its body, holds a line break: a wrapped signature, a break after `=` or inside the body.
Annotations and KDoc above the declaration do not count. It does not check whether the one line fits
`MaxLineLength`.

### Property initializers

A property initializer starts on the line of its `=`, whatever follows: `=` never ends a line here either. An
initializer that does not fit wraps inside itself: arguments as Arguments says, a chain one call per line with
the receiver kept on the line of `=`.

```kotlin
// Bad
override val model: StateFlow<TagsSelectorState> =
    tagsSelectorFeature.state.asStateFlow()

// Good
override val model: StateFlow<TagsSelectorState> = tagsSelectorFeature.state.asStateFlow()

// Good, when the one-line form does not fit
override val model: StateFlow<TagsSelectorState> = tagsSelectorFeature
    .state
    .asStateFlow()
```

`PropertyInitializerOnDeclarationLine` reports a property or a destructuring declaration (`val (id, total) =`)
whose initializer starts on a later line than its `=`, a comment that ends the line of `=` included. It judges
only where the initializer starts: one that starts on the line of `=` and then spans several lines passes,
whether or not it would fit on one line. A delegate (`by lazy {`), an accessor body (`get() = …`) and a
parameter's default value are not initializers.

A property whose declaration fits the project's detekt `MaxLineLength` (120 when none is set) is one line, with
its initializer. A call with three or more arguments still wraps (Arguments).

`PropertyDeclarationOnOneLine` reports a property whose initializer starts on the line of its `=` and then wraps (a
chain split one call per line, wrapped arguments, a lambda with one statement) although the declaration written
on one line fits `MaxLineLength`, measured with its indentation and what follows on the last line. It does not
report an initializer that holds a comment, a multi-line string, a `when`, a `try`, an object literal, a braced
block other than a one-statement lambda (an `if` with braces included), or a call with three or more arguments,
trailing lambdas counted; nor a declaration whose head before the initializer spans lines, a delegate or a
destructuring declaration.

### Guards

An `if` whose whole body is one `return` (a labelled one included) is one line without braces when it fits the
project's detekt `MaxLineLength` (120 when none is set): `if (!isVisible) return@LaunchedEffect`.

`GuardIfBraces` reports an `if` without `else` whose braces hold one `return` and nothing else, when
`if (condition) return …` has no line break and fits `style.MaxLineLength.maxLineLength` from the column of the
`if`. A condition or a returned value that spans lines is not reported.

### Guards in functions

Early returns and guard clauses come before nesting. A function whose block body is one `if` without `else` around
two or more statements is a guard: the condition is inverted, `if (!condition) return`, and the body follows it.
An `if` around one statement stays as it is: the guard would only add lines.

```kotlin
// Bad
fun restoreSession(session: Session) {
    if (session.isActive) {
        cache.warm(session.userId)
        analytics.trackRestore()
    }
}

// Good
fun restoreSession(session: Session) {
    if (!session.isActive) return
    cache.warm(session.userId)
    analytics.trackRestore()
}
```

`FunctionSingleIfGuard` reports a function, a local, an anonymous or an overriding one included, whose block body
holds only an `if` without `else` whose braces hold two or more statements. An expression body is not a block.

### Guards in lambdas

A lambda whose whole body is one `if` without `else` around two or more statements is a guard with a labelled
return, in `pointerInput`, `LaunchedEffect`, `launch`, `forEach` alike. An `if` around one statement stays as it
is: the guard would only add lines.

```kotlin
// Bad
LaunchedEffect(isVisible) {
    if (isVisible) {
        delay(AutoHideDelay)
        onHide.invoke()
    }
}

// Good
LaunchedEffect(isVisible) {
    if (!isVisible) return@LaunchedEffect
    delay(AutoHideDelay)
    onHide.invoke()
}
```

`LambdaSingleIfGuard` reports a lambda whose only statement is an `if` without `else` whose braces hold two or
more statements. A function body is `FunctionSingleIfGuard`'s.

### Boolean operators

A condition that does not fit on one line is never wrapped at `&&` or `||`; it is split in the order of
`clean-code.kt.md`, Layout.

```kotlin
// Bad
if (current is CheckoutState.Content && current.stage == CheckoutStage.PAYMENT &&
    !current.isBusy && current.cart.expiresAt > now
) {
    current.copy(isBusy = true)
} else {
    current
}

// Good
if (current !is CheckoutState.Content) return current
val isPaymentStage = current.stage == CheckoutStage.PAYMENT
val isIdle = !current.isBusy
val isCartAlive = current.cart.expiresAt > now
if (isPaymentStage && isIdle && isCartAlive) return current.copy(isBusy = true)
return current
```

`BooleanOperatorWrapping` reports a line break directly before or after `&&` or `||`. It does not check how the
condition was split.

### Arguments

A call with three or more arguments puts each argument on its own line, whether or not it would fit. A trailing
lambda counts as an argument: `remember(icon, label) { … }` has three, so `icon` and `label` go on their own lines
and the lambda follows the closing parenthesis.

```kotlin
// Bad
current.copy(stage = CheckoutStage.SUCCESS, isBusy = false, expiresAt = result.expiresAt)

// Good
current.copy(
    stage = CheckoutStage.SUCCESS,
    isBusy = false,
    expiresAt = result.expiresAt
)
```

`ArgumentPerLine` reports a call, a constructor call or a supertype constructor call (`: Base(a, b, c)`) with three
or more arguments, trailing lambdas counted, where an argument inside the parentheses does not start on its own
line (a comment before it is skipped). Annotation arguments and the place of the closing parenthesis are not
checked.

A call with one or two arguments keeps them on one line when the call fits `MaxLineLength`.

`CallFitsOnOneLine` reports a call, a constructor call or a supertype constructor call with one or two arguments,
a trailing lambda counted, whose parenthesized argument list holds a line break although the line, with the list
written as `(a, b)`, fits `MaxLineLength`: the line is measured whole, with its indentation, what precedes the
parenthesis and what follows the closing one. It does not report a call where an argument spans lines or a
comment sits in the argument list, nor annotation arguments.

### Calls on values

A call on a property or a parameter is written with `.invoke()`, so the reader sees a value being called, not a
declared function: a lambda, a `Provider`, a `Factory`, a use case with `operator fun invoke`.

```kotlin
// Bad
val viewModel = splashViewModelProvider()
val result = ratePlayerUseCase(player)

// Good
val viewModel = splashViewModelProvider.invoke()
val result = ratePlayerUseCase.invoke(player)
```

`ExplicitInvoke` reports an unqualified call `name(…)` where `name` is a parameter of an enclosing function or
lambda, a constructor parameter or property of an enclosing class or object, or a local `val`/`var` declared above
the call. It misses a qualified call (`component.onBack()`), a name that a function declared anywhere in the file
or imported into it shadows, and a top-level `val`; the reviewer checks those.

### Arithmetic before a trailing call

One arithmetic operator (`+`, `-`, `*`, `/`, `%`) directly before a trailing call (`.sp`, `.dp`, `.toInt()`,
`.coerceIn(…)`) is written as its named function (`plus`, `minus`, `times`, `div`, `rem`), so the chain reads left
to right without parentheses. Two or more operators before a trailing call: a named `val` first, then the call;
`a.times(b).plus(c)` is never written. An expression with no trailing call keeps its operators
(`subtotal * (1 + taxRate)`).

```kotlin
// Bad
lineHeight.isEm -> (fontSize.value * lineHeight.value).sp

// Good
lineHeight.isEm -> fontSize.value.times(lineHeight.value).sp
```

`OperatorBeforeTrailingCall` reports parenthesized arithmetic as the receiver of a call or a property
(`(a * b).sp`), nested parentheses counted, and a chain of two or more `plus`, `minus`, `times`, `div` and `rem`
calls. String concatenation is left alone; telling it apart takes the expression's type, so the rule needs type
resolution (`RequiresAnalysisApi`).

### Safe casts

Where mikro-core (`ru.astrainteractive.klibs.mikro.core`) is on the unit's classpath, or in the project's version
catalog (added as `error-handling.kt.md`, Coroutines, says), a safe cast is `value.tryCast<T>()`
(`ru.astrainteractive.klibs.mikro.core.util.tryCast`), never `value as? T`: the chain reads left to right without
parentheses. Its receiver is a non-null `Any`, so a nullable value takes `?.tryCast<T>()`. `tryCast` is `inline`
with a `reified` type, so a cast to a type built from a type parameter that is not `reified` keeps `as?`. A
project without mikro keeps `as?`.

```kotlin
// Bad
val items = (state as? CheckoutState.Content)?.items

// Good
val items = state.tryCast<CheckoutState.Content>()?.items
```

`TryCastOverSafeCast` reports an `as?`, and speaks only when mikro-core is in the project's version catalog: the
Gradle plugin then sets its `mikroCore` option and switches detekt's own `SafeCast`, which asks for `as?`, off. A unit
that has mikro-core on its classpath while the catalog has none is the reviewer's. It does not report a cast to
a type that names a type parameter that is not `reified`.
