## Rust: Expression layout

How a declaration, a guard, a condition and a call are laid out across lines, and how a call chain reads. Each
section ends with the `klibs-rules` rule that enforces it and what that rule reports; what it does not report is the
reviewer's call.

Line breaks belong to `cargo fmt`: where a body, an initializer, an argument list or a long expression breaks is
what rustfmt prints by the Rust Style Guide, and that output stays (`cargo fmt --check`). The rules below change
the code, never rustfmt's layout of it.

### Declarations

`=` never ends a line. The initializer of a `let`, a `const` or a `static`, and the type of a type alias, start on
the line of their `=`, in an `impl` or a trait too (`const LIMIT: …`, `type Output = …;`), and a type alias is one
line, from `type` to `;`. A `where` clause is the exception: rustfmt always puts it, and then the `=`, on lines of
their own (`type Item<'a>`, `= &'a str`, `where`, `Self: 'a;`), and the type after `=` is still one line. Kotlin
keeps such a declaration by wrapping inside its initializer; rustfmt does not keep a layout written by hand (a
`.map_err(…)` moved to its own line goes back after `=`), so when rustfmt breaks a declaration after `=`, or inside
the type of an alias, the code is shortened instead, in the order of `clean-code.rs.md`, Layout.

```rust
// Bad
let serialized_invoice =
    serde_json::to_string(&reminder_invoice).map_err(|source| InvoiceError::Serialize {
        id: reminder_invoice.id,
        source: Box::new(source),
    })?;

// Good
let serialization = serde_json::to_string(&reminder_invoice);
let serialized_invoice = serialization.map_err(|source| InvoiceError::Serialize {
    id: reminder_invoice.id,
    source: Box::new(source),
})?;
```

```rust
// Bad
type ReminderGate =
    FeatureGate<InvoiceReminderModule, ConfigurationFlagReader<InvoiceReminderConfiguration>>;

// Good
type ReminderFlagReader = ConfigurationFlagReader<InvoiceReminderConfiguration>;
type ReminderGate = FeatureGate<InvoiceReminderModule, ReminderFlagReader>;
```

`InitializerOnDeclarationLine` reports a `let` with an initializer, a `const`, a `static`, an `impl` associated
`const` and a trait associated `const` with a default whose initializer starts on a line after its `=`, also inside
macro arguments, `select!` branches, the `[x; n]` form and item- or statement-bodied macros (`thread_local! { … }`,
`stream! { … }`). An assignment is not a declaration, and generated files are skipped.

`TypeAliasOnOneLine` reports a type alias, an `impl` associated type and a trait associated type with a default
whose text from `type` to `;` spans several lines, also inside an item-bodied macro. An alias with a `where` clause
is reported only when its type or its header (generic parameters and bounds) spans several lines. Generated files
are skipped.

### Guards in functions

Early returns and guards come before nesting: `?`, `let … else { return …; }` and `if … { return …; }`. A function
whose body is one `if` without `else` around two or more statements is a guard with an early `return`. An `if`
around one statement stays as it is: the guard would only add lines.

```rust
// Bad
fn restore_session(session: &Session, cache: &SessionCache) {
    if session.is_active {
        cache.warm(session.user_id);
        cache.mark_restored(session.user_id);
    }
}

// Good
fn restore_session(session: &Session, cache: &SessionCache) {
    if !session.is_active {
        return;
    }
    cache.warm(session.user_id);
    cache.mark_restored(session.user_id);
}
```

`FunctionSingleIfGuard` reports the body of a free function, an inherent or trait-impl method, a trait default
method or an `async fn` that is one `if` without `else` (an `if let` included) whose block holds two or more
statements. A closure or an `async` block is `ClosureSingleIfGuard`'s.

### Guards in closures

A closure or `async` block whose whole body is one `if` without `else` around two or more statements is a guard
with an early `return`, in a spawned task, `for_each` and an event handler alike. An `if` around one statement
stays as it is: the guard would only add lines.

```rust
// Bad
self.task_scope.spawn(async move {
    if is_visible {
        tokio::time::sleep(AUTO_HIDE_DELAY).await;
        banner.hide();
    }
});

// Good
self.task_scope.spawn(async move {
    if !is_visible {
        return;
    }
    tokio::time::sleep(AUTO_HIDE_DELAY).await;
    banner.hide();
});
```

`ClosureSingleIfGuard` reports a closure or `async` block whose body is one `if` without `else` (an `if let`
included) whose block holds two or more statements. A function body is `FunctionSingleIfGuard`'s.

### Conditions

A condition that rustfmt breaks over several lines is split, in the order of `clean-code.rs.md`, Layout. When the
named values still do not fit on one line, rustfmt breaks the condition before each `&&` or `||`, and that layout
stays: `bool` has no `and` or `or` method to chain.

```rust
// Bad
if let CheckoutState::Content(content) = &current
    && content.stage == CheckoutStage::Payment
    && !content.is_busy
    && content.cart.expires_at > now
{
    return CheckoutState::Content(CheckoutContent {
        is_busy: true,
        ..content.clone()
    });
}
current

// Good
let CheckoutState::Content(content) = &current else {
    return current;
};
let is_payment_stage = content.stage == CheckoutStage::Payment;
let is_idle = !content.is_busy;
let is_cart_alive = content.cart.expires_at > now;
if is_payment_stage && is_idle && is_cart_alive {
    return CheckoutState::Content(CheckoutContent {
        is_busy: true,
        ..content.clone()
    });
}
current
```

```rust
// Bad: the call is evaluated once, before the loop
let is_item_valid = queue.poll(timeout).await.is_ok_and(|item| item.is_valid());
while is_item_valid {
    record_item(&queue);
}

// Good: the clauses are evaluated on every turn, inside the loop
loop {
    let polled = queue.poll(timeout).await;
    let is_item_valid = polled.is_ok_and(|item| item.is_valid());
    if !is_item_valid {
        break;
    }
    record_item(&queue);
}
```

`BooleanOperatorWrapping` reports an `if`, `while` or match-guard condition that spans several lines, unless it is
built only of paths, `!path` and literals joined by `&&` or `||`. A multi-line condition with no `&&` or `||` (one
call or method chain that rustfmt breaks) is reported too. It does not check where the clauses went, so a `while`
whose clauses were named before the loop, as in the Bad example above, passes; nor a multi-line `bool` outside a
condition (a `let` initializer, an argument, a closure's result).

### Arithmetic before a trailing call

One arithmetic operator (`+`, `-`, `*`, `/`, `%`) directly before a trailing method call (`.round()`, `.max(…)`,
`.clamp(…)`) is written as its `std::ops` method (`add`, `sub`, `mul`, `div`, `rem`), so the chain reads left to
right without parentheses. The prelude does not bring these traits: import the one you call
(`use std::ops::Mul;`). Two or more operators before a trailing call: a named `let` first, then the call;
`a.mul(b).add(c)` is never written. An expression with no trailing call keeps its operators
(`subtotal * (1.0 + tax_rate)`).

```rust
// Bad
let line_height = (font_size * line_height_scale).round();

// Good
let line_height = font_size.mul(line_height_scale).round();
```

`OperatorBeforeTrailingCall` reports a method call on a parenthesized arithmetic expression (`(a * b).round()`),
whatever the number of operators. Where the file imports the `std::ops` trait by `use`, it also reports two chained
`add`, `sub`, `mul`, `div` or `rem` calls (`a.mul(b).add(c)`) and one such call with one argument that no method
call follows (`a.mul(b)`, which is `a * b`). It skips a call whose value is discarded and a chain rooted at
`Type::f(…)` of a type of the file with an inherent method of that name (a builder). Without the `use` the method
forms are not checked.

### Calls on values

Kotlin's `.invoke()` rule, which shows that a value is called rather than a declared function, has no Rust form to
add: a use case or a factory is already called through its `invoke` method (the domain rule), and a closure held in
a field can only be called as `(self.refresh)()`, whose parentheses already show a value being called.
`Fn::call`, the counterpart of `.invoke()` on a closure, is unstable (`fn_traits`).
