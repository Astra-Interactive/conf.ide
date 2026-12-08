## Rust: Clean Architecture

Follow the principles of **Clean Code** by Robert C. Martin, and use a design pattern where it makes the solution
simpler. A checker checks what a rule states as a fixed name, number or shape; everything else in these rules is
the reviewer's call. The checked naming rules are `function-naming.rs.md`, the checked layout rules
`expression-layout.rs.md`, the checked function size, local result and inlining `function-body.rs.md`.

### Names

* A variable, function, type, trait, file or module has a name that says what it means. A vague name (`data`,
  `temp`, `foo`, `manager`, `handler`) is used only where the meaning is obvious. A kind module that the
  package-layout rule names is not a vague name.
* A function is named with a verb that says what happens; one that returns a value is never a bare noun
  (`card_segments()`, `featured_shortcuts()`, `title_style()` mislead). Every function that keeps its name, and
  the banned first words, are `function-naming.rs.md`. The usual verbs; another verb is fine when it says what
  happens as plainly:

  | Verb | When | Example |
  |---|---|---|
  | `select` | one of fixed values, chosen by a condition | `select_card_segments(stage)` |
  | `resolve` | a value from several sources or by precedence | `resolve_title_style(size)` |
  | `build` | a new value or collection assembled from parts | `build_shortcuts()` |
  | `create` | an aggregate factory with a rule, returning `Result` | `create_jail(name, location)` |
  | `compute` | a number or geometry | `compute_opacity(distance)` |
  | `format` | a value turned into text for display | `format_price(plan)` |
  | `parse` | text turned into a value, returning `Result` | `parse_order(raw)` |
  | `find` | a lookup that may return `None` | `find_plan(id)` |
  | `load` / `fetch` | a read from storage / from the network | `load_offer()`, `fetch_exchange_rate()` |
  | `save` / `send` / `notify` | a write, a dispatch | `notify_purchase_failed()` |
  | `is` / `has` / `can` / `should` | a `bool` predicate | `is_sentence_over(now)`, `can_read(user)` |
  | `to_<type>` | a conversion that copies from `&self` | `plan.to_plan_content()` |
  | `into_<type>` | a conversion that consumes `self` | `order.into_receipt()` |
  | `as_<type>` | a view of `&self`, no copy | `name.as_str()` |
  | `on_<event>` | a handler of a user action, one per action | `on_purchase()` |
  | `update_<thing>` | a state transition | `update_content(content)` |

### Functions

* A function is small, does one job, and keeps its logic shallowly nested; the limits are clippy's
  (`function-body.rs.md`, Size).
* Early returns and guard clauses come before nesting: `?`, `let … else { return …; }` and
  `if … { return …; }`.
* Logic is not duplicated.
* Before writing a helper, look for one that exists in the project, in `std` or in a crate the project already
  depends on, and use it: `Option::is_some_and`, `Result::inspect_err`, `Iterator::partition`. A helper that
  duplicates one that exists is dead weight.
* Functions are deterministic when practical, and pure logic is kept separate from I/O.
* New code has no dead code or unused variables (rustc's `dead_code` and `unused_variables`, failed by
  `-D warnings`); in an old file they are removed only in a refactoring the user asked for, never by a task that
  plugs new code in.

### Layout

The shapes a checker enforces are `expression-layout.rs.md`. These points around them are the reviewer's:

* When rustfmt breaks a declaration after `=`, or inside the type of an alias, the code is shortened instead
  (examples: `expression-layout.rs.md`, Declarations):
  1. a name that repeats its context, or a call that changes nothing, is shortened or dropped;
  2. a part is named on its own: the receiver of a call or one of its arguments as a `let` before it (a `const` for
     a constant), a generic type argument as an alias beside it, a long path as a `use` import.
* A condition that rustfmt breaks over several lines is split instead, in this order (examples:
  `expression-layout.rs.md`, Conditions):
  1. a guard (`let … else { return …; }`, `if … { return …; }`) for a clause that a later one depends on (a
     pattern that binds a value, a check before a field is read), and for a clause that is costly;
  2. a named `let` per remaining clause, named for what it means, so that the condition itself reads as a
     sentence.

  A `while` evaluates its condition on every turn, so its clauses move into the loop, never before it:
  `loop { let …; if !… { break; } … }`.

### SOLID

Each type or module has one reason to change and mixes no unrelated responsibilities; code is extendable without
modifying existing logic, every implementation of a trait can replace any other, traits stay small. Dependency
inversion: depend on traits, not concrete implementations; when a trait exists: `arch-package.md`, Contracts and
implementations.

### Design patterns

A pattern is used only when it makes the code simpler, cleaner or easier to extend; before using one, say briefly
why it fits the problem. A factory exists only as `arch-domain.md`, Factory, allows.

### Clarity

* No overly complex one-liners, and no advanced language feature (macros, complex trait bounds, `unsafe`) unless
  it makes the code easier to read or is genuinely required; where `unsafe` may sit is `arch-package.rs.md`,
  Visibility. Another developer understands the code without a long explanation.
* Errors follow `error-handling.rs.md`.

### Before the final answer

Review the code and improve:

* Naming
* Duplication
* Function size
* Type and trait responsibilities
* Coupling
* Testability
* Error handling
* Pattern usage
* File and module organization: answer the package-layout skill's checklist

Every coding task is production-quality software design unless the user asks for a quick draft. That includes the
right amount of structure: the modules, layers, traits and crates the package-layout rules call for, and no more.
