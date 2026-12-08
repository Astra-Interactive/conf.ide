---
name: new-feature
description: Set up a new feature in a git repository. Use it before the first edit whenever the user asks to add, build or implement a feature, or types /new-feature. Asks where to work (current branch, new branch or worktree), which branch to start from, whether to commit and whether to open a pull request; sets up the branch or worktree and hands the commits and the pull request to the pr-creator agent.
version: 1.0.0
---

# New feature

Where a feature lives and who sees it (a branch, a worktree, commits, a pull request) is the user's decision.
This skill asks at most once, before the first edit, and follows the answers to the end of the task. For this task the
answers replace the defaults of `.claude/docs/rules/git-commits.md` and the `git-commits` skill (commit without
being asked, stay on the current branch, never push, never open a pull request); the skill's message format still
holds.

## 1. Read the repository

Read the state before asking, so the options name real branches:

```bash
git status --short --branch
git symbolic-ref --short refs/remotes/origin/HEAD   # the default branch: origin/main, origin/master or another
git branch --all --format='%(refname:short)'        # the prefix convention: feat/, fix/
git worktree list
```

When `origin/HEAD` is not set, `git remote show origin` names the HEAD branch; when neither names it, ask the
user. The default branch differs between repositories, so `<default>` below is always the name read here or the
user's answer. Uncommitted files are the user's work: they decide which answer to the first question is
recommended.

## 2. Ask

Ask in one `AskUserQuestion` call, so the user answers once. A default the consumer's `AGENTS.project.md`
sets for a question counts as its answer, and the user's message overrides it ("в отдельной ветке от
develop" answers 1 and 2, "без коммитов" answers 3 and 4). Ask only the questions both leave open, and skip
the call when none is left.

| Header | Question | Options |
|---|---|---|
| Where | Where should I build the feature? | New branch · Worktree · Current branch `<name>` |
| Base | Which branch should the new branch or worktree start from? Ignored for the current branch. | `origin/<default>` · `<current branch>` |
| Commits | Should I commit the work? | Yes, one commit per logical change · No, leave it uncommitted |
| Pull request | Should I open a pull request? | No · Yes, push the branch and open one |

The recommended option goes first, marked "(Recommended)":

- "New branch" on a clean tree, "Worktree" when there are uncommitted files, with the reason in the option's
  description: `git switch` carries those files to the new branch, a worktree leaves them where they are.
- `origin/<default>`: a feature starts from what is merged, fetched now, not from a local branch that may be behind
  or carry unrelated commits. The second option is the current branch as it is locally, for a feature built on
  another feature or on commits not pushed yet.
- "Yes" for commits. The pull request has no recommendation.
- A pull request needs commits and a branch an agent may push: not a protected one, and not one that is on the
  remote but is not the user's (both by the `git-commits` skill, Where commits go). When the answers ask for a
  pull request without commits, name the conflict and ask that question again. When they ask for one from the
  current branch while it is protected, or is on the remote and not the user's, name the conflict and ask the
  Where question again.
- A base the user names is checked before the setup: `git ls-remote --exit-code --heads origin <name>` for a
  remote branch, `git rev-parse --verify --quiet <name>` for a local one. When neither finds it, say so and ask
  the Base question again.

## 3. Set up

Name the branch after the feature in kebab-case, with the prefix the repository's branches already use (`feat/`,
`feature/`); `feat/` when there is none. Say the name in your next message instead of asking for it.

New branch:

```bash
git fetch origin <default>
git switch --no-track -c feat/<name> origin/<default>
```

Worktree:

```bash
git fetch origin <default>
git worktree add --no-track -b feat/<name> .claude/worktrees/<name> origin/<default>
```

When the main checkout, the first path `git worktree list` prints, is linked to the shared rules (its `AGENTS.md`
links to an absolute path in a checkout that holds `scripts/link-consumer.sh`), give the worktree the same links while the
session can still write outside it:

```bash
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
conf=$(dirname "$(readlink "$main/AGENTS.md")")
case "$conf" in
    /*) if [ -f "$conf/scripts/link-consumer.sh" ]; then bash "$conf/scripts/link-consumer.sh" .claude/worktrees/<name>; fi ;;
esac
```

The script makes the links the main checkout has and exits 0 only when every one of them resolves. Any other exit
stops the setup: tell the user which links it names. In the worktree, `git status` lists what the links replaced
(a deleted or retyped tracked file, an untracked link), as it does in the main checkout; those entries belong to
the links, stay out of the feature's commits, and are named so in the prompt to `pr-creator`.

Then call `EnterWorktree` with `path: .claude/worktrees/<name>`, so the files, tools and rules of the session come
from the worktree. When `git check-ignore -q .claude/worktrees/<name>` fails, add `.claude/worktrees/` to the file
`git rev-parse --git-path info/exclude` prints: it is local to the clone, unlike `.gitignore`, so the main tree
stops listing the worktree as untracked. The worktree stays after the task; the user removes it.

A worktree holds only tracked files, so a git-ignored file that the build reads and an IDE writes on its own
(Android's `local.properties`) is missing there. Find such files among the ignored files of the main checkout;
build output, caches, `.claude/worktrees/` and the paths the link step made stay behind:

```bash
git -C <main checkout> ls-files --others --ignored --exclude-standard --directory
```

Copy each one to the same path in the worktree and name the copied paths in your next message, never their
contents. When the build needs such a file and the main checkout has none, tell the user which one is missing.

`--no-track` keeps the base from becoming the branch's upstream; the branch gets its own at the first push. A local
base (`<current branch>`) skips the fetch and takes the place of `origin/<default>` in the command.

The current branch needs no setup.

## 4. Build

The feature follows the project rules like any other task. With commits, commit by the `git-commits` skill: one
commit per logical change, made by `pr-creator` for each completed, validated batch. Serialize Git ownership
as required by `subagents.md`; a batch does not need to wait for unrelated work. Without commits, commit nothing, and
record the answer for the Stop hook right away, before the first edit:

```bash
echo "new-feature: user chose not to commit" > "$("$(git rev-parse --show-toplevel)/.claude/hooks/scratch.sh")/no-commit"
```

The final message then says the work is uncommitted and in which directory and branch it is.

When the branch has to be brought up to date with its base (the base moved and the work conflicts with it, or the
user asks), ask the user each time whether to merge the base in or rebase onto it, and do what they pick.

## 5. Pull request

When the user said yes and the work is ready for review, ask `pr-creator` to open the pull request by the
`pull-request` skill. This may accompany the final commit batch or follow earlier batches; only a pushing
agent may push. Its base is the branch the feature started from;
the default branch when the work stayed on the current branch.
