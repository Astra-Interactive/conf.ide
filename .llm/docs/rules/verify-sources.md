## Verify sources

A statement about code, an API, a file, a number or a behaviour is a fact only when it was read in its
source or observed in a run. One invented fact makes the reader distrust the whole answer or document.

### Read before stating

* **The source is the code, the specification, the dependency's sources or a recorded response.** Read
  it before writing a file name, a field, an endpoint, an error value, a limit or a mechanism. A name that
  suggests a behaviour is not that behaviour.
* **Fill only the values you saw.** A mapping, an enumeration or an example lists the values found in
  the specification or a real response. The others stay unknown, written as unknown.
* **What is missing is said plainly.** When the source has no such field or signal, write that it has
  none. A needed behaviour the source does not provide is presented as a heuristic or an open question.
* **What could not be read is named.** When the source is out of reach (a device on another network, a
  file that is not in the repository), say which source is missing and ask the user for it.

A claim that a check passed follows the `definition-of-done` skill. A failure explained by a guess is
not a cause: `no-workarounds.md`, What to do instead.

### When evidence contradicts an instruction

* **Name the conflict.** When something you read or ran contradicts the instruction, state both and ask
  the user (a subagent: its parent) before acting on the contested part. Continue the work that does not
  depend on it.
* **Another implementation is not the specification.** Before aligning one platform or client with
  another, read the specification. When it is not in reach, ask the user for it, finish what does not
  depend on it, and describe the contested direction. The other implementation may have drifted from
  the specification too.
