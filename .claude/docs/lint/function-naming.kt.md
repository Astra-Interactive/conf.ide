## Kotlin: Function naming

A function is named with a verb that says what happens; the usual verbs are the table of `clean-code.kt.md`,
Names. Three rules of the architecture detekt rule set enforce the parts with a fixed shape. Whether a verb says
what happens as plainly as the table's, and whether a name is a bare noun (`titleStyle()`), stay the reviewer's
call.

### Names that keep their own

These functions keep their names, bare noun or banned first word alike:

1. `getState()` in a class whose name ends in `ViewModel`, the view model's state accessor. The reviewer allows
   it only in a project whose view models already declare it;
2. every `override`, whose name the overridden declaration fixes;
3. an `operator` function (`operator fun invoke`, `operator fun get`);
4. a function whose name starts with `provide`, a DI provider;
5. a function annotated `@Composable` or `@Test`, named by `compose.kt.md`, Naming, and by the `testing-kotlin`
   skill;
6. a `Modifier` extension, named like Compose's modifiers (`padding`, `background`; `compose.kt.md`, Naming);
7. an overload of a library function that only changes a parameter's type (`tween(duration: Duration, …)` beside
   Compose's `tween(durationMillis)`);
8. a function of a design-system `<Component>Defaults`, named as Google's Compose API guidelines and Material name
   it (`GlassButtonDefaults.colors()`, as `ButtonDefaults.buttonColors()`).

`FunctionVerb` skips 1–5; 6–8 are the reviewer's.

### Banned first words

The first word of a function name is never `get`, `map`, `make`, `do`, `handle` or `process`. `map` is the word of
collections (`toContent`, not `mapToContent`); the others say nothing about what happens. The first word is the
name up to its first uppercase letter or `_`; the same letters later in the name are not banned
(`buildDoorMap`, `isProcessed`).

```kotlin
// Bad
fun mapToContent(plan: Plan): PlanContent
fun handleClick()
fun getUser(id: UserId): User?

// Good
fun Plan.toPlanContent(): PlanContent
fun onPurchase()
fun findUser(id: UserId): User?
```

`FunctionVerb` reports every named function, a local one included, whose first word is banned, unless Names that keep
their own 1–5 applies.

### Verb return types

A verb of the table that fixes the return type keeps it: `create…` and `parse…` return `Result`, `find…` returns a
nullable type, `is…`, `has…`, `can…` and `should…` return `Boolean`, `format…` returns text. A function that
returns something else takes another verb.

```kotlin
// Bad
fun findPlan(id: PlanId): Plan
fun parseOrder(raw: String): Order

// Good
fun findPlan(id: PlanId): Plan?
fun parseOrder(raw: String): Result<Order>
```

`VerbReturnType` reports a function whose first word is one of these verbs and whose return type, declared or
inferred from an expression body, does not match: a `find…` may also return a collection, a sequence, a map or an
array, text is a `String` or another `CharSequence`, and a nullable `Result`, `Boolean` or text is a mismatch. It
does not report a return type it cannot resolve (an unresolved type, a type parameter, a platform type), an
`override`, a `@Composable` or `@Test` function, a test source, nor a `create…` function of a companion object,
which `CompanionFactoryFunction` reports.

### A stored value is a `val`

A function with no arguments that only returns a stored value is a `val`.

```kotlin
// Bad
class Cart(private val lines: List<Line>) {
    fun lines(): List<Line> = lines
}

// Good
class Cart(val lines: List<Line>)
```

`PropertyAsFunction` reports a function with no parameters and no receiver whose whole body is a property name
(`= lines`, `= this.lines`, `{ return lines }`), where that name is a property of the enclosing class or object (a
property in its body or a `val`/`var` constructor parameter), or, for a top-level function, a top-level property
of the same file. It skips `override`, `suspend` and `@Composable` functions and extensions. A function that
returns another object's property (`= state.value`) or a computed value is the reviewer's call.
