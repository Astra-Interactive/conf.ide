## Rust: Function naming

A function is named with a verb that says what happens; the usual verbs are the table of `clean-code.rs.md`,
Names. `VerbReturnType` of `klibs-rules` enforces verb return types. Whether a verb says what happens plainly,
whether a name starts with a vague word (`get`, `map`, `make`, `do`, `handle`, `process`) and whether a name is a
bare noun (`title_style()`) stay the reviewer's call (`review-manual-checks.md`; `FunctionVerb` is retired).

### Names that keep their own

These functions keep their names, bare noun or vague first word alike:

1. a method of an `impl Trait for` block, which the trait names;
2. a test, named by the `testing-rust` skill;
3. `get`, `get_mut`, `get_unchecked` and `get_unchecked_mut` as the lookup of a collection type;
4. a method whose body only returns a field, named after that field (`fn total(&self) -> Money`);
5. a constructor (`new`, `with_<detail>`, `from_<source>`);
6. the `invoke` of a use case or a factory (the domain rule);
7. a DI `provide_…`.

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
