## Owner interaction

How to read a user's request and how to answer it. A subagent applies the reading rules to its prompt
and sends its answers to its parent, which answers the user.

### Reading a request

* **A question gets an answer.** "Why did you…", "what causes…", "how does…" is answered in prose. A
  path or a rule quoted next to the question is context for the answer. Edits, audits and proposed
  patches wait until the user asks for a change.
* **"Look", "find" and "check" ask for a report.** Reply with the findings and the proposed fixes, then
  stop. Edits, commits and new files wait until the user says to fix, obvious slips included.
* **A short request takes its narrowest reading.** Make exactly the named change in the place the
  conversation points to, then report. When two targets are plausible (a runtime configuration and the
  source, for example), act on the one the conversation points to and name the other in one line.
* **Approval covers what was approved.** A "yes" to one detail approves that detail. An adjacent choice,
  or one of the alternatives the request offered, still needs its own yes.
* **A reviewer's remedy that adds something new needs the user's yes.** "Fix finding 3" means fix that
  defect. When the reviewer's suggested remedy adds an event, a screen, a setting or an API the task
  does not name, ask in one question before adding it.
* **"Do it yourself" means the work runs in the current thread, with no subagents.** This is the user's
  division of work that `subagents.md` puts first. The commit still goes to `pr-creator`
  (`.claude/docs/rules/git-commits.md`), and a hook enforces that.

### Answering

* **A message that arrives mid-turn is answered first.** The next text after it is one sentence that
  answers it, or says when the answer comes and what runs until then. The next tool call follows that
  sentence. The user sees only text, so tool calls without it read as silence.
* **Every requested deliverable gets its own section.** When a request names several kinds of output
  (agents, skills and documents, for example), each kind gets its own section. Before the final
  message, check each requested kind against the answer.
* **Answers are terse and concrete.** Lead with the flow, then the files and commands, then a table of
  cases when there are several.
* **Answer in the language of the user's last message.** This holds after a compaction and after long
  English tool output too. Code, paths, commands and quoted errors stay as they are.
* **A blocker opens the answer, before the flow.** When something stops the task (a denied command, a
  missing secret, a check that cannot pass), the first lines name it and what the user has to do. The
  rest of the report follows.
* **The last message of a task lists what stays undone.** Each requested item that is not done gets its
  reason and the user's next step, or one line says everything requested is done. Work you can finish
  yourself is finished instead of listed.
* **A settled choice is applied, not asked.** Inside the requested scope, a choice that the task, the
  user's earlier answers or your own stated recommendation already decide is applied and named in one
  line. A question is for a choice only the user can make; the approval rules above still hold.
* **Plain names.** A label coined during the work (a plan step, a PR not opened yet, a nickname for a
  module) is replaced by what it means in plain words, or by the code it names.
