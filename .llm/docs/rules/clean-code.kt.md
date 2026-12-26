## Kotlin: Clean code

The judgment of a Kotlin edit that no checker makes; the shared rules are `clean-code.md`.

### Names

* A variable, function, class, file or module has a name that says what it means. A vague name (`data`, `temp`,
  `foo`, `manager`, `handler`) is used only where the meaning is obvious.
* A function is named with a verb that says what happens; one that returns a value is never a bare noun
  (`cardSegments()`, `featureShortcuts()`, `titleStyle()` mislead). The usual verbs; another verb is fine when it
  says what happens as plainly:

  | Verb | When | Example |
  |---|---|---|
  | `select` | one of fixed values, chosen by a condition | `selectCardSegments(stage)` |
  | `resolve` | a value from several sources or by precedence, a `@Composable` reading the theme included | `resolveTitleStyle(size)` |
  | `build` | a new object or list assembled from parts | `buildShortcuts()` |
  | `create` | an aggregate factory with a rule, returning `Result` | `createJail(name, location)` |
  | `compute` | a number or geometry | `computeOpacity(distance)` |
  | `format` | a value turned into text for display | `formatPrice(plan)` |
  | `parse` | text turned into a value, returning `Result` | `parseOrder(raw)` |
  | `find` | a lookup that may return `null` | `findPlan(id)` |
  | `load` / `fetch` | a read from storage / from the network | `loadOffer()`, `fetchExchangeRate()` |
  | `save` / `send` / `notify` | a write, a dispatch | `notifyPurchaseFailed()` |
  | `is` / `has` / `can` / `should` | a `Boolean` predicate | `isSentenceOver(now)`, `canRead(user)` |
  | `to<Type>` | a conversion that copies; an extension | `Plan.toPlanContent()` |
  | `as<Type>` | a view over the same object, no copy; a Compose resource read as what it shows | `asStateFlow()`, `asPainter()` |
  | `remember<Thing>` | a `@Composable` that calls `remember` | `rememberAppearProgress(...)` |
  | `on<Event>` | a view-model handler of a user action, one per action; one `onAction(action)` where the project already dispatches so | `onPurchase()` |
  | `update<Thing>` | a state transition | `updateContent { }` |

### Functions

* Logic is not duplicated. A short call chain repeated at each use is not duplication: it is written out at each
  use, never shared through a private generic helper.
* Before writing a helper, find the one that exists in the project or in a library it already depends on, and
  use it.
* No class or function wraps a setup step or a call the project or its libraries already provide: a folder is a
  path passed inline (`dataFolder.resolve("cache")`), a library's own factory is called directly. A convenience
  abstraction that one call site uses is not written; that call site passes the value. An Adapter or a Decorator
  is not a wrapper in this sense: it changes an interface or adds behaviour.
* No overly complex one-liners, and no advanced language feature unless it makes the code easier to read; the
  checked limits are `function-body.kt.md`, Size. Another developer understands the code without a long
  explanation.

### Constructors

* Never instantiate concrete dependencies inside constructors, constructor default parameters, fields or methods;
  create them at the composition root / DI module and pass them in (`di-manual-constructors.kt.md`).
* Use a named `fun interface` in `api/` for injectable single-method strategies in constructors so call sites can
  pass lambdas while satisfying `TestSeam` (`patterns.md`).

### Layout

* A declaration over `MaxLineLength` (120 when unset) is shortened before it is wrapped: a call that changes nothing
  goes (`asStateFlow()` on a `StateFlow`), so does a name that repeats the class; a long receiver becomes a `val`.
* Name lambda parameters explicitly in multiline lambdas (`MultilineLambdaItParameter`); single-line `it` is
  allowed.
* A long condition is split with a guard clause for clauses later ones depend on (smart cast, null check) or costly
  checks, then a named `val` per remaining clause so the condition reads plainly.
