## Rust: Function body

How long and how deep a function is, how it builds a local result, and when a private function is written inline.
Each section ends with what enforces it, the required clippy configuration or a `klibs-rules` rule, and what that
reports; what it does not report is the reviewer's call.

### Size

A function is small and keeps its logic shallowly nested. The limits are the project's clippy thresholds, which its
`clippy.toml` sets: `too-many-lines-threshold = 60` (`too_many_lines`) and `excessive-nesting-threshold = 5`
(`excessive_nesting`), unless the project chose other values;
`[workspace.lints.clippy]` switches `too_many_lines` on. Both are written out because clippy's own defaults differ:
100 lines with `too_many_lines` off, and no nesting check. Clippy counts the body's lines of code, and it counts an
`impl` block and the function body as levels, so 5 leaves three nested blocks inside a method.

`LintConfig` of `klibs-rules` reports a missing threshold, an `excessive-nesting-threshold = 0` (which switches
the check off), and a `too_many_lines` or `excessive_nesting` lint that is missing or lowered; clippy then reports
the function.

### A local result is one expression

A local result is one expression (`sum`, `fold`, `collect`, an `if` or `match` value), never a `let mut` that a
loop or a chain of `if`s reassigns.

```rust
// Bad
let mut total = Money::ZERO;
for line in &cart.lines {
    total += line.price;
}

// Good
let total = cart.lines.iter().fold(Money::ZERO, |sum, line| sum + line.price);
```

`ReassignedLocal` reports a `let mut x = <init>;` directly followed by one of:

- a `for` loop whose only statement accumulates into `x`, bare or inside one `if` or `if let` without `else`:
  `x op= e;`, or `x.push(e)`, `push_str`, `insert` or `extend` when `x` is a std collection (its initializer is
  `Vec`, `String`, `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet`, `VecDeque` or `BinaryHeap` `::new`,
  `::with_capacity` or `::default`, or `vec![…]`, or its `let` is annotated with one of those types);
- an `if` / `if let` / `else if` chain or a `match` whose every branch is only `x = e;` (an `if` may lack its last
  `else`, an arm may be empty).

It does not report a loop or branch with `?`, `.await`, `return`, `break`, `continue` or a macro other than
`format!` and `vec!`; a labelled loop; an `x` read in the iterator, a condition or a value; a second statement
between the `let` and the loop or branch; a `while` or `loop`; a tuple pattern, a `let` without initializer, a
`ref mut` or `@` binding, a `let … else`.

### A private function called from one place is inline

A private free function called from one place is written inline at its call site; reading the steps in place is
easier than following a name. It stays a function where inlining would pass the `too_many_lines` or
`excessive_nesting` limit of Size, or where a document extracts it. A private method called once stays a method
(the Good examples of `code-ordering.rs.md`).

`SingleUsePrivateFunction` reports a free function with no visibility modifier whose name occurs twice in its
file: the definition and one plain call in another function. Calls are matched by name alone: a method call
`x.name()` counts as a call site too, so it can stand in for the free function's call. It does not report:

- a method or associated function, a nested `fn`, `main`, a recursive function;
- a function with an attribute other than a doc comment, `async`, `const`, `unsafe`, `extern`, generics or an
  `impl Trait` parameter, or a body with `?`, `return` or `.await`;
- a function used as a path value (`.map(parse)`), or whose name occurs anywhere else in the file: an identifier, a
  word in a string literal (a `{name}` format capture, `#[serde(default = "name")]`), a macro token;
- a call inside a macro argument, or outside any function (a `const`, a `static`, a trait default method);
- a file that declares a `mod x;` at any depth, a `test` or `fixture` tree, a `cfg(test)` item, a module path
  with a `util` module;
- a call site where the merged body would pass 60 lines or 5 nested blocks. These limits are fixed in the rule and
  do not follow a project's own `clippy.toml`.
