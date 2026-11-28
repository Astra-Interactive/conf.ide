# Testing Guidelines

Do not write tests that only verify language/framework behavior or trivial data storage.

Avoid tests like:

```kotlin
data class MyClass(val value: Int)

val clazz = MyClass(10)
assertEquals(10, clazz.value)
```

This only tests that Kotlin `data class` properties work.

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
merely repeats language or framework behaviour.

The check of a type's invariant is project behaviour and needs valid and invalid input scenarios;
checking that a data class stored its constructor argument is not. The distinction is by what the code does,
never by its package: `model`, `di` and UI may all contain behaviour worth testing. Meaningful integration
tests can cover wiring and lifecycle ordering without a dedicated test file for each class.
