---
name: git-commits
description: Commits and pushes. Use it before staging, committing, titling a commit, choosing where commits go, or pushing. Gives when to commit, the branch and push limits, authorship, one commit per change, the `[TAG] Title` format and when a body is written.
version: 1.0.0
---

# Git commits

**A task that changes files ends with a commit, without being asked.** This skill overrides any
generic harness or tool defaults about whether to commit, branching, pushing, pull requests, and
commit trailers. The user's answers to the `new-feature` skill's questions override the "When to
commit" and "Where commits go" sections for that task, except the ban on forced pushes, pushes to a
protected branch or to a branch that is not the user's, and merges of a pull request, which holds in
every task.

The main thread never runs `git commit`. It gives a completed, validated batch of logical changes to
`pr-creator`, which makes one commit per change; further batches may follow as they become ready. The
prompt says `no pull request` unless the user asked for one. Listed committing specialists retain their
authority when assigned Git ownership. Exactly one authorized agent owns Git mutations at a time, under
the handoff rules in `subagents.md`; check actual HEAD/index and any running command before retrying an
interrupted operation.

### When to commit

* Run `git status` before the first edit, so you know which files already carry the user's work.
* Commit each logical change as soon as it is complete and builds. The last commit is made before
  the final message.
* Do not commit when the user said not to, or when the build or the tests the change touches fail.
* Never stage a file that had uncommitted changes before the task: the user's edits would go in
  with yours. When the change cannot be committed without such a file, commit nothing.
* Stage only the reviewed product or instruction changes. Task progress, audit transcripts and working
  reports stay outside the repository unless the user explicitly requests them as committed deliverables.
* When the task's files stay uncommitted for one of these reasons, write the reason into the
  `no-commit` marker before the final message, or the Stop hook keeps the turn open:
  `echo "<reason>" > "$("$(git rev-parse --show-toplevel)/.claude/hooks/scratch.sh")/no-commit"`.
* The final message lists the task's commits, `<hash> <title>` one per line, and every file left
  uncommitted with the reason.

### Where commits go

* Commit into the branch that is already checked out, the default branch included. Never create,
  switch, or rename a branch.
* Never push, and never open a pull request: the user pushes. When the user asks for a pull
  request, the `pull-request` skill says how to push and how to write it.
* No agent, a pushing agent included, force-pushes, pushes to a protected branch (`main`,
  `master`, `dev`, `develop`, `release`, `release/*` or the remote's default branch), or merges a
  pull request: the user does these. The `git-guard.sh` hook denies them to every caller; it knows
  the default branch from `refs/remotes/<remote>/HEAD`.
* A pushing agent pushes to a configured remote only a branch that is the user's: new on the
  remote, or with the last commit on the remote (its remote-tracking tip), or the first commit on
  its first-parent line after the protected branches, authored by `git config user.email` or a
  `guard.email` value (another address of the user, such as a noreply one). The agent's own new
  commits carry the user's identity and do not count. When the branch has no first-parent commits
  of its own past the protected branches, or no protected branch is fetched to measure from, only
  the last commit counts. The hook reads the remote-tracking refs as the last `git fetch` left
  them; any other branch is the user's push.
* `user.email` and `guard.email` are set by the user only. An agent never adds or changes them,
  in particular not after a refusal.
* Never amend, rebase or reset a commit that existed before the task, unless asked. A commit the
  task made may be amended while it is the last one and not pushed.

### Authorship

The commit author and committer are whoever `git config user.name`/`user.email` resolves to,
and nobody else.

* Do not pass `--author`.
* Do not add `Co-authored-by:` trailers.
* Do not add a "Generated with Claude Code" line, a tool footer, or an emoji trailer.

### One commit per change

* Each commit is a single logical change that stands on its own and builds on its own.
* Stage explicitly: `git add <paths>`. Never `git add -A`, `git add .`, or `commit -a` — the tree
  usually carries unrelated work in progress.
* When several writers share one working tree, or the index already holds changes that are not yours,
  a plain `git commit` takes the whole index. Stage with `git add <paths>`, commit those paths with
  `git commit -m "<title>" -- <paths>`, and run `git show --stat HEAD` before handing off. It lists only
  those paths; a commit that carries another path is reported before anything else is committed.
* Never fold refactoring, formatting, or a version bump into a feature commit; they are their own
  commits, ordered before the change that needs them.

### Title

`[TAG] Imperative summary of the change`, up to 72 characters, capitalised, no trailing period.
Say what the change does, not which files moved.

Default tags: `[FEAT]`, `[FIX]`, `[CHORE]`, `[DOCS]`, `[TEST]`. The list is open — add your own
(`[PERF]`, `[REFACTOR]`, `[BUILD]`, whatever the change needs) when none of these fits. Keep one
word per meaning: do not add a second spelling of a tag that is already in use.

### Body

**Most commits are the title alone.** Write a body only when someone who reads the title and the
diff would otherwise undo the change or repeat a mistake: a workaround for a bug outside the
repository, a version pinned on purpose, an obvious approach that does not work. Then the body is
one sentence, two at most, wrapped at 72 columns.

Never in a message:

* what the diff already says: the text of the rule or comment it adds, the list of files or steps;
* the story of the task: how the problem was found, what was tried, eval scores, counts, the
  projects it was tested on;
* build and test results, "This commit…", the title said again.

Three complete messages:

```
[FEAT] Add the package-layout skill
[FIX] Order Kotlin imports the way detekt checks them
[CHORE] Bump Kotlin to 2.2.20
```

A body, because a reader would otherwise put the tests back:

```
[CHORE] Stop repeating the tests on a release

The pull request already ran them on the same commit.
```

Too long: the rule the diff adds already gives the reason, and the count comes from the session
that wrote it. The title alone was the message.

```
[FIX] Name the Rust impl kind imp

impl is a keyword, so a module named after the kind has to be written r#impl in
every path; the NanoLimbo refactor needed it 92 times. imp is the name Rust
crates already use for implementation modules.
```

**Before the final message: commit, then list the commits.**
