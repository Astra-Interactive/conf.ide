## Rust: Function naming

A function is named with a verb that says what happens; the usual verbs are the table of `clean-code.rs.md`,
Names. The `klibs-rules` rules `FunctionVerb` and `VerbReturnType` enforce the banned first words and the verb
return types. Whether a verb says what happens as plainly as the table's, and whether a name is a bare noun
(`title_style()`), stay the reviewer's call.

### Names that keep their own

These functions keep their names, bare noun or banned first word alike:

1. a method of an `impl Trait for` block, which the trait names;
2. a test, named by the `testing-rust` skill;
3. `get`, `get_mut`, `get_unchecked` and `get_unchecked_mut` as the lookup of a collection type;
4. a method whose body only returns a field, named after that field (`fn total(&self) -> Money`);
5. a constructor (`new`, `with_<detail>`, `from_<source>`);
6. the `invoke` of a use case or a factory (the domain rule);
7. a DI `provide_…`.

`FunctionVerb` skips 1–4: a function in an `impl Trait for` block; a function under `#[test]` or `#[tokio::test]`
(also through a `use` of `tokio::test`); one of the four lookup names when it takes a receiver and at least one
more parameter, whether or not its type is a collection (the reviewer's); a method whose whole body is
`self.<name>`, `&self.<name>`, `&mut self.<name>` or `self.<name>.clone()`, `<name>` being the method's name. 5–7
carry no banned word.

### Banned first words

The first word of a function name is never `get`, `map`, `make`, `do`, `handle` or `process`. `map` is the word of
`Option`, `Result` and iterators (`to_content`, not `map_to_content`); the others say nothing about what happens.
The first word is the name up to its first `_`; the same letters later in the name are not banned
(`build_door_map`, `is_processed`; `get_user`, `map_to_content`, `handle_click`, `do_work` are banned).

`FunctionVerb` reports every function, a nested one and a method declared in a trait body included, whose first
word is banned, unless Names that keep their own 1–4 applies. A bare `get` or `get_mut` without a receiver, or
with no parameter besides it, is reported.

### Verb return types

A verb of the table that fixes the return type keeps it: `create_` and `parse_` return `Result`, `find_` returns
`Option` or `Result<Option<_>, _>`, `is_`, `has_`, `can_` and `should_` return `bool`; a `Result<bool, _>` is not a
`bool`. A function that returns something else takes another verb.

```rust
// Bad
trait PlanRepository {
    fn find_plan(&self, id: PlanId) -> Plan;
    fn is_active(&self, id: PlanId) -> Result<bool, PlanError>;
}

// Good
trait PlanRepository {
    fn find_plan(&self, id: PlanId) -> Option<Plan>;
    fn load_activity(&self, id: PlanId) -> Result<bool, PlanError>;
}
```

`VerbReturnType` reports a free function, an inherent method or a trait method declaration whose first word is one
of these and whose return type does not match, also behind `impl Future<Output = …>`,
`Pin<Box<dyn Future<Output = …>>>` and `BoxFuture<…>`. `Result` and `Option` are resolved through `use` and local
aliases, so another crate's alias counts when it is named `Result`. It does not report a method of an
`impl Trait for` block, a test (`#[test]`, `#[tokio::test]`), an item under `cfg(test)`, the `test` and `fixture`
trees, a nested `fn`, an associated function of a model type and a free `create_*` that `AssociatedFactoryFunction`
reports, nor a `parse_<type>` that `ValueObjectShape` reports. `format_` is not checked.
