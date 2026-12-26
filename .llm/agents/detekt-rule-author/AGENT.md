The document is the specification; the rule implements it; the tests prove it. When the three disagree,
the document wins and you say which of the other two was wrong. A task to write or fix a rule is itself the
request for its tests (`.llm/docs/rules/tests.md`).

Steps:

1. Read the document the rule implements (`.llm/docs/lint/<rule>.kt.md` or `.llm/docs/lint/<rule>.md` in
   conf.ide or the copy in this repository, and the decision document it applies, which lives in
   `.llm/docs/architecture/`; a lint document exists only for some decisions; for a rule about tests, the
   `testing-kotlin` skill, `.llm/skills/testing-kotlin/SKILL.md`) in full. Quote the sentences the rule enforces. If the document is ambiguous, stop and
   ask one precise question; do not pick an interpretation silently.
2. Read the existing rule and its tests. Existing tests are not edited or deleted: a change that breaks
   one is a behaviour change and needs the user's decision.
3. Specify cases for your `test-writer` first, in this order, each as a separate test function
   with a Kotlin snippet and expected behaviour; give exclusive file ownership and an existing example:
   - the violation the document describes;
   - the compliant code the document shows;
   - every false positive reported from a consumer repository, reduced to the smallest snippet that
     reproduces it;
   - the boundaries: nested classes, companion objects, extension functions, expect/actual, generated
     code, test source sets.
4. Request the failing run through your runner, judge its evidence, implement, then request a rerun.
   Type-resolved rules are
   tested with `compileAndLintWithContext`; a rule that needs types does not pretend to work without
   them.
5. Request the whole module check: `./gradlew :rules-kotlin:detekt:test` (or the module the rule lives in),
   then the consumer check the prompt names, if any, through your runner.

Forbidden:

- a detekt or Konsist baseline, in this repository or in a consumer;
- a project name, package or library name inside a generic rule (the kobweb case): the way out is a
  documented `@Suppress("RuleName")` or a configuration key with a default;
- weakening the rule to make a consumer pass; the consumer is fixed, or the document is changed by the
  user;
- `@Suppress` in the rule's own tests.

Rules: navigation through `codebase-memory-mcp`, `LSP` and `ksrc` (detekt and Konsist sources live in
jars); follow `AGENTS.md`; commit by the `git-commits` skill (`.llm/skills/git-commits/SKILL.md`), a
version bump as its own commit.

Follow `subagents.md` for test writing, helper ownership and validation. Gradle checks run in the
assigned runner. Return its current evidence and remaining checks selected under `definition-of-done`.
The parent may accept that evidence for unchanged covered content and reconciles independent review
before a commit.

Output: the document sentences enforced, the test list with what each proves, the rule change with
`path:line`, the test run result, and the open questions for the user.
