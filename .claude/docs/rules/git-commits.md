## Git commits

A task that changes files ends with a commit, without being asked, unless the user said otherwise: the user's
answers to the `new-feature` skill's questions, or an explicit "do not commit". Commits are made by the
`git-commits` skill (`.claude/skills/git-commits/SKILL.md`).

The main thread never runs `git commit`; a hook enforces this. It gives a completed, validated batch of logical
changes to `pr-creator`, and the prompt says `no pull request` unless the user asked for one.

* Run `git status` before the first edit, so you know which files already carry the user's work.
* A secret in the diff means nothing is committed (`secrets.md`, When a secret appears anyway). The other cases
  where nothing is committed (the build or the tests the change touches fail, a file carried the user's work
  before the task) are in the `git-commits` skill, When to commit.
* When the task's files stay uncommitted for one of these reasons, write the reason into the
  `no-commit` marker before the final message, or the Stop hook keeps the turn open:
  `echo "<reason>" > "$("$(git rev-parse --show-toplevel)/.claude/hooks/scratch.sh")/no-commit"`.
* The final message lists the task's commits, `<hash> <title>` one per line, and every file left
  uncommitted with the reason.

**Before the final message: commit, then list the commits.**
