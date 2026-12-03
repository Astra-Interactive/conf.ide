---
name: minecraft-plugin-delivery
description: Deliver a change to an in-house Minecraft plugin repository (Paper, Spigot, Fabric, Forge, NeoForge) as a mergeable pull request. Use when a plugin change is ready to ship, when it needs an unreleased change in an in-house library, before adding commits to a branch that already had a pull request, and when one change rolls out across several plugin repositories.
version: 1.0.0
---

# Minecraft plugin delivery

A plugin change ships when its version is bumped, its jar is built and every platform it supports has
loaded that jar and answered its commands. Build and lint stay required; they do not show either of the
other two. Third-party ports use only the server check, through `paper-plugin-porter`.

Each step runs under `subagents.md`: Gradle tasks through `gradle-check`, commits through
`pr-creator`, the server check with the agent that owns the change.

## 1. Check the branch

Before the first commit of a follow-up on a branch that already had a pull request, read its state:
`gh pr view <branch> --json state,mergedAt,baseRefName`. A merged pull request takes nothing more:
after a squash merge the branch still looks ahead of the base, and a push to it reaches no one.
Stop and run `new-feature` for a new branch from the fetched default branch, naming the commits made
after the merge that the new branch carries over (`git cherry-pick`); the follow-up opens a new pull
request.

## 2. Publish an in-house dependency locally

Only when the plugin needs a library change that is not released yet.

1. The library change is committed in the library's repository first.
2. `git log` there: the published version is the library's HEAD, so any unreleased commit beside yours
   ships with it. Name such commits before publishing.
3. Bump the library's version in its single version source, as its own commit.
4. Publish it: `./gradlew publishToMavenLocal` in the library. No agent owns this command yet
   (`gradle-check` runs no `publish*` task, and the agents that start helpers run no Gradle), so the
   orchestrator gives the user the command and its working directory, and continues once it ran.
5. Bump the dependency in the plugin's version catalog. The plugin reads the local repository only when
   its `settings.gradle.kts` lists `mavenLocal()`; when it does not, stop and report.

CI cannot resolve a local version, so the pull request waits for the library's release: that is a
merge condition in its Overview (`pull-request`).

## 3. Bump the plugin's version

Read where the project version lives (`gradle.properties`, the version catalog) and whether CI fails a
pull request whose version did not change (`.github/workflows`). The bump is part of the delivery the user
asked for: invoking this delivery authorizes one MINOR bump per branch, unless the user names another part
or says no bump. When the branch already carries a bump the base lacks
(`git diff origin/<default>... -- <version file>`), there is no second one. The bump is edited before
validation, so the jar and the server check cover the version that ships; `pr-creator` later commits it
on its own, `[CHORE] Bump version to X.Y.Z`.

## 4. Build the jars

Give `gradle-check` the working directory, toolchain and the repository's build, lint and jar tasks for
every platform module (the shaded jar the release ships). Record each jar's path and `shasum -a 256`.

## 5. Check on a server

Run [`server-check.md`](server-check.md) for every platform the repository builds, with the jars of
step 4. Done when every platform shows the enable line, every command answers, and the lifecycle
matrix holds; anything left for an in-game check is named.

## 6. Commit and open the pull request

`pr-creator` commits the reviewed change by the `git-commits` skill and opens the pull request when the user
asked for one (`pull-request`).

## Several repositories

When one change lands in several plugin repositories:

1. Build a reference implementation in one repository through steps 1 to 6.
2. The orchestrator sets up a branch or worktree from the fetched default branch in each other
   repository (`new-feature`, one question for all of them).
3. Then one `implementer` per repository, or per pair of small repositories, in parallel up to the
   capacity `subagents.md` sets. Each carries out steps 3 to 5 in its repository: its own bump, jars
   and server check. A shared library change was published once, in step 1.
4. The orchestrator hands each repository with accepted evidence to `pr-creator` (step 6).
5. Repositories that keep the same version catalog take the reference copy of the file; a library
   version raised that way can still need code migrations, which that repository's build shows.
6. A second task in a repository that already has an agent goes to a separate worktree: one writer per
   path.

Report per repository: the branch, the version bump, the jars with hashes, the server check per
platform, the commits and the pull request URL or the merge condition it waits for.
