## Kotlin: package layout

The package-layout rule (`arch-package.md`) says which package a file goes to. This rule says how Kotlin and
Gradle write those decisions and states the placement rules only Kotlin has. The Kotlin mechanics the linter
checks (visibility, Gradle and the version catalog, what goes in one file, the test tree) are
`package-layout.kt.md`.

### Packages and directories

- The directory is the package:
  `modules/data/dao/src/main/kotlin/com/example/plugin/data/dao/rating/api/RatingRepository.kt`
  declares `package com.example.plugin.data.dao.rating.api`.
- A unit's root package follows the project's existing convention, and a new unit takes the root package its
  neighbours would give it: one project keeps the container in the singular (`modules/jail` →
  `com.example.plugin.module.jail`), an app keeps the path after its container
  (`components/shop/payment/impl` → `com.example.shop.payment.impl`), another drops the platform suffix
  (`modules/event-bukkit` → `com.example.plugin.event`). A new project uses the base package followed by the
  unit path with hyphens removed and the container dropped. An Android unit's `namespace` is its root package.
- `api` is both a unit name (`gui/api`) and a kind package (`rating/api`).
- Platform code of a Multiplatform unit goes to its source set (`androidMain`, `iosMain`, `jvmMain`) at the
  same package path, never to a package named after the platform. `expect` sits in `commonMain` in the kind
  that owns the concept; each `actual` sits at the same path in its source set, in a file with the platform
  suffix (`Clipboard.android.kt`). A platform source set may hold types that exist only for that platform. The
  shared code is a library; each platform's application is an entry-point unit of its own; there is no
  `sharedLogic` or `sharedUI` unit.

### Entry points, use cases and the platform

- The kinds of `arch-package.md`, Concepts and kinds 3 and 4, take their Kotlin words from the framework:
  `service` (a periodic task), `route` (a Ktor route), `composable` only with Compose, the state holder by its
  class (`viewmodel` for an Android-style view model, `feature` for a mikro `CoroutineFeature`), and the Decompose
  proxy by its class (`component`); when a component holds a view model, each has its kind beside the other in
  the concept: `component` for the component (with its interface when another unit opens it), `viewmodel` for the
  view model it holds (`offer/component/DefaultOfferComponent`, `offer/viewmodel/OfferViewModel`), and `feature`
  for a `CoroutineFeature` state holder (`offer/feature/DefaultOfferFeature`).
- A framework registration interface: `fun interface RouteRegistry { fun register(routing: Routing) }` may stay
  in `core/route` (`arch-package.md`, Contracts and implementations).
- In a plugin built on AstraLibs, a use case, and a `warmup` or `migration` in a platform-free unit, reach the
  server through AstraLibs' `PlatformServer` and its `server/*` abstractions (`server/player`,
  `server/location`, `server/permission`) or the sub-context's own contract.
- A state holder or a component of a menu or screen (`viewmodel` or `feature` for a state holder, `component`
  for a Decompose component) holds no rule and calls use cases and contracts.
- A `viewmodel` or `feature` imports no Compose UI type (the `ui`, `foundation`, `material`, `material3`,
  `graphics`, `text` and `animation` packages of `androidx.compose` and `org.jetbrains.compose`);
  `androidx.compose.runtime` is allowed. A Decompose `component` is not a state holder and may import Compose for
  its `Render(Modifier)`.

### Contracts and implementations

- A polymorphic serialization data shape may use an interface in `model` when it declares only read-only data
  properties, with no functions, property implementations or behaviour. Inherited members satisfy the same
  restrictions; a companion of constants is allowed. Its properties carry scalar or model values. This is a data
  representation, not an operation contract; it does not permit model dependencies on `api`.

### Visibility

Decide the tier while writing the declaration: `package-layout.kt.md`, Visibility.

### DI modules

Which unit has a DI module, who owns each `lifecycle` and what `RootModule` lists: `di-manual.kt.md`.

### What goes in one file

The file rules are in `arch-package.md`, Files; Kotlin adds:

- The state type of a screen or a menu (`CheckoutState`) is its own file in `model/`: the view or the menu
  reads it, so it is returned to another class. It is never nested in the view model or state holder, and never
  a second declaration in that file.
- An `enum` created for one type is nested in it; otherwise it is a top-level family of its own.
- Passing 400 lines does not itself require a split (`arch-package.md`, Files); a class over the project's
  `LargeClass` limit (`function-body.kt.md`, Size) or detekt's `TooManyFunctions` limit (15 functions,
  `ignorePrivate = true`, so private functions and `@Preview` / standard multipreview functions are not counted:
  `compose.kt.md`, Previews) does, along a role of the project (`arch-package.md`, Files). The function count
  forces a split of a file below 400 lines too: the one exception to splitting only above 400 lines.
- The rest of what goes in one file: `package-layout.kt.md`, What goes in one file.

### Tests

- Three suites: in each sub-context's unit, model rules tested directly, use cases with fakes or in-memory
  implementations, technology packages against the real technology where it runs in a test (Exposed on an
  embedded database, a krate on a temporary directory); in the entry-point unit, integration tests of the
  wired application; architecture tests as their own suite.
- An in-memory implementation (`InMemory<Contract>`) goes where its constructor is: in production code when
  production code constructs it (a DI module, a demo instance), in the test tree when only the unit's own tests
  do, in `testFixtures` (KMP: `<feature>/fake`) when other units' tests do.
- Where a test file sits and is named, how fakes are named and shared, and the `memory` package:
  `package-layout.kt.md`, Tests.
