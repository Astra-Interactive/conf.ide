## Unit dependencies

This rule lists the edges between units and between the kinds inside a unit, for Kotlin and Rust alike. What
crosses an allowed edge, the anti-corruption layer and `core` are `arch-context.md`.

### The dependency graph

- The units' production dependencies form an acyclic graph. An edge is one of these kinds: a use of an `Api`
  unit (including storage contracts like `data/dao` and wire contracts `<context>/contract`: its contracts,
  models, model rules in `util`, use cases, `stub` and `memory` implementations, and `role` / `decorator` types);
  a subscription to its events; a use of `Core` (its models, util functions, generic classes and scopes); a unit
  implementing a contract of a unit it may depend on (`Technology`, `Impl`, `Ui` or `Fake` depending on `Api`);
  a DI module taking the DI module of a unit it may depend on; the entry-point unit building the product units'
  DI modules.
  A public interface in an `Api` unit of a state-holder or component kind (`viewmodel`, `feature`, `component`)
  is a contract.
  Test source sets (in Rust, a crate's `test/` tree) may also use exported fake implementations, as the test
  source set row of Between units says (`package-layout.kt.md`, `package-layout.rs.md`, Tests).
  Nothing else crosses: no other implementation is called across units, no table, and no platform type into
  a platform-free `Api` or `Core(platform = false)` unit. A UI `Api` unit
  may expose its component's UI framework and the Compose model types allowed by `compose.kt.md`;
  this does not permit unrelated platform, ORM or network types in its contracts or models.
- A sub-context depends on another through that one's `Api` unit (`command` → `gui/api` to call
  `AddRatingUseCase`, `command` → `vote/api` for a new capability). Only `EntryPoint` depends on a
  feature's `Impl` or `Technology` unit, except that a `Ui` unit may depend on its sibling `Impl` unit (same
  immediate parent) and a `Ui(host = true)` unit may depend on other `Ui` units; nothing depends on `EntryPoint`.
- Storage is reached through its `Api` contracts unit (`data/dao`). Only the `Technology` unit (`data/exposed`)
  and `EntryPoint` depend on the storage technology.

### Direction and enforcement

Run the project's configured linter: it checks every row of the two tables below, the package names, the
concept/kind shape and the naming of implementations. The platform and framework imports of `model`, `api` and
`usecase` are those of the linter's built-in framework list and the project's technology words (Kotlin
`technologyWords`; Rust `platform-words` and `technology-words`). Whether a declaration crosses a unit boundary
follows `arch-package.md`, Units 6. What no check covers is answered by the checklist of the `package-layout`
skill.

#### Inside a unit

| Inside a unit | may depend on |
|---|---|
| `model` | other `model` packages: of a higher level or of another concept of the unit |
| `api` (contracts) | `model`; runtime contract parameters of the `Factory` exception below (nested in Kotlin; a `<Type>Factory` trait in the contract's file in Rust) |
| `usecase` | `api`, `model`, `util`, role kinds |
| implementations (technology packages and units), `decorator`, `stub` | `api` (the contract they implement, wrap or call), `model`, `util`, role kinds, same kind (`decorator` on `decorator`), and what sits in their own technology package or unit (`table`, `entity`, `database`, a class only they use beside them); in Kotlin, a router's implementation also the UI kinds it opens |
| `fake` (test implementations) | `api` (the contract it replaces; when that contract is a DI-module trait that exists by a trigger of `arch-package.md`, Contracts and implementations, that trait too), `model`, `util`, and the other fakes of its own unit's test sources and shared fakes that it hands out (in Rust, its crate's `test/` and `fixture/` trees); in Rust, a fake of the crate's `test/` tree also the `memory` implementation of its own concept |
| entry-point and UI kinds, the project's own words for them included (`command`, `event`, `gui`, `slot`, `component`, `context`, `route`, `composable` and its sub-packages, `viewmodel`, `feature`, …), and `warmup`, `migration`, `error` | `usecase`, `api`, `model`, `util`, role kinds; `theme` for the Compose kinds; the other UI kinds of the same unit, with no cycle between them: a whole depends on its parts (a screen on its components and layouts, a menu on its slots), and a whole is used only by what hosts or opens it (a parent composable, a component's `Render()`, a router's implementation) |
| `theme` (Compose) | `model`, `theme` (including the theme object's access to its `CompositionLocal`s) |
| `util` | `model`, `util`, a data type nested in an `api` contract; `theme` in a Compose unit; `table`, `entity`, `database` in a unit that is wholly one technology |
| role kinds | `api`, `model`, `util`, role kinds |
| `di` | everything |
| classes the platform constructs at the root of the entry-point unit | `di` to create and use the composition root; the UI kinds they host |

`theme` and `composable` with its sub-packages are Kotlin words: a Rust package with either name fails the build,
and a Rust UI crate takes its UI kind words from its framework and the project (`arch-package.rs.md`).

A row names kinds, not concepts, except for the platform-constructed root classes. A kind may depend on the
listed kinds of any concept and any higher level of its unit, with no cycle between packages
(`jail/model/JailInmate` on `PlayerId` in the unit's `model`). The `util`, `theme`, `decorator` and role-kind
rows allow references within the same kind; they do not grant that permission to every kind. A use case still
never calls another use case. Only `di` and the platform-constructed root classes may depend on `di`; ordinary
kinds do not gain that access. A fake that implements a DI-module trait names that trait: it replaces the
contract and does not depend on `di`. A Rust fake of the crate's `test/` tree may name the `memory` implementation
of its own concept, in `src/` or in the `test/` tree (`test/task/fake` with `task::memory` or `test/task/memory`),
when the scenario needs the contract it replaces to call back into the unit under test. Every other non-fake
implementation, the `memory` of another concept included, stays closed to a fake, and so does every
implementation named by a shared fake of the `fixture/` tree; the other fakes stay open to it as the table says.

Framework registration interfaces described in `arch-package.md` may be used by entry mechanisms,
implementations and DI, including through a permitted dependency on `Core(platform = false)`. This allows a
reference to the registration interface, not arbitrary dependencies between entry-point kinds. Domain models,
contracts and use cases may not depend on these interfaces. Unit dependency permissions remain unchanged.

The runtime construction exception in `arch-domain.md`, Factory, permits a nested `fun interface Factory`
in an `api` contract (in Rust, a `<Type>Factory` trait in the contract's file, `arch-domain.rs.md`) to
reference another contract solely as a runtime parameter of its creation function.
The factory returns the enclosing contract, and a DI module implements it. This exception adds no permission
for ordinary contract operations, implementation types or cycles.

#### Between units

The seven unit roles are Kotlin's `EntryPoint`, `Api`, `Impl(platform)`, `Technology`, `Ui(host)`,
`Core(platform)` and `Fake`, and Rust's `EntryPoint`, `Api`, `Impl(platform)`, `Technology`, `Ui(host)`,
`Core(platform)` and `ProcMacro`. A `Core(platform = false)` unit is marked `uiCore` when it depends on
Compose or its path ends in `ui` (`core/ui`), which prevents `Api`, `Technology` and non-UI `Core` units
from accidentally depending on the design system.

| Between units | may depend on |
|---|---|
| `EntryPoint` | every product unit except `Fake` and `EntryPoint` (in Rust, no `fake` feature in `[dependencies]`) |
| `Api` (including `<context>/contract` and `data/dao`) | `Api`, `Core(platform = false, uiCore = false)` |
| `Technology` (`data/exposed`, `chat/ktor`) | `Api`, `Core(platform = false, uiCore = false)` (`Technology` → `Technology` stays an explicit `allowedDependencies` exception) |
| `Impl(platform = false)` (`payment/impl`, `command`) | `Api`, `Core(platform = false, uiCore = false)` |
| `Impl(platform = true)` (`gui/bukkit`, `event-bukkit`) | `Api`, `Core(any, uiCore = false)` |
| `Ui(host = false)` (`payment/ui`) | `Api`, `Core(any)` (including `uiCore`), sibling `Impl` (same immediate parent) |
| `Ui(host = true)` | `Api`, `Core(any)` (including `uiCore`), sibling `Impl` (same immediate parent), other `Ui` |
| `Core(platform = false, uiCore = false)` | other `Core(platform = false, uiCore = false)` |
| `Core(platform = false, uiCore = true)` (`core/ui`) | other `Core(platform = false)` (including `uiCore`) |
| `Core(platform = true)` (`core/bukkit`) | other `Core(any, uiCore = false)` |
| `Fake` (Kotlin `<feature>/fake`) | only its sibling `Api` (in test source sets, also other `Fake`) |
| `ProcMacro` (Rust) | nothing of the project; every production unit may depend on it, whatever its own row says |
| `test` source set (in Rust, `test/` tree with `[dev-dependencies]`) | its unit's production row above, plus `Fake` / `testFixtures` (in Rust, `[dev-dependencies]` `features = ["fake"]` on `Api` crates); these additions are test-only |

Published non-core library units keep the library override (`all - Fake - EntryPoint`). Wire-contract units
(`<context>/contract`) follow the standard `Api` row and trigger `ContractUnitShape` strictly when
`role == Api` and the last path segment is `contract`.

No cycles between production units or between packages. Test-only dependencies never become production
edges; each compilation's dependency graph must remain acyclic. Only test source sets consume a
`<feature>/fake` unit or a Rust `fake` feature. These two tables are the whole list, plus the per-unit exceptions
the user approved in the linter configuration (Kotlin `allowedDependencies`; Rust
`[package.metadata.klibs-rules.checks.allowed-dependencies]`, `exceptions.rs.md`). Rust's `extension-kinds`, the
kinds besides `util` that may hold an inherent `impl` of a type declared in another file, is a per-project setting
the user approves in the same way (`exceptions.rs.md`).

#### Fixed kinds

The fixed kinds are `api`, `model`, `usecase`, `util`, `di`, `theme`, `decorator`, `stub`, `warmup`,
`migration`, `error`, `table`, `entity`, `database`, `composable` (its sub-packages are kinds too: `screen`,
`component`, `layout`, a project's own word) and `fake` (in a test tree, `testFixtures` or a `<feature>/fake`
unit; Rust: `test/` or `fixture/`); `theme` and `composable` are Kotlin only. A technology package is named
after a library the unit depends on, or `file`, `memory` (Rust also `system`). Ten built-in role kinds work
without extra configuration: `policy`, `strategy`, `builder`, `pipeline`, `codec`, `parser`, `formatter`,
`resolver`, `paginator` and `spec` (`state` is omitted so state types stay in `model`). Additional
entry-point, UI and role-kind words are configured in the project's linter configuration (Kotlin
`entryPointWords`, `roleKinds`; Rust `entry-point-words`, `role-kinds`); the Kotlin linter's built-in
entry-point and UI words include `component`, `viewmodel` and `feature`, and `entryPointWords` adds the
project's own. Any other package that holds files fails the build.
