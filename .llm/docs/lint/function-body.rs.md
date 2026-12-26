## Rust: Function body

How long and how deep a function is. Each section names the required clippy configuration or `klibs-rules` rule
that enforces it; what it does not report is the reviewer's call.

### Size

A function is small and keeps its logic shallowly nested. The limits are the project's clippy thresholds, which its
`clippy.toml` sets: `too-many-lines-threshold = 60` (`too_many_lines`) and `excessive-nesting-threshold = 5`
(`excessive_nesting`), unless the project chose other values;
`[workspace.lints.clippy]` switches `too_many_lines` on. Both are written out because clippy's own defaults differ:
100 lines with `too_many_lines` off, and no nesting check. Clippy counts the body's lines of code, and it counts an
`impl` block and the function body as levels, so 5 leaves three nested blocks inside a method.

`LintConfig` of `klibs-rules` reports a missing threshold, an `excessive-nesting-threshold = 0` (which switches
the check off), and a `too_many_lines` or `excessive_nesting` lint that is missing or lowered; clippy then reports
the function.

In production `util/` modules, `UtilComplexity` additionally reports a function with more than 35 non-empty,
non-comment body lines, 4 or more non-trivial `match` arms, or more than 6 non-trivial branches
(`domain-shape.rs.md`, Util functions; `patterns.md`).
