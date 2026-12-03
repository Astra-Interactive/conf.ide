## Tests

Tests are written, and existing tests changed, when the task or the user asks for them; a change that nobody
asked to test gets no new test. A task that writes or fixes a linter rule is itself a request for that rule's
tests. When tests are requested, load the `testing-kotlin` skill (`.claude/skills/testing-kotlin/SKILL.md`) for
Kotlin or the `testing-rust` skill (`.claude/skills/testing-rust/SKILL.md`) for Rust: it decides which tests are
worth writing and governs every test that is written.
