## Rust: Clean code

The judgment of a Rust edit that no checker makes; the shared rules are `clean-code.md`.

### Names

* A variable, function, type, trait, file or module has a name that says what it means. A vague name (`data`,
  `temp`, `foo`, `manager`, `handler`) is used only where the meaning is obvious. A kind module that
  `arch-package.md` names is not a vague name.
* A function is named with a verb that says what happens; one that returns a value is never a bare noun
  (`card_segments()`, `featured_shortcuts()`, `title_style()` mislead). The usual verbs; another verb is fine when
  it says what happens as plainly:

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

* Logic is not duplicated.
* Before writing a helper, find the one that exists in the project, in `std` or in a crate the project already
  depends on, and use it: `Option::is_some_and`, `Result::inspect_err`, `Iterator::partition`.
* No overly complex one-liners, and no advanced language feature (macros, complex trait bounds, `unsafe`) unless
  it makes the code easier to read or is genuinely required; where `unsafe` may sit is `arch-package.rs.md`,
  Visibility. Another developer understands the code without a long explanation.

### Constructors

* Never instantiate concrete dependencies inside `new`, other constructors (`with_…`, `from_…`), `Default` impls
  or methods; create them at the composition root / DI module and pass them through `new`
  (`di-manual-constructors.rs.md`).

### Layout

* When rustfmt breaks a declaration after `=` or inside an alias's type, the code is shortened instead: first a name
  that repeats its context or a call that changes nothing goes; then a part is named on its own (a receiver or
  argument as a `let`, a constant as a `const`, a generic argument as an alias, a long path as a `use`).
* A condition that rustfmt breaks over several lines is split: first a guard (`let … else`, `if … { return …; }`)
  for a clause a later one depends on or one that is costly, then a named `let` per remaining clause.
* A `while` evaluates its condition every turn, so its clauses move into the loop:
  `loop { let …; if !… { break; } … }`.
