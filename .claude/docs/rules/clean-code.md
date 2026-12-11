---
paths:
  - "**/*.{kt,kts}"
  - "**/*.rs"
---
## Clean code

Every source edit follows the principles of **Clean Code** by Robert C. Martin. These are the points shared by all
languages; a language's own judgment is `clean-code.kt.md` or `clean-code.rs.md`, and what a linter checks is its
lint documents.

### SOLID

Each function, type or module does one job, has one reason to change and mixes no unrelated responsibilities; code
is extended without modifying existing logic, every implementation of a contract can replace any other, and
interfaces and traits stay small. Dependency inversion: when a contract exists is `arch-package.md`, Contracts and
implementations.

### Functions

* Functions are deterministic when practical, and pure logic is kept separate from I/O.
* A new helper function goes where `arch-package.md`, Files, says (a step of its class or a general operation),
  also when it is added to an existing class.
* New code has no dead code or unused variables; an old file is edited only where the new code plugs in
  (`arch-package.md`, Existing code), so its dead code goes only in a refactoring the user asked for.
* Errors follow the language's error-handling rules (`error-handling.kt.md`, `error-handling.rs.md`).

### Design patterns

A pattern is used only when it makes the code simpler, cleaner or easier to extend; before using one, say briefly
why it fits the problem. A factory exists only as `arch-domain.md`, Factory, allows.

### Production quality

Every coding task is production-quality software design unless the user asks for a quick draft. That includes the
right amount of structure: the packages or modules, layers, interfaces or traits and build units the
package-layout rules call for, and no more.

### Before the final answer

Review the code and improve:

* Naming
* Duplication
* Function size
* Type responsibilities
* Coupling
* Testability
* Error handling
* Pattern usage
