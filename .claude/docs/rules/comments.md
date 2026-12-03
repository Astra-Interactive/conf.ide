## Comments

KDoc and rustdoc comments (`///`, `//!`) and code comments (`//`, `/* */`) are written when the task or the user
asks for them, in application code and in a published library alike. Without a request, exactly two kinds are
written:

- the comment `no-workarounds.md` requires on a workaround the user approved: it points at the external cause
  (the issue, the platform bug) and says nothing else;
- documentation a linter configured in the project enforces, and only the elements that linter demands. In
  Kotlin: detekt's `UndocumentedPublicFunction` or `UndocumentedPublicClass` where the project's detekt config
  enables them. In Rust: wherever the project runs clippy, its default `missing_safety_doc` lint demands
  `# Safety` on a public `unsafe fn` or `unsafe trait`, listing every invariant its caller must uphold;
  `undocumented_unsafe_blocks`, where the project enables it, demands a `// SAFETY:` comment on every `unsafe`
  block saying why those invariants hold; `missing_errors_doc`, `missing_panics_doc` and rustc's `missing_docs`
  demand their elements where enabled.

A doc comment or a comment in an old file stays; it is removed only in a refactoring the user asked for, never
by a task that plugs new code in.

When one is written, load the `docs-kotlin` skill (`.claude/skills/docs-kotlin/SKILL.md`) for Kotlin or the
`docs-rust` skill (`.claude/skills/docs-rust/SKILL.md`) for Rust: it says how it is written.
