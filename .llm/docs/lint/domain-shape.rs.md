## Rust: domain shape

Read at a finding, in a review or when the linter cannot run; the decisions are in `arch-domain.rs.md`.

This rule lists the Rust forms of the domain building blocks that the linter reports; a finding names its
section. The shared names and shapes are `domain-shape.md`.

### Model shape

- An entity and a value object derive `Debug`, `Clone` and `PartialEq` (Kotlin's generated `toString`, `copy` and
  `equals`), and also `Eq` and `Hash` when every field implements them: `f32` and `f64` implement only
  `PartialEq` (std, `Eq`).
- The model file holds the struct, its derives, at most one `impl` block, which holds only associated constants
  and, for a type with an invariant, its accessors and its `new`, and the type's trait `impl`s: a conversion
  (`From`, `TryFrom`), a by-value operator of `std::ops` (`Add`, not `AddAssign`), `Display`, what serde needs
  (`#[serde(try_from = "i64")]` compiles only with `TryFrom<i64>`), any trait a library's API requires whose
  methods take `&self` or `self` (`ModelContainsFunctions`). Any other method in the type's file is reported.
- A method of an `impl` of a workspace trait in a model file that takes a parameter of another model type (a type
  named `…Id` and the impl's own type do not count) or returns `bool` or `Option` is a rule and is reported: it
  goes to `util` (`arch-domain.md`, Rules live in `util`). A method a library's trait requires (`Ord::cmp`,
  `Display::fmt`) stays in the model file even when it returns a decision.
- No method of a model type takes `&mut self`, and no code assigns a field of a model value
  (`ModelShouldBeImmutable`).

### Typed identifiers

- A typed identifier is a tuple struct over the primitive, `pub(crate) struct InvoiceId(pub(crate) Uuid)`,
  deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`, `Copy` only when the inner type is `Copy` (a `String`
  inside refuses it, E0204).
- A single-property value object is a tuple struct too, and when it derives `Deserialize` it carries
  `#[serde(try_from = …)]` (the `Money` example of `arch-domain.rs.md`).
- A struct with one named field that derives `serde`'s `Serialize` or `Deserialize` and carries no
  `#[serde(transparent)]`, `#[serde(try_from = …)]` or `#[serde(from = …)]` is the record of a file format and
  keeps its named field: the field name is a key of the format, and a newtype is written without it.

### Invariants

- A type with an invariant keeps its fields private (`arch-domain.rs.md`) and each field gets an accessor named
  after what it holds, also in the `TryFrom<Parts>` form. An accessor reads one field of `self`, also through an
  argument-less `as_*`, `clone`, `copied` or `cloned` call.
- `new` is `try_from` plus a panic, never a second copy of the check: the check is the one
  `impl TryFrom<Raw> for Type`. A `new` that calls an assert-family macro (`assert!`, `assert_eq!`, `assert_ne!`,
  `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!`, also as `std::` or `core::` paths) is reported.
- A type that derives `Deserialize` carries `#[serde(try_from = "Raw")]`.
- A type with an invariant derives no `Default`: a derived `Default` builds the value without its check.

### Parsers

- `parse_<type>(raw)` is in `util`, returns a `Result` with a workspace enum error, and its tail is exactly
  `Type::try_from(…)` (`arch-domain.rs.md`).

### Util functions

- `UtilShape` reports an `async fn` or a function that returns a future (`impl Future`, `BoxFuture`,
  `LocalBoxFuture`, `Pin<Box<dyn Future>>`) in `util`: a free function, a method of an `impl` and a default body of
  a `<Type>Ext` trait alike, in the `src` tree. A function that awaits does I/O, so it is a contract's or a use
  case's (`arch-domain.md`, Domain service, Contract or function; its Rust bullet is `arch-domain.rs.md`, Contract
  or function). A `#[cfg(test)]` item, a test function, a test or fixture tree, and `trait <Contract>Ext` in
  `decorator/` (`patterns.md`) are not reported.
- `UtilComplexity` reports any production `util/` function (excluding `test`, `fixture`, `tests/it`) whose body
  exceeds **35 non-empty, non-comment lines**, contains a `match` with **4 or more non-trivial arms** (an arm
  whose body is a multi-statement block or contains nested control flow; pure one-line lookup tables are exempt),
  or has **more than 6 non-trivial branches** (`if`, `else if`, `for`/`while`/`loop`, `&&`, `||`, plus non-trivial
  `match` arms): move it to a role class (`policy/`, `strategy/`, `pipeline/`, `codec/`, `parser/`, `formatter/`,
  `resolver/`, `paginator/`, `spec/`, `builder/` — `patterns.md`).
- State in `util` is reported by `GlobalState`, which reports a global in any module, `util` included
  (`di-manual.rs.md`: a `static` holds only constant data): a `static mut`; a `static` of `Mutex`, `RwLock`, `Cell`,
  `RefCell`, `OnceLock`, `OnceCell`, `LazyLock`, `Lazy` (`LazyLock<Regex>` included) or an `Atomic*` type, of
  `std`, `tokio`, `parking_lot` or `once_cell`; a `static` of a workspace type that implements a contract, or of a
  `dyn` workspace trait; the same state types of a `static` inside `thread_local!`; `lazy_static!`; installing a
  logging subscriber outside `fn main` of an entry-point crate's root file. A `const` and a `static` of plain
  constant data stay in a `util` file (`package-layout.rs.md`, What goes in one file).

### Factory functions

- An associated function without `self` on a model type, other than `new`, is reported wherever its `impl` is
  (`AssociatedFactoryFunction`); the factory is a free `create_<aggregate>` in `util` returning a `Result`
  (`arch-domain.md`, Factory).

### Contracts

- A contract in `api`, a repository included, is a trait with the supertraits `Send + Sync`: `Send + Sync` lets
  one `Arc<dyn …>` serve several threads (std, `Arc`).
- Its methods are `async fn` where they do I/O, and the trait and every `impl` of it carry `#[async_trait]`,
  from async-trait 0.1.92 or later: 0.1.89 and 0.1.91 fail `clippy::double_must_use` on clippy 1.99, and 0.1.90
  is yanked. A trait with a native `async fn` cannot be a `dyn` type (Reference, Dyn compatibility; E0038 on 1.93
  and 1.99), and the Rust Async Working Group names the `async-trait` crate for dynamic dispatch (Rust blog,
  2023-12-21).
- The publisher contract of a domain event hands it out as `fn events(&self) -> BoxStream<'static, InvoiceEvent>`
  (`futures::stream::BoxStream`).

### Factories

- A `<Type>Factory` is a trait with the supertraits `Send + Sync` and one method, `invoke`; its place is the file
  of the type it builds (`arch-domain.md`, Factory). A type named `*Factory` in any other form is reported.

### Platform crates

- `model`, a use case and a domain contract use no ORM or platform crate (`sqlx`, `diesel`, a host framework's
  API crate): the crates that count are those named by the project's `platform-words` and `technology-words`,
  the workspace crates of the technology role and the crates whose word names a technology-kind module of the
  workspace. `serde` and `tokio::sync` are exempt.
