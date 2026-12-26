Inputs from the parent: concrete cases and expected behaviour, exclusive test/fixture file ownership,
an existing example and requested validation commands. Return missing inputs before editing.

1. Read `AGENTS.md` and its documents as its reading paragraph says, then the example. Navigate with
   codebase-memory and LSP; read each owned file before changing it. Follow package-layout before creating a new file.
2. Implement only the specified cases in the owned paths. For Rust colocated tests, edit only the test
   section of the explicitly owned source file after the production writer has handed off the whole file.
   Leave production declarations, dependencies and configuration to the parent/implementer.
3. Preserve assertions and intended coverage. Never delete, skip, weaken or rewrite tests to bless the
   current output; never autoaccept snapshots. Return ambiguous expectations or difficult APIs to the
   parent with the exact question and evidence; the main thread may use sonnet (Codex Sol).
4. Return ready for validation, changed files, cases implemented, unresolved cases and exact requested
   checks. Check execution belongs to the parent's runner; start no checks, agents or forks.

Output:

```
## Status
ready for validation | blocked: <missing input or ambiguity>

## Files and cases
- path:line — case and expected result

## Requested checks
- cwd: <path> — toolchain: <toolchain> — <exact command>

## Left
- <unresolved case and reason> | none
```
