## Rust: package layout

The package-layout rule (`arch-package.md`) says which package a file goes to. This rule says how Cargo and the
Rust module system write those decisions: a unit is a crate, a package is a module whose path is its directory,
and a Kotlin source set is code under a target `#[cfg]`. It states the placement rules only Rust has; where Rust
needs a form of its own, the reason stands next to it. The Rust mechanics the linter checks (the module tree of
the root file, visibility, the manifests, the test and fixture trees) are `package-layout.rs.md`.

### Modules and directories

- The directory is the module, as in Kotlin: each kind block declares its files with `mod <file>;`. How the root
  file declares the module tree, re-exports items and names modules: `package-layout.rs.md`, Modules and
  directories.
- Platform code (Kotlin's `androidMain`, `iosMain`) is code under a target `cfg` (`target_os`, `target_family`,
  `unix`, `windows`, `target_arch`) at the same module path, never in a module named after the platform. The
  shared code is a library crate; each platform's application is an entry-point crate of its own; there is no
  `shared` crate. How a kind block declares one file per platform, and where a platform's dependency sits:
  `package-layout.rs.md`, Modules and directories.
- A technology module is named after a crate the crate depends on, or `file`, `memory`, as in `arch-package.md`.
  As `file` and `memory` name implementations built on the standard library's files and memory, `system` names one
  built on its access to the operating system, such as the system clock (`time-api.rs.md`). Kotlin needs no such
  word, since its standard library ships `Clock.System`; the module is not named `std` (`package-layout.rs.md`,
  Modules and directories). How a dependency's name becomes the module's name: `package-layout.rs.md`, Modules
  and directories.
- In a crate that is wholly one technology (`arch-package.md`, Concepts and kinds 2) an implementation is a type
  with an `impl` of a contract: a trait of an `api` module of the workspace, or a trait that the technology's or
  the host's library declares for the code it calls (`CommandHandler`). An `impl` of a standard trait (`Drop`,
  `Default`, `Display`, `From`) makes no implementation: a type that has only those sits directly in the concept
  when an implementation of that concept uses it, and otherwise in the kind that `arch-package.md`, Concepts and
  kinds 8 gives it: the role kind when no other kind fits (Concepts and kinds 3).
- `composable`, `theme` and `viewmodel` are Compose and Android words and are not used in Rust; a Rust UI crate
  takes its kind words from its UI framework and the project (`arch-package.md`, Concepts and kinds 4).

### Visibility

- Decide the tier while writing the declaration: `package-layout.rs.md`, Visibility.
- Unsafe code sits in the technology module of the library or system interface it calls, behind a safe
  implementation of a contract. Kotlin has no `unsafe`; the kind rules place it, since what `unsafe` calls (a C
  library, a system call) is the technology that module wraps, and every other module then stays safe code.
  The one other place is a host item of an entry-point crate (Entry points, use cases and the platform): a
  function the host calls through the C ABI takes raw pointers, so it is `pub unsafe extern "C" fn` in the root
  file, its `unsafe` blocks only turn the host's pointers into safe values before the call into safe code, and its
  test calls it in an `unsafe` block.

### Entry points, use cases and the platform

- `event` holds listeners named `<Subject>Listener` and the platform's own event types named `<Name>Event`
  (`arch-package.md`, Concepts and kinds 8; `arch-domain.rs.md`), a plain-data type (one with no hand-written
  `impl` that holds a function) in a file that declares a listener or an event type, and no free function or
  `static`. A guard whose `Drop` is the teardown of a job sits beside the job: Rust runs teardown through `Drop`
  where Kotlin has `onDisable`. A class a listener uses is not an entry point: it is placed by
  `arch-package.md`, Concepts and kinds 8, and state kept between calls goes behind a contract (the fifth trigger
  of `arch-package.md`, Contracts and implementations).
- In an entry-point crate (`arch-package.md`, Units 1) the platform calls `fn main` of `src/main.rs` in a binary,
  which constructs `RootModule` from the library (`shop_cli::di::RootModule`) and, in a program that runs until
  shutdown, builds the async runtime and drives its lifecycle (`di-manual.rs.md`); in a library a host loads
  (`crate-type = ["cdylib"]`), the functions or the plugin type the host calls are in `src/lib.rs`.
- A framework registration interface is a trait in the module of its mechanism (`route`, `command`), under the
  signature restrictions of `arch-package.md`.
- A state holder (the type that keeps the `watch::Sender` a UI or another reader observes, `async.rs.md`) holds no
  rule and calls use cases and contracts.

### DI modules

Which crate has a DI module (`crate::invoice::di::InvoiceModule`, `crate::di::BillingModule`), who owns each
lifecycle and what `RootModule` lists: `di-manual.rs.md`.

### What goes in one file

- A file module holds one type family and is named after it in snake_case (`file_invoice_repository.rs` holds
  `FileInvoiceRepository`): an enum with its variants and the payload structs only its variants carry, or a
  struct with the plain-data structs and enums only its fields use. Rust cannot nest a type in a type, so
  nested means declared in the same file, after the type that uses it.
- A type has behaviour (`arch-package.md`, Files) when it has a hand-written `impl` block with a function body, a
  trait `impl` included; a derive is not behaviour.
- The type's file holds its derives, its `impl` blocks and its trait `impl`s; what a model's file may hold is in
  `domain-shape.rs.md`, Model shape. A file that declares a type holds no free function. The test of
  `arch-package.md`, Files, places a function: a step is a private associated function of the `impl`, even when
  the `impl` grows (`fn refresh_stale_entries(&mut self)`); a general operation is in the `util` of the level that
  uses it, even with one user: a method in `util/<type>_ext.rs`
  (`impl JailInmate { pub(crate) fn is_sentence_over(&self, now: SystemTime) -> bool }`) or a free function in a
  file named after the decision (`util/duration_format.rs`,
  `pub(crate) fn format_duration(duration: Duration) -> String`), `pub(crate)` when only its crate uses it, `pub`
  when another crate does (`package-layout.rs.md`, Visibility). A method that reads the state or dependencies of a
  project struct that keeps them (a repository implementation, a use case, anything built by DI or holding state)
  is its own member, private except where the struct's role allows more public methods (a use case has only
  `invoke`, so its steps stay private; a repository implementation's public methods are only its trait's, so a
  method that reads its client stays private); a rule over the fields of a model struct (`JailInmate`) or over a library
  type is a general operation in `util`. No struct exists only to hold another struct's steps, and none is a
  `Helper`, `Manager`, `Controller`, `Util` or `Utils`: a part with a role of the project is placed by the kinds, as
  `arch-package.md`, Files, lists them. A private helper method stays in its `impl` block rather than moving to
  `util`.
- A contract of this crate implemented for a type another crate declares (`impl InvoiceScreen for Window`; the
  orphan rule allows it because the trait is local) is Rust's form of a Kotlin adapter class that would hold only
  that value. The `impl` stands alone in a file of the technology module named after the type's crate, named
  `<type>_<contract>.rs` (`toolkit/window_invoice_screen.rs`); in a crate that is wholly that technology, directly
  in the concept. The file declares no type. An adapter that needs a field of its own is a struct named by its
  technology, like every implementation. A contract implemented for a standard-library type
  (`impl Clock for SystemTime`) gets no file in a module named `std`, `core` or `alloc` (`package-layout.rs.md`,
  Modules and directories): the implementation is a wrapper type in the technology module named after what it
  reads (`system`, `file`, `memory`), as `SystemClock` in `time-api.rs.md`. A blanket impl that only forwards a
  contract through a standard pointer (`impl<T: Contract + ?Sized> Contract for Arc<T>`, also `Box`, `Rc` and
  `&T`) is not an implementation for a standard-library type: it stays beside the contract.
- A `util` file holds functions. `<type>_ext.rs` holds the rules of one type: an `impl <Type>` block when the
  type is declared in this crate, or a trait `<Type>Ext` with its one `impl` when another crate declares the
  type (an inherent `impl` of another crate's type does not compile, E0116). When another crate's item is a
  trait, the one `impl` is the blanket impl over its implementors (`trait BufExt: Buf`,
  `impl<B: Buf + ?Sized> BufExt for B`). Extension factories for contract decorators sit in a separate file
  `decorator/<contract>_ext.rs` (`trait <Contract>Ext` returning `Arc<dyn Contract>`, `patterns.md`), not in
  `util`. How a `util` file is named and what else it may hold: `package-layout.rs.md`, What goes in one file.

### Tests

- Three suites: in each sub-context's crate, model rules tested directly, use cases with fakes or in-memory
  implementations, technology modules against the real technology where it runs in a test (a database crate on
  a temporary database, a file store on a temporary directory); in the entry-point crate, tests of the wired
  application; the architecture check, `cargo klibs-rules`, as its own run.
- An in-memory implementation (`InMemory<Trait>`) goes where its constructor is: in `src/` when production code
  constructs it (including in an `Api` crate when shared with other crates that depend on it), and in the test
  tree (`test/`) when only the crate's own tests construct it (other crates' tests take a `stub` in `Api` or the
  crate's `fake` feature). Kotlin follows the same rule for its own unit.
- Where a test file sits and is named, how fakes are named and shared, the `memory` module and integration tests:
  `package-layout.rs.md`, Tests.
