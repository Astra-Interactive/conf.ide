# Testing Guidelines

Do not write tests that only verify language/library behavior or trivial data storage.

Avoid tests like:

```rust
#[derive(Debug, Clone, PartialEq)]
struct MyStruct {
    value: i32,
}

let my_struct = MyStruct { value: 10 };
assert_eq!(10, my_struct.value);
```

This only tests that Rust struct fields work.

Write tests only when they verify meaningful project behavior, such as:

* business logic
* validation rules
* edge cases
* error handling
* integration between components
* regressions for known bugs

Before adding a test, ask: **Would this test fail if our project logic were broken?**

If the answer is no, do not write the test.

Tests are written only when the task or the user asks for them (the testing rule). This rule decides which
of the requested scenarios are worth a test. Generated code and trivial field storage need no test that
merely repeats language or library behaviour. Generated code is what a derive or a macro writes
(`#[derive(Debug, Clone, PartialEq)]`, a `thiserror` `Display`). Host glue, as `testing.rs.md` defines it,
needs no test either, by what it does: it only hands values to and from the host.

The check of a type's invariant is project behaviour and needs valid and invalid input scenarios
(`Money::try_from` with a negative amount, `parse_money` with text that is not a number); checking that a struct
stored the value it was built with is not. The distinction is by what the code does, never by its module:
`model`, `di` and entry points may all contain behaviour worth testing. Meaningful integration tests can cover
wiring and lifecycle ordering without a dedicated test file for each type.
