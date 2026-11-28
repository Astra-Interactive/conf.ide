## Dependency sources → `ksrc`

Use the **`ksrc`** CLI to read and search the source code of a project's Gradle dependencies. Never access
`.gradle` directly, and never inspect a Gradle dependency's `.jar` with `jar tf`, `jar xf`, `unzip` or a
similar shell command; ksrc is the route for those. A standalone `.jar` that is no Gradle dependency of the
project (a server plugin to inspect) is outside this rule. Start with `ksrc --help` if unsure.

```
# Search for a symbol/snippet across dependency sources
ksrc search <pattern> [--subproject <:gradle:path>] [--targets <kmp-targets>] [--module <group:artifact[:version]>] [--scope compile|runtime|test|all]

# Read a specific file by its file-id (returned by `ksrc search`)
ksrc cat <group:artifact:version!/path/inside/jar.kt>

# List resolved dependencies and check source availability
ksrc deps [--subproject <:gradle:path>] [--targets <kmp-targets>]

# Ensure sources are downloaded for a coordinate
ksrc fetch <group:artifact:version>

# Locate a cached sources artifact or file
ksrc where <group:artifact:version>

# Diagnose a failing resolve
ksrc doctor
```

When you need to understand an external library's API:

1. `ksrc search` for a symbol or snippet.
2. `ksrc cat` with the returned file-id to read the full source.
3. `ksrc deps` if you are not sure which artifact contains the symbol.

### Selecting a Gradle module

`--module` filters by Maven coordinate (`group:artifact[:version]`), not by Gradle path. A subproject is
selected with `--subproject :feature:checkout:impl`, and in a Kotlin Multiplatform module also with
`--targets` (`--targets jvm`, `--targets desktop`): without both a KMP module resolves to zero dependencies.
`--scope test` adds test dependencies. Each call runs Gradle configuration, tens of seconds in a large build.

### Isolated projects

ksrc passes `--no-configuration-cache` to Gradle, which Gradle refuses while the project's
`gradle.properties` sets `org.gradle.isolated-projects=true`. The ksrc call then carries the override in
its own environment, and the project's `gradle.properties` stays as it is:

```
GRADLE_OPTS="-Dorg.gradle.isolated-projects=false" ksrc search "<pattern>" --subproject :core:ui --targets desktop
```

The cause is the ksrc flag; the override applies to that one ksrc process and to no build.

### When the Gradle resolve fails

When `ksrc search` or `ksrc deps` ends with `E_NO_SOURCES` although `./gradlew` builds, and `ksrc doctor`
reports a failed Gradle resolve, read by explicit file-id instead:

1. Take the coordinate and version from the project's version catalog or build files.
2. `ksrc fetch <group:artifact:version>` downloads the sources jar and prints its path; `ksrc where` shows
   whether it is cached. A `-js` target artifact may answer `E_NO_SOURCES` to `fetch` while `cat` still opens
   its cached sources.
3. `ksrc cat '<group:artifact:version>!/<path>'`. Inside a Kotlin Multiplatform sources jar the path starts
   with the source set: `commonMain/`, `jvmMain/`, `jsMain/`, `skikoMain/`, then the package path
   (`ksrc cat 'com.example:paging:2.1.0!/commonMain/com/example/paging/PageResult.kt'`). Try `commonMain/`,
   then `<target>Main/`, then no prefix. "file not found in archive" means the archive opened and only the
   path is wrong.
