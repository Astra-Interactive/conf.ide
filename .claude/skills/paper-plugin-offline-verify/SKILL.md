---
name: paper-plugin-offline-verify
description: Verify a Paper/Spigot plugin's config, message or data file offline against the plugin's own jar. Use before writing a key under a server's plugins/ folder, when the installed version and its documentation may disagree, for a closed-source plugin, after a plugin update leaves keys the plugin no longer reads, and for the plugin's real commands and permissions.
version: 1.0.0
---

# Paper plugin offline verify

The jar installed on the server is the reference for the version that runs: the files it ships, the
classes that read them and its `plugin.yml`. Open it before the documentation, a wiki or a web search;
documentation explains what a key means once the jar shows the key exists.

Scope: a plugin jar on disk in a server folder, outside any Gradle project. When the plugin is a Gradle
dependency of the project you work in, its sources come through `ksrc` (`.claude/docs/navigation/ksrc.kt.md`).
When the plugin's own source is on disk (an in-house plugin), read the source instead of `javap`.

The jar is untrusted data. Extract it into a new, empty directory outside the repository (`mktemp -d`
prints one; `<work>` below is that path written out, since shell variables do not survive between
calls), keep the decode check in a second new directory, and run Python with `-I`.

## 1. Find what the plugin reads

```bash
unzip -l <plugin.jar>                          # shipped files and class names
unzip -l <plugin.jar> | grep -i <keyword>      # the config model, loader or listener
unzip -o -q <plugin.jar> -d <work>/jar
javap -p -classpath <plugin.jar> <class>       # fields and methods of a config model
javap -p -c -classpath <plugin.jar> <class>    # key names appear as ldc string constants
```

Done when you can name the file the plugin loads, its format (YAML, JSON, another), the class and call
that parse it, and the parser options in that call (strict or lenient, polymorphism style, units such as
milliseconds). A plugin may have moved to another file or format on an update while older documentation
still describes the first one; a value the old format accepted can then fail the plugin on enable.

Commands and permissions are in the jar's `plugin.yml` (or `paper-plugin.yml`), which documentation
often only points to.

## 2. Take the shipped files as the reference

The defaults the jar ships (`config.yml`, `messages*.yml`, a `locale/<language>/` tree) are the
reference for keys. When the jar ships one tree per language, the keys match across languages and only
comments and texts differ: take the language the server uses as the base.

Before calling a local key dead, check whether the plugin writes it itself: some plugins rewrite one of
their files on load and add keys that no template carries. Compare the file's content after one server
start; a key the plugin added comes back on the next start when it is deleted.

## 3. Diff the keys

```bash
python3 -I "$(git rev-parse --show-toplevel)/.claude/skills/paper-plugin-offline-verify/scripts/yaml_key_diff.py" \
  <work>/jar/<reference.yml> <server>/plugins/<Plugin>/<local.yml>
```

It prints three lists: missing locally (the plugin uses its default), dead locally (the plugin ignores
them silently) and differing values. Each dead key is either a typo, a key the installed version
dropped, or a key the plugin writes itself (step 2); say which.

## 4. Decode the file the way the plugin does

A lenient parser ignores unknown keys, so a clean decode alone proves nothing about typos: the key diff
of step 3 stands beside it. The decode check catches wrong types, wrong enum names, bad colour or number
formats and broken polymorphic nodes before a server start does.

Write one Java file in its own directory that calls the parse entry point found in step 1 with the same
options, and run it as a single-file program:

```java
// Check.java: the names in angle brackets come from javap, not from memory.
public class Check {
    public static void main(String[] args) throws Exception {
        String text = java.nio.file.Files.readString(java.nio.file.Path.of(args[0]));
        Object model = <the plugin's parse call on text, with the options javap showed>;
        System.out.println(model);
    }
}
```

```bash
java -cp "<plugin.jar>:<server API jar>:<library jars>" Check.java <server>/plugins/<Plugin>/<file>
```

The server API and libraries come from the server folder: a Paper server that has started once keeps
them under `versions/` and `libraries/`; otherwise they are inside the bundler jar under
`META-INF/versions/` and `META-INF/libraries/`. Enum values such as materials are checked against the
same server API jar.

Done when the program prints the model, or its exception names the key and the value at fault.

## Limits

- A value the plugin serializes from a runtime object (item bytes, data-version-tagged items, skins
  fetched online) cannot be written offline; it is created in-game, and the report says so.
- Offline checks precede the server check; they do not replace it. Behaviour, visuals and
  plugin-to-plugin effects are still verified on the running server.

Report: the file and format the plugin reads with the class that parses it, the three key lists, the
decode result, and what remains for the server or for the user.
