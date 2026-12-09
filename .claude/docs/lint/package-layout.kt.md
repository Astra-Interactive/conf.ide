## Kotlin: package layout mechanics

This rule lists the Kotlin and Gradle forms of the package layout that the linter reports; a finding names its
section. Where a file goes is `arch-package.md` with `arch-package.kt.md`; the shared names are
`package-layout.md`.

### Visibility

Kotlin has no package-private visibility: the package organises, only the file and the unit encapsulate.
Decide the tier while writing the declaration:

| Declaration | Modifier |
|---|---|
| used only inside the file that declares it | `private` in that file |
| used by other files of the same unit, such as an implementation its DI module constructs | `internal` |
| used by another unit: the contracts, models, model rules and use cases of an `api` unit, the `stub` and `memory` implementations another unit uses, shared fakes exported to another unit's tests, a DI module another unit constructs, the classes the platform constructs in an entry-point unit | none (public) |
| a `theme` object of the design-system unit, whether or not another unit reads it (`compose.kt.md`, Packages of a UI unit) | none (public) |

Public is Kotlin's default, so a public declaration carries no modifier. The keyword `public` is written
only in a library unit with explicit API mode on, where the compiler demands it, and nowhere else. Class
members are `private` unless another class uses them. Entry points such as `JailCommand` and `JailListener` are
`internal`: other units construct the unit's DI module, not its classes. The `test` source set sees `internal`, so nothing
in production is widened for same-unit tests. A fake exported through `testFixtures` or `<feature>/fake`
is public for its test consumers; an ordinary same-unit fake is `internal`.

```kotlin
// modules/jail/api: jail/file/FileJailRepository.kt, used by JailModule in the same unit
internal class FileJailRepository(
    private val folder: File,
    private val format: StringFormat
) : JailRepository
```

- A published library unit switches explicit API mode on (`kotlin { explicitApi() }`) so that every public
  declaration there is deliberate. Application and plugin units never switch it on.
- A declaration one library unit needs from another, but no consumer of the library should use, is public and
  marked with an opt-in annotation (a `@RequiresOptIn` marker), never placed in a package named `internal`.

### Units and Gradle

- A unit's logical name equals its physical location; a container directory is never included as a project of
  its own. The root project holds no sources. Build logic lives in an included `build-logic` build with one
  convention plugin per unit type, applied only where needed, never through `subprojects`. Dependencies are
  declared with `implementation`; `api` only for a type exported through a Multiplatform framework.
- The build file of a plugin's `api` unit (`gui/api`) declares no platform dependency (no Paper, no Bukkit);
  the platform unit (`gui/bukkit`) depends on it (`arch-package.md`, Units 4).
- The types of a `<context>/contract` unit are `@Serializable` (`arch-package.md`, Units 1).
- In a version catalog, no `[libraries]`, `[plugins]` or `[bundles]` alias is a prefix of another alias of the
  same table at a separator (`-`, `_` and `.` are one separator). Next to `a-b`, a new alias `a-b-c` turns
  `libs.a.b` into a group, and every build script that uses `libs.a.b` as a dependency stops compiling. The
  distinguishing segment comes before the shared prefix ends: `a-c-b` (the linter's `CatalogAliasPrefix`).

### What goes in one file

The file rules are in `arch-package.md`, Files, and `arch-package.kt.md`, What goes in one file; the linter also
reports:

- Same file as the type: its companion object and, for a sealed type, its variants; nothing else. Never a
  named class inside a function body, never an `inner class`. An anonymous `object :` inside a function only
  implements a type the project does not declare (a library's listener in a bridge, `no-callbacks.kt.md`).
- A file of top-level functions is named after what they do (`DurationFormat.kt`, `TransferLimit.kt` for a
  rule over several types), never `Utils.kt`.

### Tests

- `src/test/kotlin` mirrors `src/main/kotlin` package for package; `commonTest` mirrors `commonMain`, each
  platform test source set mirrors its main source set. A test file is named after the owner of the behaviour
  it checks (a use case, a repository implementation, a model rule, an entry point); a class with no behaviour
  of its own gets no test file.
- A `Fake…` scripts failures or records calls. A file of a `fake` package declares a `Fake…` class, and a double
  under another name is not written. A same-unit fake lives in the test tree in `fake/` inside the concept of the
  contract it replaces (`src/test/kotlin/…/data/dao/rating/fake/FakeRatingRepository.kt`). A double that only
  stores values in memory is not a fake but an in-memory implementation, `InMemory<Contract>` in a `memory`
  package of its concept, in the source set `arch-package.kt.md`, Tests names, at the same path.
- A fake that tests of other units need lives in the `testFixtures` source set of the owning unit at the same
  path (`java-test-fixtures` for JVM units, `android { testFixtures { enable = true } }` for Android units),
  consumed with `testImplementation(testFixtures(projects.modules.jail.api))`. A Multiplatform unit has no
  `testFixtures`: its shared fakes go to `commonMain` of a sibling unit `<feature>/fake`, in
  `<unit root>/<concept>/fake/` (`payment/fake`: `offer/fake/FakePaymentGateway.kt`). They are public and are
  consumed through a test source set's dependencies, never a production source set's. This is the exception
  to `fake` being confined to a test tree; the fake unit still depends on the `api` it fakes, not its `impl`.
- Which suites exist: `arch-package.kt.md`, Tests.
