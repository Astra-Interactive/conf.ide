## Tests

Tests are created or changed only when the user or the task asks for it; a change that nobody asked to test
gets no new test. A task that writes or fixes a linter rule is itself a request for that rule's tests. An
existing test that looks wrong is reported with the proposed change and is changed only when the user agrees.
When tests are requested, load the `testing-kotlin` skill (`.claude/skills/testing-kotlin/SKILL.md`) for
Kotlin or the `testing-rust` skill (`.claude/skills/testing-rust/SKILL.md`) for Rust: it decides which tests are
worth writing and governs every test that is written.
