## Rust: package layout mechanics

This rule lists the Cargo and module-system forms of the package layout that the linter reports; a finding names
its section. Where a file goes is `arch-package.md` with `arch-package.rs.md`; the shared names are
`package-layout.md`.

### Modules and directories

- The crate's root file, `src/lib.rs`, declares the whole module tree as nested inline blocks, one block per
  concept and per kind; a kind block declares its files as `arch-package.rs.md`, Modules and directories says.
  The compiler loads
  `mod issue_invoice_use_case;` inside `invoice { usecase { … } }` from
  `src/invoice/usecase/issue_invoice_use_case.rs`, so the directory tree is the module tree, as in Kotlin.

  ```rust
  // modules/billing/api/src/lib.rs
  pub mod invoice {
      pub mod api {
          pub use invoice_repository::InvoiceRepository;
          mod invoice_repository;
      }
      pub mod model {
          pub use invoice::Invoice;
          pub use invoice_error::InvoiceError;
          mod invoice;
          mod invoice_error;
      }
      pub mod usecase {
          pub use issue_invoice_use_case::IssueInvoiceUseCase;
          mod issue_invoice_use_case;
      }
      pub(crate) mod util {
          mod invoice_ext;
      }
      pub(crate) mod file {
          pub(crate) use file_invoice_repository::FileInvoiceRepository;
          mod file_invoice_repository;
      }
      pub mod di {
          pub use invoice_module::InvoiceModule;
          mod invoice_module;
      }
  }

  #[cfg(test)]
  #[path = "../test"]
  mod test {
      mod invoice {
          pub(crate) mod fake {
              pub(crate) use fake_invoice_repository::FakeInvoiceRepository;
              mod fake_invoice_repository;
          }
          mod usecase {
              mod issue_invoice_use_case_test;
          }
      }
  }
  ```

- Only the root file declares modules: there is no `mod.rs`, no `invoice.rs` beside an `invoice/` directory,
  and no `mod` inside a file module. Clippy's `mod_module_files` and `self_named_module_files` are both on in
  `[workspace.lints.clippy]`: together they report every file module that loads a file of its own, and the
  layout above passes both.
- The root file holds the module tree and nothing else, except inner attributes and `//!` lines at its top, the
  items the platform calls in an entry-point crate (`arch-package.rs.md`, Entry points, use cases and the
  platform) with the `use` declarations those items need, the `#[proc_macro]`, `#[proc_macro_derive]` and
  `#[proc_macro_attribute]` `pub fn`s of a `proc-macro` crate with the `use` declarations they need (rustc
  requires them at the crate root: Reference, Procedural macros), and, as its last items, the fixture block and
  the test block (Tests). Inside a block the `use` lines come first, then the `mod` lines: the Rust Style Guide
  puts imports before module declarations (Items), and `code-ordering.rs.md` rule 1 puts `use` first in every
  scope.
- A file module is private (`mod invoice;`, no visibility). Its kind block re-exports each of its items once, by
  name: `pub use` for what another crate uses, `pub(crate) use` for the rest of the crate. The path to a type is
  its package path (`crate::invoice::model::Invoice`, `shop_billing_api::invoice::model::Invoice` from another
  crate); the file name appears in no path. A type has exactly that one path: no glob re-export
  (`pub use x::*`), no `prelude` module, no re-export at the crate root.
- A concept or kind block is `pub` when it or a block inside it re-exports something with `pub use`, and
  `pub(crate)` otherwise. The test block and every block inside it are private, except a kind block there that
  re-exports something with `pub(crate) use` (the `fake` block above): it is `pub(crate)`, so that the tests of
  every concept reach what it re-exports. Rust modules could hide one concept from the rest of the crate; this
  layout does not use that: the `test/` tree, a sibling of every source module, sees only what is `pub(crate)`
  (E0603 on a narrower item), and `unit-dependencies.md`, Inside a unit, holds the direction between concepts.
- `#[path]` appears on the fixture block and the test block and nowhere else.
- Platform code sits under a target `cfg` (`arch-package.rs.md`, Modules and directories). The kind block
  declares one file per platform under its `cfg` and re-exports the same name from each; the file carries the
  `cfg` value as a suffix, as a Kotlin `actual` file carries its source set:

  ```rust
  pub(crate) mod api {
      #[cfg(target_os = "linux")]
      pub(crate) use clipboard_linux::Clipboard;
      #[cfg(target_os = "macos")]
      pub(crate) use clipboard_macos::Clipboard;
      #[cfg(target_os = "linux")]
      mod clipboard_linux;
      #[cfg(target_os = "macos")]
      mod clipboard_macos;
  }
  ```

  A platform's dependency sits in `[target.'cfg(…)'.dependencies]`.
- Module names follow the package naming of `package-layout.md`, Concepts and kinds 9–10, in Rust's case:
  snake_case, singular, one module per concept (`order_line` when the project's word has two words). Never a
  module name, besides that list: `prelude`; `test` and `fixture`, which the test and fixture blocks take; `bin`
  directly under `src/`, because Cargo builds every `src/bin/*.rs` as a binary; `std`, `core` and `alloc`, which
  hide the standard crates from the `use` lines of the parent block (E0432); a Rust keyword. `api` is both a
  crate name (`shop-billing-api`) and a kind module; `impl` is only part of a crate name, in apps.
- A technology module named after a dependency takes the dependency's full name with `-` as `_` (`aws_sdk_s3`)
  or its first word (`aws`), unless that first word is generic: `alloc`, `async`, `common`, `core`, `derive`,
  `lib`, `macros`, `rt`, `runtime`, `rust`, `std`, `sync`, `sys`, `util`, `utils` (`async-trait` gives only
  `async_trait`).

### Visibility

Rust items are private unless marked, and the module tree above does not encapsulate, so the visibility of an
item is its tier. Decide it while writing the declaration:

| Declaration | Visibility |
|---|---|
| used only inside the file that declares it | private (no modifier) |
| used by other files of the same crate, such as an implementation its DI module constructs | `pub(crate)` |
| used by another crate: the contracts, models, model rules and use cases of an `api` crate, the `stub` and `memory` implementations another crate uses, the shared fakes of the fixture tree, a DI module another crate constructs, the items `main.rs` uses, the items a host calls in a library it loads | `pub` |

- Fields and methods take the tier of their widest user the same way: private unless another file uses them,
  and never `pub` on a type that is not `pub`. `unreachable_pub` is on in `[workspace.lints.rust]` and reports a
  `pub` item or method that no other crate can reach, not a field.
- The items the platform calls in an entry-point crate take the visibility the platform demands: `fn main` of a
  binary has none, and the functions or the plugin type a host loads from a library are `pub`. Entry points
  (`InvoiceCommand`, `InvoiceListener`) are `pub(crate)`: other crates construct the crate's DI module, not its
  types. Two exceptions are `pub`: the public interface of an app `api` state holder (`arch-package.md`,
  Contracts and implementations), and a platform event type in the `event` kind (`arch-domain.rs.md`) of a
  platform crate or of an unsplit crate that depends on its platform (`arch-package.md`, Units 4), which is
  declared for other programs, reached through the host, and carries the host's event derive or trait.
  The test tree is part of the crate and sees `pub(crate)`, so nothing in production is widened for
  same-crate tests. A fake of the fixture tree is `pub` for its test consumers; a fake of the test tree is
  `pub(crate)`.
- Kotlin's explicit API mode has no Rust counterpart: every `pub` is already written on purpose, and
  `unreachable_pub` reports one that no other crate can reach, in a published crate and an application crate
  alike.
- An item one library crate needs from another, but no consumer of the library should use, is `pub` and marked
  `#[doc(hidden)]` in the module where it is, as Kotlin marks it with a `@RequiresOptIn` annotation; it is never
  placed in a module named `internal`. Stable Rust has no opt-in for a crate's own items, and a Cargo feature
  does not hide the item: features are unified, so a consumer that depends on both crates gets the feature
  switched on too (Cargo Book, Features). Each `#[doc(hidden)] pub` item is used by another crate of the
  workspace. Moving the item into a new crate that both depend on is a cut the author decides
  (`arch-package.md`, Units 2), not part of this rule.
- Where `unsafe` code may sit: `arch-package.rs.md`, Visibility.

```rust
// modules/billing/api: invoice/file/file_invoice_repository.rs, used by InvoiceModule in the same crate
pub(crate) struct FileInvoiceRepository {
    folder: PathBuf,
}
```

### Units and Cargo

- The root `Cargo.toml` is a virtual manifest: `[workspace]` and no `[package]`, and the root holds no `src/`. A
  project of one crate is a workspace of one member. The root `[workspace]` sets `resolver = "3"`: a virtual
  manifest otherwise gets resolver 1, which builds a dev-dependency's features into normal builds, so the `fake`
  feature of Tests would reach `cargo build --release`; and 3, not 2, because only Rust-version-aware resolution
  keeps a dependency's dependencies within the project's toolchain.
- `members` lists each crate's path (`"modules/billing/api"`), as `settings.gradle.kts` includes each unit. A
  glob is not used: `modules/*` also matches the container `modules/billing`, and Cargo stops with
  `failed to load manifest for workspace member`.
- Product crates sit under `modules/` (`arch-package.md`, Units 3) and entry-point crates under `instances/<name>`.
  A container directory (`arch-package.md`, Units 7) holds crate directories and nothing else, an optional
  `README.md` aside.
- A crate's `name` is the project prefix followed by its path without the container, `/` replaced by `-`:
  `modules/billing/api` → `shop-billing-api`, `modules/event-host` → `shop-event-host`, `instances/cli` →
  `shop-cli`. A new crate takes this fixed name; an existing crate's other name stays only under the third
  case of `exceptions.rs.md` (existing code during a rollout). `[lib] name` is never set, so the import path is
  the name with `_` (`shop_billing_api`). The prefix also keeps a crate from hiding a standard crate: a dependency
  named `core` makes `core::fmt` unresolvable (E0433).
- A library crate is `src/lib.rs`. A binary entry-point crate is `src/lib.rs`, which declares the module tree and the
  test block, plus `src/main.rs`, which holds `use` lines and `fn main` and declares no module. `src/bin/` is not
  used: several binaries are several entry-point crates.
- `[workspace.metadata.klibs-rules]` is optional (when omitted, its lists default to empty). When present,
  `platform-words` lists the project's host frameworks (`platform-words = ["bukkit", "velocity"]`) so platform
  crates are detected automatically, `technology-words` lists external technology names, and `role-kinds` adds
  custom role kinds beyond the 10 built-in words (`policy`, `strategy`, `builder`, `pipeline`, `codec`,
  `parser`, `formatter`, `resolver`, `paginator`, `spec`; repeating a built-in word is idempotent). A fixed kind,
  an entry-point or technology word, `test`, `fixture`, `manager`, `helper`, `controller` or `utils` in
  `role-kinds` is a configuration error: a class ending in such a word is renamed. Legacy keys `product-kind`
  and `plural-concepts` are removed and produce a migration error if present.
- A crate declares its role in `[package.metadata.klibs-rules] role`, the counterpart of Kotlin's `unit(...)`,
  for every crate path detection does not cover (such as `ui` or explicit `platform`/`host` overrides):

  | Role | Flags | The crate |
  |---|---|---|
  | `proc-macro` | — | procedural macros of a sub-context |
  | `entry-point` | — | items the platform calls and `RootModule` |
  | `api` | — | platform-free code other crates call (including `data/dao` and `<context>/contract`) |
  | `impl` | `platform = true/false` | feature implementation or platform implementation (`platform = true` overrides/matches `platform-words`) |
  | `technology` | — | one technology's implementation (`data/sqlx`, `chat/reqwest`) |
  | `ui` | `host = true/false` | UI of a feature (`host = true` allows depending on other `ui` crates) |
  | `core` | `platform = true/false` | shared `core` (`core/ui` is `uiCore`; `platform = true` for `core/<host>`) |

  `platform` is valid only on `core` and `impl`; `host` is valid only on `ui`. Removed legacy keys
  (`composition`, `implementation-access`) and legacy role names (`core-api`, `core-platform`, `core-ui`,
  `contract`, `storage-contract`, `impl-ui`, `platform`, `context`) produce a migration error naming the
  replacement.

  A crate whose only library target is a `cdylib` or a `staticlib` is an entry point: no crate can use it (Cargo
  warns that it "provides no linkable target", a `use` of it fails with E0432 and a path into it with E0433), so
  only a host loads it.

  `proc-macro` is Rust's own: a procedural macro is a `pub fn` at the root of a crate of its own (Reference,
  Procedural macros). A `proc-macro` crate depends on no crate of the project, and any production crate may
  depend on it, since the crates that expand its macros need it in their normal build. There is no fake role:
  shared fakes are a feature of the crate they fake (Tests).
- Shared settings are declared once in the root: `[workspace.package]`, `[workspace.dependencies]` and
  `[workspace.lints]`, which a member takes with `….workspace = true` and `[lints] workspace = true`, the way a
  unit applies a convention plugin. Every member takes the lints. `[profile.*]`, `[patch]` and `[replace]` stay
  in the root manifest: Cargo ignores them in a member.
- A dependency is declared by the crate that uses it. A crate never re-exports another crate's item
  (`pub use other_crate::…`); a consumer declares its own dependency. A type in a crate's public signatures
  still reaches its consumers as a value (a consumer of `pub struct InvoiceId(pub Uuid)` holds a `Uuid`), and
  Cargo's `public` flag, which would track that, is ignored on stable.
- An `api` crate (`modules/billing/api`) or `core` crate with `platform = false` names a platform crate in its
  manifest only under `[target.'cfg(…)'.dependencies]`; a host platform crate (`impl` with `platform = true`,
  `modules/billing/<host>`) depends on its `api` (`arch-package.md`, Units 4).
- Dependencies between crates follow `unit-dependencies.md`, Between units. Cargo rejects a cycle of normal
  dependencies, but only warns about a dependency on a crate with no library ("ignoring invalid dependency")
  and accepts a cycle through `[dev-dependencies]`; the tables allow neither.
- The types of a `<context>/contract` crate (`role = "api"` with last path segment `contract`) derive `serde`'s
  `Serialize` and `Deserialize` (`ContractUnitShape`, `arch-package.md`, Units 1).
- A published crate declares `version`. Every other crate omits it: Cargo then treats the crate as `0.0.0` and
  refuses to publish it (`publish` is `[]` in `cargo metadata`), which is how Kotlin's unpublished unit lacks
  `maven-publish`. An application's release version is not a crate's `version`: it is one constant of the project,
  in the entry-point crate when the program reports it, else under `[workspace.metadata.<project>]`.
- A workspace has no build-automation crate. What Kotlin keeps in `build-logic` is the root manifest's shared
  tables (above). Code generated at build time is the `build.rs` of the crate that uses it; a check is an
  installed Cargo subcommand (the architecture check is `cargo klibs-rules`); a release step is a step of the
  CI workflow. A program the project keeps for its developers (a load generator, a migration command) is an
  application like any other: an entry-point crate under `instances/`, with its own code in a sub-context
  crate.

### What goes in one file

The file rules are in `arch-package.md`, Files, and their Rust form in `arch-package.rs.md`, What goes in one
file; the linter also reports:

- A `type` alias names a type and forms no type family: a file that holds aliases and free functions and
  declares no struct, enum, union or trait is a function file for the rule that a file declaring a type holds no
  free function, and its functions stand there. Such a file is in practice a test file, whose aliases name the
  types its test functions share; a `util` file still holds no `type` alias, so a helper that needs a long type
  spells it or takes a model type.
- A type that is a field type of exactly one type sits in that type's file, as does an enum used only through
  one type; any other type is its own file.
- A file of free functions in `util` is named after what they do (`duration_format.rs`, `transfer_limit.rs` for
  a rule over several types) or its primary type (`<type>_ext.rs`). `UtilFileName` reports junk names (`utils`,
  `util`, `helpers`, `helper`, `extensions`, `ext`, `misc`, `common`) and keeps the check that inherent `impl`
  blocks vs `<Type>Ext` traits match local vs foreign types without requiring strict filename-to-receiver
  matching. A `const` or a `static` of plain
  constant data that the functions of a `util` file use, or that the `impl` of its `<Type>Ext` trait uses, may stay
  in that file; a `static mut`, a `static` of `Mutex`, `RwLock`, an atomic, `RefCell`, `Cell`, `OnceLock` or
  `LazyLock` (`LazyLock<Regex>` included), `lazy_static!` and a `thread_local!` of a state type are reported by
  `GlobalState` in any module, `util` included (`di-manual.rs.md`). A file with no function and no `impl` holds no
  `const` or `static`.
- In `decorator/`, a separate extension-factory file `decorator/<contract>_ext.rs` declaring `trait <Contract>Ext`
  and its `impl` returning `Arc<dyn Contract>` is allowed by `ContractPlacement`, `ImplPlacement` and `UtilShape`
  (`patterns.md`).
- An inherent `impl <Type>` sits in the type's file or in `util`; another kind holds such blocks only when it is
  listed in `extension-kinds`, a per-project setting the user approves (`exceptions.rs.md`).
- Never an item (`struct`, `enum`, `union`, `trait`, `impl`, `mod`) inside a function body. Functions are never
  grouped as associated functions of a type with no field and no trait `impl`.
- A type named `…Helper`, `…Util`, `…Utils`, `…Manager` or `…Controller` (`arch-package.md`, Files) is renamed
  by what it does or by its role kind (`arch-package.md`, Concepts and kinds 3).
- A file whose first line is a comment containing `@generated` is a tool's output (prost-build writes
  `// This file is @generated by prost-build.`): the rules of this section, `arch-package.rs.md`, What goes in one
  file, `code-ordering.rs.md`, `imports.rs.md` and `region.md` do not apply to its contents. The `mod` line that
  declares it follows Modules and directories.

### Tests

- Each crate has a `test/` tree beside `src/` that mirrors it module for module:
  `src/invoice/usecase/issue_invoice_use_case.rs` is tested by
  `test/invoice/usecase/issue_invoice_use_case_test.rs`. A test file is named after the file of the owner of the
  behaviour it checks (a use case, a repository implementation, a model rule, an entry point), with `_test`; a
  type with no behaviour of its own gets no test file.
- The test tree is declared once, as the last item of the root file, by a block that mirrors the source blocks
  (Modules and directories). It is part of the crate, sees `pub(crate)`, and imports through the kind modules
  (`use crate::invoice::usecase::IssueInvoiceUseCase;`). Apart from that block and the fixture block, no
  `#[cfg(test)]` code sits in `src/`.
- A `Fake…` scripts failures or records calls. A file of a `fake` module declares a `Fake…` type, and a double
  under another name is not written: one that scripts or records is named `Fake…`, one that only stores is the
  `InMemory…` below. A same-crate fake lives in the test tree, in `fake/` inside the concept of the trait it
  replaces (`test/invoice/fake/fake_invoice_repository.rs`), `pub(crate)`, re-exported by the test tree's `fake`
  block. A double that only stores values in memory is not a fake but an in-memory implementation,
  `InMemory<Trait>` in the `memory` module of the concept, in `src/` or the test tree as `arch-package.rs.md`,
  Tests says (`test/invoice/memory/in_memory_invoice_repository.rs`). The reason for the test tree is Rust's: an
  item that only tests use is dead code in the crate's normal build, which `dead_code` under `-D warnings` stops,
  and the `#[cfg(test)]` that would exempt it is kept out of `src/` (above).
- A fake that tests of other crates need lives in the fixture tree of the crate that owns the trait, Kotlin's
  `testFixtures`: a `fixture/` directory beside `src/` and `test/` that mirrors `src/`
  (`fixture/invoice/fake/fake_invoice_repository.rs`), `pub`, and never copied into each consumer. The crate
  declares the feature `fake = []` in `[features]`, and its root file declares the fixture block just before the
  test block:

  ```rust
  #[cfg(any(test, feature = "fake"))]
  #[path = "../fixture"]
  pub mod fixture {
      pub mod invoice {
          pub mod fake {
              pub use fake_invoice_repository::FakeInvoiceRepository;
              mod fake_invoice_repository;
          }
      }
  }
  ```

  The crate's own tests use the fake as `crate::fixture::invoice::fake::FakeInvoiceRepository`, as a Kotlin
  unit's tests use its `testFixtures`. Another crate enables the feature only in `[dev-dependencies]`, never in
  `[dependencies]`, so it reaches the fake from its test tree alone:

  ```toml
  [dependencies]
  shop-billing-api = { path = "../api" }

  [dev-dependencies]
  shop-billing-api = { path = "../api", features = ["fake"] }
  ```

  Cargo builds the feature into every target of a command that builds tests (`cargo test --workspace`, `cargo
  build --all-targets`); a release artefact is built without them (`cargo build --release -p shop-cli`), and the
  fixture tree stays out of it. A separate fake crate is not used: the crate it fakes cannot take it, because its
  tests would compile against a second copy of the crate and the fake would implement the trait of the first copy
  (E0277, "there are multiple different versions of crate"), so that crate's tests would need a copy of the fake.
- Integration tests exist in two cases, each as one crate, `tests/it/main.rs`, whose nested blocks mirror `src/`:
  the public API of a published crate (one that declares `version`), reached through the crate's name, and the
  macro expansion of a `proc-macro` crate, since a procedural macro cannot be used in the crate that defines it.
  Every other test of a crate is in its `test/` tree, the tests of the wired application in the entry-point
  crate's.
- Which suites exist: `arch-package.rs.md`, Tests.
- `benches/`, `examples/` and `build.rs` keep their Cargo meaning.
