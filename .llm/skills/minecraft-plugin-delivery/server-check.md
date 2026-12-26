# Server check

Compilation and lint prove nothing about a Minecraft plugin at runtime: a command can fail to register
without a log line, and a jar can fail to load on one platform only. This check starts a throwaway
server per platform, loads the jar and drives it over RCON. It is used by `SKILL.md` for an in-house
plugin and by `paper-plugin-porter` for a ported jar.

Inputs: one jar per platform the repository builds (Paper, Spigot, Fabric, Forge, NeoForge), the
Minecraft and loader version each targets (from the build), and the runtime jars each platform needs
beside it (a language-runtime mod when the jar leaves its runtime out, a plugin it hard-depends on).

## 1. Start every platform at once

One container per platform, all started together so the check costs one startup, each with its own
`--name` and data directory under the working directory, no published port. Use the repository's
compose file or script when it has one; otherwise a server image such as `itzg/minecraft-server`,
with the platform, the Minecraft and loader versions and RCON set through the variables its README
documents (read it once; no value from memory).

The jar goes into `plugins/` (Paper, Spigot) or `mods/` (mod loaders) of that data directory before
the start. RCON is called inside the container with `docker exec <name> <the image's RCON client>
<command>`, so the password never leaves it. The server is ready at its startup-complete line in
`docker logs`.

## 2. Read the startup log

Quote the plugin's enable line. Each of these is a failure, named with its line:
`Could not load`, `Error occurred while enabling`, `Failed to complete lifecycle event`,
`NoSuchMethodError`, `NoClassDefFoundError`, `ClassNotFoundException`, `UnsupportedClassVersionError`,
`ResolutionException`. On mod loaders the plugin's own logger may not reach `latest.log`, so the
command replies of step 3 are the evidence there.

## 3. Probe the commands

- Before every RCON call, `docker inspect -f '{{.State.Running}}' <name>` prints `true`; a stopped
  container answers nothing and every command looks absent.
- First send a command that does not exist and keep its reply. A command counts as registered only
  when its reply differs from that one.
- The command tree is shown by `minecraft:help <command>` on Paper and `help <command>` on Forge and
  NeoForge. An empty reply there is not absence: a command without arguments prints nothing, so run the
  command itself.
- Run every command the plugin registers, or at least one per feature, and quote each reply. A
  player-only command run from the console is swallowed without a reply; check its presence in the
  tree and name its behaviour as left for an in-game check.

## 4. Drive the lifecycle

Enable is the start of step 1. Then run the plugin's reload command and repeat step 3. Disable comes
last, through a server stop (or the platform's plugin manager, followed by step 3 to show its commands
are gone); the evidence is the plugin's disable line in the log with no exception after it.

A feature behind a config toggle goes through: enabled at start, disabled at start, enable then
reload, disable then reload, re-enable then reload. After each, its commands are present when enabled
and absent when disabled.

Failures seen only here, with their usual cause:

- commands missing with no log line: the command registrar is built after the platform's
  command-registration event (created lazily inside the enable path);
- `ClassNotFoundException` for the language runtime: its runtime mod is missing from `mods/`;
- a split-package `ResolutionException`: a shaded library is not relocated;
- `NoSuchMethodError` on one loader only: a module shared between loaders was compiled against
  another Minecraft version than that loader runs.

## 5. Clean up and report

`docker rm -f` every container started here, and remove its data directory. Per platform report: image
and versions, the enable line, each command with its reply quoted, the lifecycle results, and what is
left for an in-game check (player-only behaviour, visuals).
