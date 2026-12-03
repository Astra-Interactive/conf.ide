## Git commits

A task that changes files ends with a commit, without being asked, unless the user said otherwise: the user's
answers to the `new-feature` skill's questions, or an explicit "do not commit". Commits are made by the
`git-commits` skill (`.claude/skills/git-commits/SKILL.md`).

The main thread never runs `git commit`; a hook enforces this. It gives a completed, validated batch of logical
changes to `pr-creator`, and the prompt says `no pull request` unless the user asked for one.
