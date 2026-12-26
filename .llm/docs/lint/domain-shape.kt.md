## Kotlin: domain shape

Read at a finding, in a review or when the linter cannot run; the decisions are in `arch-domain.kt.md`.

This rule lists the Kotlin forms of the domain building blocks that the linter reports; a finding names its
section. The shared names and shapes are `domain-shape.md`.

### Forbidden names

- A type that subclasses a platform service (a resolved platform-service supertype or, unresolved, a declared
  supertype whose simple name ends in `Service`) keeps the word `Service` that its supertype gives it, and sits in
  `service/` or in the entry-point unit (`domain-shape.md`, Forbidden names; `arch-domain.md`, Domain service).

### Util functions

`UtilFunctionAsExtension` and `UtilShape` report a `util` function whose form disagrees with its signature. The
edge cases they keep are `domain-shape.md`, Util function form: a typed identifier counts no model input, and
`create<Type>` and `parse<Type>` are top-level functions. A transition and an extension of one model type are in
`util/<Type>Ext.kt` (`arch-domain.md`, Rules live in `util`).

`UtilPurity` reports what `util` may not do: it does no I/O and keeps no state (`arch-package.md`, Concepts and
kinds 3, the `util` row). It reports, in a `util` package:

- a `suspend` function: a suspending function does I/O, so it is a contract's or a use case's (`arch-domain.md`,
  Domain service, Contract or function);
- a top-level `var`;
- a top-level `val` that holds mutable state: `MutableStateFlow`, `MutableSharedFlow`, `MutableList`, `MutableMap`,
  `MutableSet`, `MutableCollection`, `MutableState` and the typed `Mutable…State` types (`MutableIntState`),
  `SnapshotStateList`, `SnapshotStateMap`, `Mutex`, an atomic or accumulator class by name (`AtomicBoolean`,
  `AtomicInteger`, `AtomicLong`, `AtomicReference`, `AtomicDouble`, `AtomicInt`, `AtomicRef`, their `…Array`
  forms, `LongAdder`, `DoubleAdder`, `LongAccumulator`, `DoubleAccumulator`), and any type of
  `java.util.concurrent.atomic`, `kotlinx.atomicfu` or `kotlin.concurrent.Atomic…` named by a qualified name or an
  explicit import, with `kotlinx.atomicfu.atomic(…)`; a project type that only looks atomic (`AtomicityRule`) is
  not state.

A `val` holds state by its declared type or by its initializer's outermost call (`apply` and `also` looked
through), either one: `mutableListOf`, `mutableMapOf`, `mutableSetOf` and the Compose mutable-state builders
(`mutableStateOf`, `mutableStateListOf`, `mutableIntStateOf`) count. An extension property, a `const val`, a function
type, a lambda, a delegate, a getter, an enum entry and a `val` of immutable values are not state. The owner of such
state is the class that keeps it; a `util` function takes the value as a parameter.

### Factory functions

- `CompanionFactoryFunction`: a `create…` or `parse…` function in a `companion object` of a model type is
  reported; the factory is a top-level function in `util` (`arch-domain.md`, Factory).
- `VerbReturnType`: a function named `create<Type>` or `parse<Type>` returns `Result<Type>`.
- A top-level `fun interface …Factory` is reported: it is nested in the type it builds, its interface when it has
  one (`arch-domain.md`, Factory).

### Model shape

- `DataClassContainsFunctions`: a function in a model `data class` is reported; what the class holds and where
  the rule goes: `arch-domain.md`, Rules live in `util`.
- `ModelInitShape`: a statement in an `init` block of a type in a domain `model` package that is not a `require`,
  `requireNotNull`, `check` or `checkNotNull` call is reported (`arch-domain.kt.md`); a technology package keeps
  its own representation and is not checked.
- An interface in `model` that declares only read-only data properties is allowed; the entity-interface finding
  does not report it (`domain-shape.md`, Entity interface; `arch-package.kt.md`, Contracts and implementations).

### Identifiers

- `BareIdentifier`: a property or constructor property named `id` or `…Id` typed as a string, a number or a UUID
  is reported, and so is a class named `…Id` that is not a value class (`arch-domain.kt.md`). A `@Serializable`
  type in a domain `model` still needs a typed identifier: serialization is no exemption there. The exemptions
  are a `@Serializable` type outside a domain `model`, a technology package and an `override` property, where the
  format or the supertype dictates the primitive.

### Platform imports

- The imports that count as platform or framework types are the linter's built-in framework list
  (`org.jetbrains.exposed`, `org.bukkit`, `android.*` and Decompose's `com.arkivanov` among them) and an import
  from outside the unit with a package segment that is one of the project's `technologyWords`; `model`, a use
  case and a domain contract import none, nor does any file of an `api` unit.
- The exceptions (`arch-package.md`, Contracts and implementations): a framework registration interface, and a
  component's interface, which may import its UI framework (Decompose's `ComponentContext`, `Value`).
- In `model`, two more: Compose types (`Painter`, `Dp`, `Color`) in a UI unit, one whose build already depends on
  Compose (`androidx.compose.*`, `org.jetbrains.compose.*`; `compose.kt.md`), and a framework's exception subclasses
  in the entry-point unit of that framework or in a platform unit (`error-handling.kt.md`; `arch-domain.md`, What
  the model may import); no other framework type.
