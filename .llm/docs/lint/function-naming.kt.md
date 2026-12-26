## Kotlin: Function naming

A function is named with a verb that says what happens; the usual verbs are the table of `clean-code.kt.md`,
Names. `VerbReturnType` of the architecture detekt rule set enforces verb return types, and detekt's
`FunctionNaming` excludes test source sets (`**/test/**`, `**/testFixtures/**`, `**/*Test/**`) so
`GIVEN_…_WHEN_…_THEN_…` test names need no suppression. Whether a verb says what happens plainly, whether a name
uses a vague first word (`get`, `map`, `make`, `do`, `handle`, `process`) and whether a name is a bare noun
(`titleStyle()`) stay the reviewer's call (`review-manual-checks.md`).

### Names that keep their own

These functions keep their names, bare noun or vague first word alike:

1. `getState()` in a class whose name ends in `ViewModel`, the view model's state accessor (only in a project
   whose view models already declare it);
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

A function with no arguments that only returns a stored value should be a `val` property rather than a getter
function (reviewer guideline; `PropertyAsFunction` is no longer linter-enforced).
