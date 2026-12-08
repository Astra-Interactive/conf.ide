## Kotlin: Clean Architecture

Follow the principles of **Clean Code** by Robert C. Martin, and use a design pattern where it makes the solution
simpler. A checker checks what a rule states as a fixed name, number or shape; everything else in these rules is
the reviewer's call. The checked naming rules are `function-naming.kt.md`, the checked layout rules
`expression-layout.kt.md`.

### Names

* A variable, function, class, file or module has a name that says what it means. A vague name (`data`, `temp`,
  `foo`, `manager`, `handler`) is used only where the meaning is obvious.
* A function is named with a verb that says what happens; one that returns a value is never a bare noun
  (`cardSegments()`, `featureShortcuts()`, `titleStyle()` mislead). Every function that keeps its name, from this
  rule and from the banned first words alike, is `function-naming.kt.md`, Names that keep their own; the banned
  first words and the stored value that is a `val` are in the same document. The usual verbs; another verb is fine
  when it says what happens as plainly:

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

* A function is small, does one job, and keeps its logic shallowly nested. "Small" and "deeply nested" are the
  project's detekt `LongMethod` and `NestedBlockDepth` thresholds (60 lines and 4 levels when the project sets none).
* Early returns and guard clauses come before nesting.
* Logic is not duplicated. A short call chain repeated at each use is not duplication: it is written out at each
  use, never shared through a private generic helper.
* A private function called from one place is written inline at its call site; reading the steps in place is
  easier than following a name. It stays a function only where a rule extracts it: a body over the `LongMethod`
  or `NestedBlockDepth` limit above, a `when` branch that is its own `@Composable` (`compose.kt.md`,
  Branches), a screen-level composable (the `compose-hoisting` skill), a pure transition in `util`
  (`arch-domain.md`, Rules live in `util`).
* A path that needs a running platform is checked on that platform. A dependency that exists only as a test seam
  is ruled out by `di-manual-constructors.kt.md`.
* No class or function wraps a setup step or a call the project or its libraries already provide: a folder is a
  path passed inline (`dataFolder.resolve("cache")`), a library's own factory is called directly. A convenience
  abstraction that one call site uses is not written; that call site passes the value. An Adapter or a Decorator
  is not a wrapper in this sense: it changes an interface or adds behaviour.
* A local result is one expression (`map`, `fold`, `sumOf`, `buildList`, `joinToString`), never a `var` that a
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

* A function asks in its signature for the exact type it needs. It never accepts a broader type and then checks
  or casts it inside (`as?`, `tryCast`, `is`) to pick a behaviour or fall back to a default.

  ```kotlin
  // Bad: a recipient without a locale silently gets the default text
  fun Message.format(recipient: Recipient): String {
      val locale = recipient.tryCast<LocaleOwner>()?.locale ?: defaultLocale
      return render(locale)
  }

  // Good
  fun Message.format(recipient: LocaleOwner): String = render(recipient.locale)
  ```

  Why: a failed cast silently changes behaviour instead of failing to compile. Two checks are not this rule's
  case, because every case is known and handled: narrowing a sealed hierarchy over its own variants
  (`if (state !is CheckoutState.Content) return state`), and mapping a caught `Throwable` to domain errors
  (`error-handling.kt.md`, Boundaries).

* Before writing a helper, look for one that exists in the project or in a library the project already depends
  on, and use it: an extension the project has over `stringResource(…)`, mikro's
  `Result.propagateCancellationException()`. A helper that duplicates one that exists is dead weight.
* Where mikro-core (`ru.astrainteractive.klibs.mikro.core`) is on the unit's classpath, or in the project's version
  catalog (added as `error-handling.kt.md`, Coroutines, says), a safe cast is `value.tryCast<T>()`
  (`ru.astrainteractive.klibs.mikro.core.util.tryCast`), never `value as? T`: the chain reads left to right without
  parentheses. Its receiver is a non-null `Any`, so a nullable value takes `?.tryCast<T>()`. A project without
  mikro keeps `as?`.

  ```kotlin
  // Bad
  val items = (state as? CheckoutState.Content)?.items

  // Good
  val items = state.tryCast<CheckoutState.Content>()?.items
  ```

* Functions are deterministic when practical, and pure logic is kept separate from I/O.
* New code has no dead code or unused variables; in an old file they are removed only in a refactoring the user
  asked for, never by a task that plugs new code in.

### Layout

The shapes a checker enforces are `expression-layout.kt.md`. These points around them are the reviewer's:

* A declaration that fits the project's detekt `MaxLineLength` (120 when none is set) is one line: an
  expression-body function with its signature and body, a property with its initializer. A call with three or more
  arguments still wraps (`expression-layout.kt.md`, Arguments).
* A declaration that does not fit is shortened before it is wrapped: a call that changes nothing goes (`asStateFlow()`
  on a `StateFlow`), and so does a name that repeats the class. A long receiver is named as its own `val`.
* A condition that does not fit on one line is split, in this order (example: `expression-layout.kt.md`, Boolean
  operators):
  1. a guard clause (`if (current !is CheckoutState.Content) return current`) for a clause that a later one
     depends on through a smart cast or a null check, and for a clause that is costly;
  2. a named `val` per remaining clause, named for what it means, so that the condition itself reads as a
     sentence;
  3. only when the named values still do not fit on one line, a chain joined with `.and(…)` and `.or(…)`, one
     step per line. The chain evaluates both sides, so it holds only values that are already named or single
     calls.
* A call with one or two arguments keeps them on one line when they fit `MaxLineLength`.

### SOLID

Each class or function has one reason to change and mixes no unrelated responsibilities; code is open for
extension, subtypes substitute their parents, interfaces stay small. Dependency inversion: depend on abstractions;
when an interface exists: `arch-package.md`, Contracts and implementations.

### Design patterns

A pattern is used only when it makes the code simpler, cleaner or easier to extend; before using one, say briefly
why it fits the problem. A factory exists only as `arch-domain.md`, Factory, allows.

### Clarity

* No overly complex one-liners, and no advanced language feature unless it makes the code easier to read. Another
  developer understands the code without a long explanation.
* Errors follow `error-handling.kt.md`.

### Before the final answer

Review the code and improve:

* Naming
* Duplication
* Function size
* Class responsibilities
* Coupling
* Testability
* Error handling
* Pattern usage
* File and package organization: answer the package-layout skill's checklist

Every coding task is production-quality software design unless the user asks for a quick draft. That includes the
right amount of structure: the packages, layers, interfaces and build units the package-layout rules call for, and
no more.
