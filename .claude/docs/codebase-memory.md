# Codebase Navigation

Use the installed `codebase-memory` skill for structural exploration, callers and impact analysis.
Prefer graph and LSP tools for relationships. Use direct reads for known files and text search for
literals, resources, configuration and graph coverage gaps, within the agent's tool permissions.

## Make sure the server is connected

When graph tools fail or disappear, the investigation owner recovers the server first. The daemon is
shared by every session, so another agent reports the failure to that owner at once.

1. Tell a missing session tool from a hung daemon. `pgrep -fl cbm-daemon-internal` lists the daemon, and
   `~/.cache/codebase-memory-mcp/logs/cbm-daemon.log` holds its log.
2. A daemon that runs but leaves calls timing out is hung: stop that process. The next server call starts
   a new one; confirm with `index_status`.
3. Session tools that vanished come back only when the server is reconnected (`/mcp` in Claude Code),
   which the user does. Meanwhile `codebase-memory-mcp cli <tool> '<json-args>'` runs one tool locally.
   When the CLI refuses to start because of a running daemon, report its message as it is.
4. A Bash `cd` has made the server index another directory and drop the session's tools. Pass absolute
   paths and `git -C <repo>` instead.

When the tools do not answer after about a minute of recovery, tell the user right away what failed and
what you tried (a subagent tells its parent, which tells the user in its next message). Then continue the
parts of the task that do not need the graph with permitted LSP, reads and search, and report the
resulting coverage limit.

## Keep the index up-to-date

The investigation owner establishes graph freshness for the repository and relevant revision once:

1. Check the project with `index_status` (run `list_projects` if you are not sure the project is registered).
2. If the project is not registered or not indexed yet, run `index_repository` on the repository root.
3. If the project is indexed, run `detect_changes` to verify whether the working tree has changed since
   the last indexing (new branch, fresh pull, local edits). Re-index with `index_repository` only when it
   reports changes; do not re-index a large repository unconditionally.

Pass the project ID, root and indexed revision to other agents using that evidence. Recheck after changes
that affect the relationship being queried. A known current source file can be read directly while an
index is updating. Confirm graph findings against the current source before changing behavior.

## Repair a broken index

An index is broken when a current source file that is not excluded has no symbols after a re-index, or
when graph calls fail on an indexed project. An ordinary coverage gap reported by `index_status` or
`check_index_coverage` is not breakage: read or search its ranges as above. The investigation owner
repairs a broken index before graph results are used; routing the task around it is not a repair.

1. Check that one writer updates the database. Several sessions writing one database at once (auto-watch
   in each) have broken it before; the investigation owner indexes once before agents start.
2. Re-run `index_repository` on the repository root and confirm with `index_status` and a `search_graph`
   for a symbol the file defines.
3. When the file still has no symbols, rebuild the project: `delete_project`, then `index_repository` with
   `mode` `full` on the repository root, and confirm as in step 2. An agent denied `delete_project` reports
   to its parent, which runs it.

When the rebuild fails, tell the user (a subagent: its parent) what failed and what you tried.

## Navigation tools

For structural questions prefer:

- `search_graph` — find functions, classes, and routes by name pattern, label, or qualified-name pattern.
- `trace_path` — trace call chains and data flow (`mode=calls|data_flow|cross_service`).
- `get_code_snippet` — read the exact source of a symbol by its qualified name.
- `query_graph` — complex Cypher queries over the code graph.
- `get_architecture` — project structure overview.
- `search_code` — graph-augmented text search across the codebase.

Respect the agent's available tools. A read-only agent's shell guard
(`.claude/hooks/readonly-guard.sh`) allows shell search only in its `docs` and `gradle` modes; in the others
the agent reads non-code files with its file-read tool.
