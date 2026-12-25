## Package layout: names

This rule lists the package and implementation names the linter reports, for Kotlin and Rust alike; a finding
names its section. Where a file goes is `arch-package.md`; the Kotlin and Rust mechanics are `package-layout.kt.md`
and `package-layout.rs.md`.

### Concepts and kinds

9. Naming: a concept is named in the project's words, singular, lowercase, one segment. Every package name is
   singular, and every segment lowercase, never camelCase (Kotlin: lowercase letters and digits; Rust:
   snake_case, `package-layout.rs.md`, Modules and directories); the plural words a project keeps are in its
   linter configuration (`pluralConcepts`; Rust `plural-concepts`).
10. Never a package name: `domain`, `application`, `infrastructure`, `presentation`, `ui`, `controller`,
   `entrypoint`, `impl`, `internal`, `repository`, `valueobject`, `aggregate`, `factory`, `exception`, `dto`,
   `type`, `enum`, `dao`, `common`, `shared`, `helpers`, `misc`, `port`, `adapter`, `in`, `out`, `spi`,
   `inbound`, `outbound`, `validation`. `table`, `entity` and `database` are allowed only in a unit that is
   wholly one technology or below a technology package in any unit (`arch-package.md`, Concepts and kinds 2 and
   3). The list applies to packages inside a unit: a unit's root package follows its unit path, and a unit name
   may keep a project's existing word (`data/dao` → `…data.dao`, `payment/impl` → `…payment.impl`).

### Contracts and implementations

- `Impl`, the `I` prefix and the `Interface` suffix are forbidden. `database`, `network`, `local` and `remote`
  are not technology names. The name a contract's implementation takes instead: `arch-package.md`, Contracts and
  implementations.
