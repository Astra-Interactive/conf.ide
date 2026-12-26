## Package layout

This file says where a file goes: the decisions made before a file is written. `arch-domain.md` says what a type
is and what it holds. `arch-context.md` says what crosses a unit boundary. `arch-package.kt.md` and
`arch-package.rs.md` say how Kotlin and Rust write these decisions and state the placement rules only that
language has. The names and shapes the linter reports (forbidden package names, implementation names,
visibility, build files and manifests, the test tree) are `package-layout.md` and its `.kt.md` and `.rs.md`
companions; those of the domain building blocks are `domain-shape.md` and its companions. The skill is the
order of steps and states no rule.

**Load the `package-layout` skill before the first new file of a task.**

Terms used below:

- **unit**: a build unit, a Gradle module or a Cargo crate;
- **context**: the business area a project or a part of it serves (`rating`, `jail`);
- **sub-context**: a part of a context with its own reason to change: an entry mechanism (`command`, `event`,
  `gui`), an integration with an external system (`integration-<system>`), storage (`data`), a capability with
  data or operations of its own (`vote`);
- **concept**: a package named for a thing in the project's words (`rating`, `jail`, `player`);
- **kind**: a package named for what its files are (`api`, `model`, `usecase`, `util`, `di`, `command`, `menu`);
- **entry point**: a class the platform calls (a command, a listener, a menu, a route, a screen, a task);
- **core**: the common unit for what two or more units use and that no single unit's concept names (Units 1);
- **feature**: another word for a sub-context (`gui`, `payment`); a feature unit is any unit of one. The same word
  names the state-holder kind of Concepts and kinds 4, whose package is `feature/`.

### Units

1. A project has seven unit roles — Kotlin: `EntryPoint`, `Api`, `Impl(platform)`, `Technology`,
   `Ui(host)`, `Core(platform)`, `Fake`; Rust: the same six plus `ProcMacro` in place of `Fake` (shared
   fakes live behind a crate's `fake` feature, `package-layout.rs.md`, Tests):
   - **sub-context units** of a context: `Api` (`modules/gui/api`, `modules/data/dao`), `Impl(platform = false)`
     (`modules/payment/impl`, `modules/command`), `Impl(platform = true)` (`modules/gui/bukkit`,
     `modules/event-bukkit`), `Technology` (`modules/data/exposed`, `modules/chat/ktor`) and `Ui(host)`
     (`modules/payment/ui`, with `host = true` when it composes other `Ui` units);
   - an **entry-point unit** (`EntryPoint`: `instances/bukkit`, `androidApp`): the classes the platform
     constructs (a plugin's main class; an Android `Application` and its `Activity`), `RootModule` and the
     `model` and `error` kinds of its framework failure type at its root, nothing else. Nothing depends on it.
     An application may have several, one per platform or a debug instance;
   - **`core`** (`Core(platform = false)` or `Core(platform = true)`): product-wide configuration,
     translation and permission models (a configuration a single unit loads from its own file is that unit's
     model), coroutine scopes (Rust: a `TaskScope`, `async.rs.md`), platform pieces as packages named for what
     they are (`core/coroutine`), never as tiny units, generic classes (no model type of the project in their
     signatures), `util` functions over platform and library types, and framework registration interfaces. It
     holds no use case and no repository, depends on no feature unit, and takes nothing before its second
     consumer. It may stay a single `Core(platform = false)` unit or split into platform-free `core/api`
     (`Core(platform = false)`) plus platform `core/bukkit` (`Core(platform = true)`). A Compose app adds a
     design-system unit (`core/ui`, a `Core(platform = false)` unit with Compose or path ending in `ui`);
   - a **`<context>/contract`** unit (an `Api` unit whose last path segment is `contract`) for the wire types
     a server and its client share, and a **`<context>/server`** unit beside it for what serves the routes;
   - a **tooling unit** with no product code: Kotlin's `build-logic` and `<feature>/fake` (`Fake`), or Rust's
     `ProcMacro` crate (`package-layout.rs.md`, Units and Cargo).
   A published library is a project of its own: a capability in it is a package in the unit of its platform scope
   (`core`, `core-bukkit`), and a unit only when it brings dependencies the others must not inherit; its units
   switch explicit API mode on (`package-layout.kt.md`, Visibility) and have no `api`/`impl` split.
2. A context is cut into sub-context units. The author decides the cut; the sub-context kinds in Terms are
   examples, not a closed list. New code is a new capability when no unit of the project names its concept yet and
   it brings a stored concept, a use case or entry points of its own; code for a concept the project has goes where
   that concept's code is. The capability's unit holds its use cases, the rules of its concept (`util`) and
   the models that storage does not hold; the units that show or trigger it take them from there. Its entry
   points go to the unit that holds that mechanism's entry points and no use case (`modules/command`,
   `gui/bukkit`), where the project has one, else stay in the capability; its storage goes where the project
   keeps storage (`data/dao`), else into a technology package of the capability's platform-free unit; an
   integration with a dependency of its own is `integration-<system>`. An agent never proposes to merge an existing cut; a merge the
   user asks for goes through the approval of Existing code.
3. Paths: in a project with one context, `modules/<sub-context>` (`modules/command`, `modules/gui`,
   `modules/data`); with several contexts, `modules/<context>`, and `modules/<context>/<sub-context>` once the
   author cuts it. A capability nothing else calls is one unit, `modules/<capability>`, split only as Units 4
   says; a capability that other units call keeps its shared contracts and models in `modules/<capability>/api`
   (other units depend only on an `api` unit) and its implementation, UI or platform units beside it (Units 4).
   A unit's root package follows the unit path: a Kotlin unit in the project's existing convention
   (`arch-package.kt.md`, Packages and directories), a Rust crate by the fixed name of `package-layout.rs.md`,
   Units and Cargo.
4. **Splitting a sub-context.** Every sub-context starts as one unit (`Impl(platform = false/true)`, e.g.
   `modules/command`, `modules/event-bukkit`) and splits along one of three axes only when needed:
   - **Platform split:** when a sub-context builds separately per host platform (two or more platforms, or
     platform code beside platform-free code that other units call), split into `api` (`Api`: models, use
     cases, contracts, stubs, platform-free implementations) and one `Impl(platform = true)` unit per host
     (`gui/api`, `gui/bukkit`, `gui/forge`). The platform unit holds everything that imports the host platform
     and local code only it uses; it takes platform-unit placement and visibility (in Rust, `package-layout.rs.md`,
     Visibility). In Multiplatform Kotlin or target-`#[cfg]` Rust, OS/architecture code stays in platform
     source sets or target `#[cfg]` blocks inside the unit, never separate units.
   - **Feature `api` / `impl` / `ui` split:** when other units call a feature whose implementation stays
     private, split into `api` (`Api`: contracts, signature models, their `util` rules, stubs, and shared
     use-case or component interfaces) and `impl` (`Impl(platform = false)`: implementations and use cases),
     plus a `Ui(host)` unit (`ui`) beside `impl` when UI lives in its own unit.
   - **Storage and technology split:** storage shared across sub-contexts, or a technology heavy enough for
     its own build (Exposed, Room, SQLx), splits into a contracts unit (`Api`, e.g. `data/dao`) plus one
     `Technology` unit per technology (`data/exposed`, `chat/ktor`). Single-sub-context file or memory storage
     stays a technology package inside its unit (`jail/file`, `memory`).
5. **Retired.** Unified into Units 4 (number left unused to preserve rule IDs).
6. A use case that several production units need lives in the `api` unit of the sub-context that owns the operation
   (rating a player is the rating menu's operation: `gui/api`); the others depend on that `api`. In an `api` unit,
   `usecase` may hold either a final concrete `*UseCase` class or a `*UseCase` interface whose `Default…`
   implementation sits in the sibling `impl` unit; outside an `api` unit, use-case interfaces, traits and abstract
   classes are forbidden. A new use case of a concept the project already has goes beside that concept's use
   cases; a new capability's use cases live in its `api` unit.
   Placement follows responsibility and production consumers, not the absence of platform imports or the name
   `…UseCase`.
   A use case used only by one unit stays in that unit's `usecase` (`Impl` or `Ui` when the feature has one).
   An unsplit owner's use case stays in its unit.
   Contracts, models, errors and functions used only by that implementation stay with it. The `api` package of a
   concept is a place for contracts inside any unit; it does not require an `api` unit. Types exposed by a shared
   contract stay with that contract, including nested and generic signature types; dependencies needed by shared
   API behaviour stay with that behaviour. Count actual calls, implementations and signature dependencies, not
   imports or declared Gradle dependencies. Tests, test fakes and construction by the entry point's DI alone do
   not justify promoting production code to an API unit. For published libraries, external consumers are part
   of the contract even when absent from this checkout.
7. A unit's directory never holds another unit: a split sub-context's directory is a container with no build
   file and no sources (`gui/api`, `gui/bukkit`).
8. **Retired.** Per-unit `README.md` files are no longer required (number left unused to preserve rule IDs).

### Concepts and kinds

Every source path reads `<unit root>[/<concept>[/<sub-concept>]]/<kind>[/<sub-kind>]/<File>`, the sub-kind only
for Compose's `composable` (Concepts and kinds 1) and for the `table`, `entity` and `database` kinds below a
technology package (Concepts and kinds 2): at most two concept levels, a concept and one sub-concept. A unit
holds its kinds at its root. A task creates a concept package for a thing the unit does not yet name when it adds,
for that thing, three or more files of two or more kinds; an aggregate (`arch-domain.md`) and a stored concept of
the storage contracts unit always get one. Files already placed are never regrouped; only the files the task adds
are counted. Two places hold files without a kind: the concept package of a unit that is wholly one
technology (2), and the root package of the entry-point unit, which holds the classes the platform constructs
beside its `di` and its root `model` and `error` kinds.

1. A package holds files or packages, never both: a concept holds packages, a kind holds files. A one-file
   kind package is normal. A kind package exists only when it has a file. Compose's `composable` may hold
   sub-packages (`screen`, `component`, `layout`, a project's own words) instead of files; the Kotlin Compose
   rule says when. Three packages hold both: the concept package of a unit that is wholly one technology
   (Implementation exception, 2), a technology package inside another unit (its implementations beside its own
   `table`, `entity` and `database` kinds, 2) and the root package of the entry-point unit (the classes the
   platform constructs beside `di` and the `model` and `error` kinds of its framework failure type).

   ```
   …gui.api.rating.change.model.RatingPlayer         data it returns
   …gui.api.rating.change.usecase.AddRatingUseCase   operation others call
   …data.dao.rating.api.RatingRepository             storage contract, in the concept it stores
   ```

2. **Implementation exception.** Direct-in-concept placement applies to `Technology` units (`data/exposed`),
   `Impl(platform = true)` units (`gui/bukkit`) and `Core(platform = true)` units (`core/bukkit`), which exist
   to implement contracts on one storage or platform technology; the helper libraries they use (cache4k) do not
   change that, and their implementations sit beside the others, named by their library
   (`Cache4kRatedUsersCache`). In such a unit (`data/exposed`), the concept package holds the implementations
   directly, and beside them the classes only they use (`RefreshingCache`). Everything else of that technology
   sits in kind packages (`table`, `entity`, `model`, `util`, `database`, `di`) at the level that uses it:
   inside the concept when only that concept uses it, under the unit root when several do. A technology
   package inside another unit (`jail/file`, `core/cache/cache4k`) holds only code built on that technology:
   implementations of contracts and the classes they use, or generic code that units of two sub-contexts need,
   and below it that technology's `table`, `entity` and `database` kinds.

   The platform unit of `core` (`Core(platform = true)`, e.g. `core/bukkit`) keeps the same rule: its
   implementations and the classes they use may sit directly in a concept (`item/ItemStackSerializer`). Its root
   still holds packages only; explicit `api`, `model`, `util` and `di` packages keep their usual rules.
   The tables of `unit-dependencies.md` apply to it unchanged. Assembly of a configured serializer format that
   registers concrete implementations belongs to `di`, not `util`.

   ```
   …data.exposed.rating.ExposedRatingRepository
   …data.exposed.rating.CacheRefreshingRatingRepository
   …data.exposed.rating.RefreshingCache
   …data.exposed.rating.table.UserRatingTable
   …data.exposed.database.RatingDatabase
   …data.exposed.di.ExposedModule
   ```

3. Kinds:

   | Kind | Holds |
   |---|---|
   | `api` | contracts of the concept: interfaces other files or units call |
   | `model` | the level's own types: data classes, sealed results, error families (one file each), events, config models |
   | `usecase` | operations (`arch-domain.md`, Use case) |
   | `util` | the level's short, stateless general functions (Files; `<=35` non-empty, non-comment lines, `<4` non-trivial `when`/`match` branches and `<=6` non-trivial branches; pure one-line lookup tables exempt; `patterns.md`): extensions (`<Subject>Ext.kt`) and top-level functions, the simple rules of the model among them (`arch-domain.md`); they take and return platform types and convert them (`DrawableResource.asPainter()`, a library callback as a `Flow`) but do no I/O, perform no platform effect (send, spawn, schedule) and hold no state; none has a receiver or parameter whose type is a contract of the project (a function type that stands in for one included) or calls one; never a class or an `object` declaration (in Rust an extension is a method of an `impl <Type>` block in `util/<type>_ext.rs`, or of a `<Type>Ext` trait when another crate declares the type, `arch-package.rs.md`, What goes in one file) |
   | `di` | the DI modules of the level (see the DI rule) |
   | entry-point kinds | named in the project's and the framework's vocabulary: `command`, `event`, `route`, `job`, `service` (run on a timer or its own lifecycle); for UI, see below |
   | `theme` | Compose only: the values (timings, colours, tokens; never a `Dp` or `TextUnit`) several composables of the level share, as an `object` of values; in the design-system unit also the theme itself, its `CompositionLocal`s and the `@Composable` theme function (`compose.kt.md`) |
   | `warmup` | a task the platform runs once at start to seed state (`RatingCacheWarmUp`), in the unit of the state it seeds |
   | `migration` | code that converts stored data or config from an old format, inside the concept it migrates (`core/settings/migration/ConfigSnakeCaseMigration.kt`) |
   | `error` | classes that turn a failure into the user's reply, in the unit of the mechanism that fails (`command/error/CommandExceptionHandler.kt`) |
   | technology packages | implementations of a contract and the classes they use, or generic code that units of two sub-contexts need, named by the library it uses (`exposed`, `krate`, `ktor`, `room`, `cache4k`) or by `file`, `memory` (Rust also `system`, `arch-package.rs.md`, Modules and directories) |
   | `decorator` | implementation kind (`Kind.IMPLEMENTATION`) holding contract wrappers named by the behaviour they add without a `Decorator` suffix (`RetryingPaymentGateway`), plus optional extension factories in a separate file `decorator/<Contract>Ext.kt` (Rust: `trait <Contract>Ext` in `decorator/<contract>_ext.rs`) returning the contract interface or trait (`patterns.md`) |
   | `stub` | a stub or preview implementation of a contract that other units need: every class or object in it implements a contract (an interface of an `api` package or unit, or a use case's, state holder's or component's interface) |
   | `fake` | test implementations that script failures or record calls; in test sources or `testFixtures` (in Rust, the crate's `test/` tree, or its `fixture/` tree behind the `fake` feature), or in `commonMain` of a dedicated Kotlin `<feature>/fake` unit; consumed only by tests |
   | `table`, `entity`, `database` | only in a unit that is wholly one technology, or below a technology package in any unit: its tables, its row entities, its connection |
   | role kind | a stateless class no row above fits, or branching/complex domain logic above the `util` limits (`patterns.md`): **10 built-in role kinds** work without extra config — `policy`, `strategy`, `builder`, `pipeline`, `codec`, `parser`, `formatter`, `resolver`, `paginator`, `spec` (`state` is omitted so state types stay in `model`); each holds `class` or `object` declarations (no top-level functions or interfaces) and may import `api`, `model`, `util` and other role kinds (`unit-dependencies.md`, Inside a unit). Any extra role kind is named by the last word of its class name (`PacketRegistry` → `registry`), never a fixed kind, technology, entry-point/UI word, or `Manager`, `Helper`, `Controller`, `Util`, `Utils`, and is added to the project's linter config in the same change (Kotlin `roleKinds`; Rust `role-kinds`) |

4. **UI vocabulary is derived, not fixed.** `composable` and `theme` mean Kotlin Compose and are used only
   there (`theme` holds the values several composables of a level share; the Kotlin Compose rule says what
   else a Compose unit holds); `viewmodel` means an Android-style view model, with or without Compose, `feature` a
   mikro `CoroutineFeature`, and `component` the Decompose proxy. For any
   other UI framework the names come from the framework's own classes and from the words the project already
   uses (AstraLibs' `Menu`: `gui` for menus, `slot` for menu parts, `context`, and `component` for the holder of
   a menu's state there — the framework's word, not the Decompose proxy). A router, the class through which the code opens a screen or a menu, is a contract like
   any other: its interface in `api` of the unit that owns navigation (`gui/api/router/api/GuiRouter`, in a
   `router` concept that also holds `model/GuiDestination` and `usecase/OpenGuiUseCase`), its implementation
   beside the other implementations in the platform or `impl` unit (`gui/bukkit/router/BukkitGuiRouter`).
5. **The project's word wins.** When a project already names a kind with its own word (`component` for a
   Decompose component), new files of that kind use it, unless the word is forbidden or plural
   (`package-layout.md`, Concepts and kinds 9 and 10).
6. **A file belongs to the sub-context of what it does, then to a kind by mechanism.** `RatingCacheWarmUp`
   seeds the rating cache at start, so it belongs to `data` (`warmup`); in a plugin built on AstraLibs it reaches
   the server through AstraLibs' `PlatformServer`. A listener of a platform event stays in its event unit even
   when it only loads a cache; a failure handler sits with the mechanism that fails.
7. **`model` and `util` live at every level.** A model or a general function (Files, a function is a step or a
   general operation) lives in the `model` or `util` of the level that uses it, even as one file
   (`integration/<system>/placeholder/model/PlaceholderConfig.kt`). A higher level's `model` or `util` holds only
   what several lower levels share; where a rule of a model that two units use lives: `arch-domain.md`, Rules live
   in `util`. `core` has the same concept → kind shape (`core/settings/model`, `core/util`).
8. **Before `util`, ask in order.** Is it a step of one class's algorithm? A private member of that class, no
   file (Files, a function is a step or a general operation). Does the file wrap a contract with cross-cutting
   behaviour (retry, cache, metrics)? `decorator/` (`patterns.md`). Does it implement or narrow a contract on a
   technology? Beside the other implementations. Does the platform run it at a moment (start, failure, tick)? The
   kind of that mechanism in the unit it serves. Is it generic code that units of two sub-contexts need? `core`,
   in the technology package of the library it is built on (`core/cache/cache4k/<Class>.kt`); the `api` and
   platform units of one sub-context share it through the `api` unit. Is it branching or multi-step domain logic
   exceeding the `util` limits (`>35` non-empty non-comment lines, `>=4` non-trivial `when`/`match` branches or
   `>6` non-trivial branches; `patterns.md`)? A role class in one of the 10 built-in role kinds (`policy`,
   `strategy`, `pipeline`, `codec`, `parser`, `formatter`, `resolver`, `paginator`, `spec`, `builder`) or an
   approved project role kind. Only when every answer is no and the file holds short, stateless general functions
   is it `util`. `util` and `model` are never the place for a class no kind fits: it takes the role kind, asked
   last.

   **Before `event`, ask the same way.** `event` holds listeners and platform event types, nothing else: a
   class a listener uses is not an entry point. Does the platform or the project's scheduler run it? The kind
   of that mechanism, never `event`: `service` or the project's word for it (`job`) for a timer or a lifecycle
   of its own, `warmup` for a task run once at start. Does it keep state between calls and touch no platform?
   Storage: a contract in `api`, its implementation in `memory` (`RatingCache` with `InMemoryRatingCache`).
   Does it keep state and act on the platform (entities it spawned, packets it sent)? A contract in `api` in
   model types, its implementation in the technology package named after the platform library, or directly in
   the concept when the unit is wholly that technology (2). Is it a flow of several steps (it reads a
   contract, applies a rule, acts on the outcome)? A use case: the listener turns platform values into model
   values before the call and applies the platform effect to the result after it (`KillEventListener` with
   `LowerKillerRatingUseCase`). Otherwise it is a conversion of platform values with no state: functions in
   `util`, an extension of the platform type. A platform effect (send, spawn, schedule) is no `util`: it is a step
   of the class that applies it (Files) or a contract. When none fits, the class takes the role kind.

How packages are named, and the words no package takes: `package-layout.md`, Concepts and kinds 9 and 10.

### Contracts and implementations

- An operation contract interface exists on **six triggers** and no other:
  1. another unit calls it;
  2. two or more implementations exist, a second one written in the same task counting;
  3. an inner part declares what it needs from an outer one;
  4. a test written in the same task replaces it with a fake, which is allowed only for a contract over I/O or
     the platform;
  5. an entry point or a use case needs state that is kept between calls (a cache of what was sent, cooldowns,
     open sessions), which is storage (Units 4): its contract in `api`, its implementation in `memory` (in a
     split feature, `memory` of the `impl` unit);
  6. an approved extension axis (`Strategy`, `Policy`, `Decorator`, `State`, `Adapter`, `Specification` —
     `patterns.md`) or a domain-independent primitive designed for swappable policies or reuse (including a Kotlin
     `fun interface` strategy injected into a constructor).
  Entities and single-unit use cases get no interface; pure logic gets an interface only under trigger 6, and a
  use case called across units gets an interface in the owner's `api` unit when its implementation lives in
  `impl` (Units 6). Whether a rule is a contract, a role class or a function: `arch-domain.md`, Domain service.
- A domain contract sits in the `api` package of its concept. Two kinds keep their interface with their
  implementation, named by what the class is: a split-feature use case's interface sits in `usecase` (Units 6),
  and a state holder's or a component's interface in its kind (`viewmodel` or `feature` for a state holder,
  `component` for a Decompose component), beside its `Default…` implementation
  (`gui/api/rating/list/component/RatingListComponent`); when another unit calls it, its interface sits in that
  kind of the owner's `api` unit and `Default…` in `impl`, or in its `Ui` unit (`ui`) when the feature has one
  (Units 6) (`payment/api/offer/component/OfferComponent`, `payment/ui/offer/component/DefaultOfferComponent`).
  A contract's implementation sits in the technology's package or unit (or `decorator/` for a contract wrapper,
  `patterns.md`), under the same concept, and is named by its technology or variant
  (`ExposedRatingRepository`, `InMemoryJailRepository`, `CacheRefreshingRatingRepository`,
  `RetryingPaymentGateway`). Test fakes use
  the `fake` kind and the test-sharing layout of `package-layout.kt.md` and `package-layout.rs.md`, Tests;
  preview stubs use `stub`. The names an implementation never takes: `package-layout.md`, Contracts and
  implementations. An implementation with no technology and no variant, such as a split-feature use case or a state
  holder behind its interface, is named `Default<Interface>` (`DefaultAddRatingUseCase`). `InMemory<Contract>`
  names a store that only holds its values in memory; a store that keeps them in memory and writes them to a
  file or a database is named by that technology (`YamlRatingRepository`, `FileJailRepository`) and sits in the
  technology's package.
- A framework registration interface stays in the package of its mechanism (`route`, `command`, or the
  project's equivalent), including in `Core(platform = false)` when several units use it. It connects
  implementations to the framework during setup; it is not a domain operation. Its instance members are abstract,
  synchronous functions returning `Unit`, with framework context parameters and no domain data parameters,
  state properties or default behaviour. For example, `core/route/RouteRegistry.register(Routing)` may
  name Ktor's routing context. Only those signature types gain a platform-import exception; other
  imports in the file and other declarations in `core` keep their restrictions. Explicit `api`, `model`,
  `usecase` packages and `Api` units do not gain this exception.
- A cache over storage: `arch-domain.md`, Repository.
- Dependency direction: the tables of `unit-dependencies.md`. A use case, a model and a domain contract import no
  platform or framework type, Decompose included (a model's exceptions: `arch-domain.md`, What the model may
  import); a framework registration interface has only the signature exception above. A Decompose component is not
  a state holder: the component and its interface may import its UI framework (Decompose's `ComponentContext`,
  `Value`, and the UI toolkit of its `Render(Modifier)`), nothing
  else of the platform. A state holder (`viewmodel`, `feature`) imports no UI framework type; Kotlin's line
  between the Compose runtime and Compose UI: `arch-package.kt.md`, Entry points, use cases and the platform.
- No pass-through and no use case calling another: `domain-shape.md`, Use case shape.

### Files

- A file holds one type family: a sealed hierarchy with its variants, or a data class with the data classes
  nested in it. A class with behaviour always has its own file, even one that a single class uses
  (`RefreshingCache` is not inside `CacheRefreshingRatingRepository.kt`). A class with behaviour is any class
  or object with a function body of its own (not a data class's generated members, not an enum's entries); a
  design-system component's public `<Component>Defaults` object is the one that sits in its component's file
  (`compose.kt.md`). A composable file's `private object` of constants holds values only, so it is no class
  with behaviour and sits in that file too (`compose.kt.md`, Constants of a composable). These mandatory file
  boundaries apply regardless of length. Further splitting of an otherwise correctly organised file is allowed only
  above 400 lines and must preserve those boundaries: a sealed family and required nested types stay together.
  Passing 400 lines does not itself require a split (Kotlin's class-size limit: `arch-package.kt.md`, What goes in
  one file). In Kotlin the one exception is the linter's function count (`TooManyFunctions`,
  `function-body.kt.md`, Size), which forces a split below 400 lines: a composable file is split as `compose.kt.md`,
  Previews, says, a `util` file by topic, one topic per file, named after what its functions do. A file of one
  receiver's extensions, `<Subject>Ext.kt` (the name is defined in Concepts and kinds 3, the `util` row), that
  outgrows the limit splits into `<Subject><Topic>Ext.kt` files (`StringFormatExt.kt`, `StringParseExt.kt`); a file
  mixing receivers is named after the decision. Rust has no function-count rule.
- A data class created as the property type of exactly one class is nested in it. A type created for two or more
  classes, or returned to another class, is top-level in `model`.
- Every error family is its own file in `model`, a sealed error with all its subclasses or a single error class
  (in Rust always one `enum`, of one variant when the family has one failure, `error-handling.rs.md`): an error
  a contract names in the `model` of the contract's level, any other in the `model` of the level that uses it,
  even one used by one class. There is no `exception` package.
- **A function is a step or a general operation.** A function that reads the state or dependencies of a project
  class with behaviour that keeps them (a repository implementation, a use case, a command, a component: anything
  built by DI or holding state) is that class's own member: `util` keeps no state and does no I/O. It is `private`
  except where the class's role allows more public members: a use case has only its `invoke`, so its steps stay
  private; a repository implementation's public members are only its contract's functions, so a function that reads
  its client stays private. A rule over the fields of a model or value type, or over a library or platform type, is a general
  operation in `util` (`JailInmate.isSentenceOver(now)`, `String.toSlug()`). For a function that takes everything
  it needs as parameters, one question decides: are its name and parameters understandable without this class?
  - No: a **step** of one class's algorithm. It is a `private` member of that class, even when the class grows
    (private helper methods stay in their class and are not pushed into `util`). A Compose composable file declares no class, so a step there is a `private` top-level
    function of that file (`compose.kt.md`); a function over a domain type follows the domain rule and is never in
    a composable file, the screen's own UI model type excepted: a function over it goes by this test like any
    function (`compose.kt.md`).
  - Yes: a **general operation** on a type. It goes to `util` of the level that uses it, even with one user and
    never in the type's own file: an extension in `util/<Subject>Ext.kt` (`KPlayerExt.kt`), or a top-level function
    in a file named after the decision. It is `internal` when only its unit uses it, public when another unit does
    (`package-layout.kt.md`, Visibility).

  ```kotlin
  // steps: private members, meaningful only inside their class
  private fun refreshStaleEntries()      // CacheRefreshingRatingRepository, walks its own cache
  private fun resolveKillerPenalty()     // LowerKillerRatingUseCase (`usecase`), reads its own config
  private fun resolveTargetInmate()      // JailCommand (`command`), reads its own parsed arguments

  // general operations: util of the level that uses them, even with one user
  fun String.toSlug(): String                                    // util/StringExt.kt
  fun Duration.format(): String                                  // util/DurationExt.kt
  internal fun JailInmate.isSentenceOver(now: Instant): Boolean  // jail/util/JailInmateExt.kt
  ```

  The linter's API ownership report (Kotlin `architectureApiOwnershipReport`, `api-ownership.txt`; Rust
  `api-ownership.txt`) also lists `util` functions with one production user (Kotlin: one file; Rust: one file and
  its enclosing type) as `CANDIDATE`, beside `RETAIN`, `UNCERTAIN`, `UNKNOWN` and `EXTERNAL`; tests and `di` do not count as users, and
  the report never fails the build. It recognises `util` by the same placement as the checks, and the `expect` and
  `actual` of one function are one member. A candidate is checked with the test above, never moved by count: a
  general operation with one user stays in `util`.

  A class over the linter's limits (in Kotlin `LargeClass` and the function count `TooManyFunctions`,
  `arch-package.kt.md`, What goes in one file) is split only along a role of the project that one of its parts
  already plays, and that part is placed by the kinds above:
  - it implements, wraps or narrows a contract: its own contract, or an implementation beside the others;
  - it is a separate action: its own use case;
  - it is a rule about a type: `util/<Type>Ext.kt`;
  - the platform runs it at a moment: the kind of that mechanism (`warmup`, `error`);
  - any other role: a role kind named by the last word of its class (Concepts and kinds 3, `PacketCodec` →
    `codec`).

  The steps of that part move with it: a `JailController` with a jail action and a free action splits into
  `JailPlayerUseCase` and `FreeInmateUseCase`, each with one `invoke` and its own steps (an existing class with a
  banned name; the split also removes the name). The extracted class passes the test of a function: its name and
  public functions are understandable without the original class, and it has callers or a reason to exist beyond
  holding that class's steps (the conditions of the role kind row apply). No class exists only to hold another
  class's steps, and none is a `Helper`, `Manager`, `Controller`, `Util` or `Utils`. A cut of an existing class and
  a forced split of an existing file move existing code, so the agent prints the proposed cut as a before/after tree
  and asks the user (Existing code); when no role is found it still proposes its best cut, marked as having no
  clear role. A class or file written in the current task is cut by the agent itself. A `util` file over the limit
  splits by topic, a one-receiver file into `<Subject><Topic>Ext.kt` files (above); an `object`, an interface or an
  enum over it follows the same role rule as a class. This bullet places functions inside a unit; a class of a
  real role sits beside its only user, and a unit's code moves to `core` when a second unit needs it (Units 1).
- A file that declares a class holds no top-level function. A function is never an `object` used as a namespace
  (a `theme` object holds values, not functions; Compose's two exceptions: the design-system theme object's
  `@Composable get()` of a `CompositionLocal`, Material's `MaterialTheme.colorScheme`, and a design-system
  component's public `<Component>Defaults`), and there is no `Helper`, `Util`, `Utils`, `Manager` or `Controller`
  class.
- Wire types without a `<context>/contract` unit: a route's types live with the route and a client's in its
  technology package.

### Existing code

- **Re-layout needs approval.** Merging, moving, renaming or deleting anything that exists (a unit, a package, a
  file, a class name, DI wiring) happens only after the user approved a printed tree "before → after". A request
  such as "fix the issues" is not that approval. Without it the rules apply to new files only. A declaration's
  place is decided when it is created; a later consumer uses it where it is when the dependency tables of
  `unit-dependencies.md` allow that edge; when they do not, the final message lists the move and the task stops short
  of that consumer. Three changes are approved in advance, each printed in the task's planned tree: an app use
  case's, state holder's or component's interface that another unit calls moves to the owner's `api` unit (its
  class becomes `Default…`, one DI line changes); an in-memory double that production code starts to construct
  moves from the test tree to production code; a double that other units' tests need moves to `testFixtures`
  (KMP: the
  `<feature>/fake` unit; Rust: `package-layout.rs.md`, Tests). Everything else waits for an approved tree.
- **Re-layout does not change mechanisms.** A move changes packages, imports and the DI lines the move forces,
  nothing else. The project's mechanisms stay as they are: its `Lifecycle` objects, how listeners start
  (`val job = flowEvent(...)`), its krates, its DI wiring. The applicable language's DI rule defines which
  conventions govern a new module; creating a module does not bypass that rule's applicability conditions.
  Existing wiring that breaks it (a flat `RootModule`) stays. Replacing a mechanism is a separate task the user
  asks for.
- Edit an old file only where the new code plugs in: a new call, a new branch, a new constructor argument, a
  new line of wiring, a new variant or property of an old type.
- New files follow this rule next to old packages named otherwise, except that the project's own word for a
  kind wins (Concepts and kinds 5). A new error goes to `model/`, not to an old `exception/`.
- No backward-compatibility shim unless the task asks for one: no migration of a renamed file or an old table, no
  deprecated alias, no overload kept for old callers.
- The final message lists the old files the rule would move, and where.
