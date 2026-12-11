## Domain shape: names and shapes

Read at a finding, in a review or when the linter cannot run; the decisions are in `arch-domain.md`.

This rule lists the names and shapes of the domain building blocks that the linter reports, for Kotlin and Rust
alike; a finding names its section. The Kotlin and Rust mechanics are `domain-shape.kt.md` and
`domain-shape.rs.md`.

### Forbidden names

- A domain type in a `model` package carries no kind suffix: `Jail`, not `JailModel` or `JailEntity`. The
  technology representation carries the technology word (`JailRow`, `MoneyDropLocationTable`), and a technology
  word before `model` in the package path leaves the suffix unreported.
- No type name ends in `Helper`, `Util`, `Utils`, `Manager` or `Controller`: a class that only reads and writes
  a model's fields is the anaemic smell (`arch-domain.md`, Rules live in `util`), and its rule is written in
  `util`.
- The word `Service` appears in no type name outside a `service` package (`arch-domain.md`, Domain service);
  Kotlin's one exception, a subclass of a platform service, is `domain-shape.kt.md`, Forbidden names. A type
  alias is checked like a declared type.
- No type is named `*Validator` (`arch-domain.md`, Validation).
- `validation` is no package name (`package-layout.md`, Concepts and kinds 10).

### Repository contract names

- An interface (Rust: a trait) in an `api` package outside a technology unit is not named `…Api`, `…Dao`,
  `…Storage` or `…Krate`: the data contract is `<Aggregate>Repository` (`arch-domain.md`, Repository). `Krate`,
  KStorage's type, stays for an implementation that is a krate.

### Entity interface

- An entity gets no interface (`arch-domain.md`, Entity, value object, identifier): a top-level interface (Rust: a
  trait) in an `api` kind named like a type of the `model` kind of the same concept is reported, and the model
  type stays the type. The read-only data interfaces that Kotlin's `model` allows are not reported
  (`domain-shape.kt.md`, Model shape).

### Use case shape

- A use case is named `<Verb><Object>UseCase` and lives in the `usecase` package of its concept, with one public
  entry (Kotlin `operator fun invoke`, Rust `invoke`); the decision is `arch-domain.md`, Use case.
- A use case never calls another use case.
- A use case whose body is a single contract call with no branch is a passthrough and is reported
  (`arch-domain.md`, Use case).

### Util function form

- The form of a `util` function follows its signature (`arch-domain.md`, Rules live in `util`) and the linter
  reports the other form. A typed identifier (`…Id`) does not count as an input of a model type. A factory
  (`create<Type>`, `arch-domain.md`, Factory) and `parse<Type>` are top-level functions whatever their inputs.
- A `util` function does no I/O or platform effect and keeps no state (`arch-package.md`, Concepts and kinds 3,
  the `util` row; `arch-domain.md`, Domain service): an asynchronous function in `util` (Kotlin `suspend`; Rust
  `async fn` or a function returning a future) is reported, and so is state that `util` keeps. The Kotlin and Rust
  forms are `domain-shape.kt.md` and `domain-shape.rs.md`, Util functions.

### Platform imports

- `model`, a use case and a domain contract import no platform or ORM base class, import or type: the ones the
  linter's built-in list and the project's technology words name. The Kotlin prefixes and exceptions are
  `domain-shape.kt.md`, Platform imports; the Rust crates are `domain-shape.rs.md`, Platform crates.
