---
name: testing-kotlin
description: Kotlin tests. Use it before writing or changing a Kotlin test or fixture, and before deciding which requested tests are worth writing; tests only when the task or user asks. Gives what a test must prove, GIVEN_WHEN_THEN names, fakes, where tests and fakes live, coroutine tests and frameworks.
version: 1.0.0
---

# Testing (Kotlin)

## When tests are written

Whether a test is written at all is the rule of `tests.md`; the sections below govern every test that is written.

## Which requested tests are worth writing

This section decides which of the requested scenarios are worth a test.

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

* Generated code and trivial field storage need no test that merely repeats language or framework behaviour.
* Requested tests cover the project behaviour the request names, through meaningful behaviour tests; this section says what counts. The check of a type's invariant is project behaviour and needs valid and invalid input scenarios; checking that a data class stored its constructor argument is not.
* The distinction is by what the code does, never by its package: `model`, `di` and UI code may hold validation, transformations and lifecycle ordering worth testing. Meaningful integration tests can cover wiring and lifecycle ordering; a separate test file for every class is not required.
* Within the requested scope, tests cover as many scenarios and edge cases as possible without duplicating existing tests.
* Focus on multithreading and race conditions corner cases.
* Tests should verify expected behavior, not implementation details.
* Do not write tests that simply mirror the current code structure.
* You are testing the expected business logic, not the actual one.
* The aim of the tests is to validate the intended behavior/contract and reveal bugs, not to lock in incidental current behavior or implementation details.
* If you're not sure what the business logic of the class is, ask the user.

Good test focus:

```kotlin
@Test
fun GIVEN_existing_active_customer_WHEN_order_is_created_THEN_order_is_saved()
```

Bad test focus:

```kotlin
@Test
fun GIVEN_create_order_WHEN_execute_called_THEN_repository_save_called_once()
```

The second test verifies implementation detail. The first verifies the expected behavior of the use case.

## Writing a test

When writing a test, make sure that:

* Test domain logic without frameworks.
* Test use cases with fakes or in-memory implementations of the contracts they call.
* Test technology packages with integration tests where appropriate.
* Avoid mocking value objects and simple data classes.
* Prefer fakes over mocks for repositories and gateways when behavior matters.
* Test names use `GIVEN_<state>_WHEN_<action>_THEN_<outcome>`: the three keywords in upper case, everything between them in `snake_case`.
* These names break detekt's `FunctionNaming` rule on purpose. Suppress it once per test file with `@file:Suppress("FunctionNaming")` at the top of the file; never rename the tests to satisfy the linter and never disable the rule in the detekt config.
* Production code is not reshaped for a test: no function, parameter or visibility change exists only so a test can reach or replace something (`di-manual-constructors.kt.md`). When a requested test cannot be written without such a change, including a change to a base class, ask the user.
* For tests involving coroutines/reactivity, `cashapp/turbine` can be used, if `kotlinx.coroutines.test` is not enough. Otherwise tests can be flaky.
* A coroutine test runs in `runTest` from `kotlinx.coroutines.test`, never in `runBlocking`: `runTest` skips `delay` and reports coroutines that leak from the test. The test returns it, `fun GIVEN_…(): TestResult { return runTest { … } }`: on JS a test must return what `runTest` returns.

Example:

```kotlin
@file:Suppress("FunctionNaming")

package com.example.order.usecase

class CreateOrderUseCaseTest {
    @Test
    fun GIVEN_empty_cart_WHEN_order_is_created_THEN_returns_cart_is_empty(): TestResult {
        return runTest {
            val createOrderUseCase = CreateOrderUseCase(
                orderRepository = FakeOrderRepository(),
                paymentGateway = FakePaymentGateway()
            )

            val result = createOrderUseCase.invoke(
                CreateOrderCommand(customerId = CustomerId("customer-1"), items = emptyList())
            )

            assertEquals(CreateOrderResult.CartIsEmpty, result)
        }
    }
}
```

Example fake:

```kotlin
internal class FakeUserRepository : UserRepository {
    private val users = mutableMapOf<UserId, User>()
    val saved = mutableListOf<User>()

    override suspend fun findById(id: UserId): User? {
        return users[id]
    }

    override suspend fun save(user: User): SaveUserResult {
        users[user.id] = user
        saved += user
        return SaveUserResult.Success
    }
}
```

### Where tests live

* `src/test/kotlin` mirrors `src/main/kotlin` package for package: `…data.exposed.rating.ExposedRatingRepository` is tested by `src/test/kotlin/…/data/exposed/rating/ExposedRatingRepositoryTest.kt`. In Kotlin Multiplatform, `commonTest` mirrors `commonMain`.
* A constant or a builder function of a test is a private member of the test class (a constant in its companion object); two test files that need the same literal each declare it. What tests share has behaviour: a fake or an in-memory implementation.
* A same-unit fake lives in `fake/` inside the concept of the contract it replaces, in the test tree: `src/test/kotlin/…/data/dao/rating/fake/FakeRatingRepository.kt` fakes `…data.dao.rating.api.RatingRepository`. A fake scripts failures or records calls; a double that only stores values in memory is an in-memory implementation, placed by `package-layout.kt.md`, Tests.
* A fake that tests of other build units need lives in the `testFixtures` source set of the unit that owns the contract, at the same path, and is never copied into each consumer. In Kotlin Multiplatform, shared fakes instead live in `commonMain` of a sibling `<feature>/fake` unit, under `<unit root>/<concept>/fake/`. Shared fakes are public and consumed only by test source sets; ordinary same-unit fakes are `internal`. `package-layout.kt.md`, Tests gives the Gradle setup.

### Frameworks and running

**Frameworks**: `kotlin.test`, `kotlinx.coroutines.test`

**To run tests on kotlin-jvm:** `./gradlew test`
**To run tests on kotlin-multiplatform:** `./gradlew allTests`
