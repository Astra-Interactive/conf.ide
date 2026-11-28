## Code region rules

Region markers and artificial section delimiters are forbidden. There are no exceptions in code written by hand;
a Rust file whose first line is a comment containing `@generated` is a tool's output (`arch-package.rs.md`, What
goes in one file).

Forbidden examples:

```text
// region
// endregion
// #region
// #endregion
// --------
// ========
// === Helpers ===
```

Do not add decorative comments, separator comments, or "section header" comments. Existing markers in a
file are not a reason to add new ones. When the user asks to refactor a file that already has them, delete them; a task that plugs new code into an
old file leaves them.

Prefer simple, readable code structure instead:

* use small functions
* use meaningful names
* group related logic naturally
* rely on file/module structure instead of comment regions

Comments never organize the file visually. A comment is written only when the task or the user asks for one,
or `javadoc.kt.md` / `rustdoc.rs.md` name its kind, and then it says why, not what.
