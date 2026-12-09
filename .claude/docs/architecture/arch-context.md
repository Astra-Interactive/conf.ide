---
paths:
  - "**/build.gradle.kts"
  - "**/Cargo.toml"
---
## Boundaries between units

This rule says how units relate: what crosses between them, how a foreign model is kept out and what is shared.
Before adding or changing a dependency between units or kinds, read `unit-dependencies.md`: its tables are the
allowed edges, and the project's configured linter checks them.

### What crosses

- A contract's signatures use the provider's own model types, placed with the contract. An identifier is
  preferred over a whole object where the consumer only refers to something.
- A sub-context never reads another's tables or files; it calls the storage contract.
- A server and its client share wire types through a `<context>/contract` unit of serializable types and route
  constants; neither side's model crosses the wire.
- A sub-context publishes general events, shaped for no single consumer.
- Where a use case lives: `arch-package.md`, Units 4–6. A dependency the tables of `unit-dependencies.md` allow
  does not by itself justify putting code in an `api` unit.

### The anti-corruption layer

- When a provider's model is not yours to control (an external library, a platform API, a remote system, a
  third-party plugin), the integration with it is its own sub-context (`integration-<system>`) or a concept
  inside one. It declares in its own words what it needs, translates at its
  edge, and holds both what it calls on that system and what it exposes to it (`RatingPlaceholderExpansion`).
- A framework type that leaks into a contract (a paging type, a platform location) is the violation to look
  for: it is replaced by a model type and mapped in the implementation. A component's UI contract is the
  exception: it may use its own UI framework (Decompose's `ComponentContext`, `Value`) and its own `Render()`, as
  `arch-package.md`, Contracts and implementations, allows; a UI unit's models may carry Compose types as
  `compose.kt.md` allows.

### `core`

- What `core` holds and what it depends on: `arch-package.md`, Units 1. It has the same concept → kind shape as
  any unit.
- A platform unit of `core` keeps implementations directly in concept packages (`arch-package.md`, Concepts
  and kinds 2); the tables of `unit-dependencies.md` apply to it unchanged.
- A published library is a project of its own (`arch-package.md`, Units 1).
