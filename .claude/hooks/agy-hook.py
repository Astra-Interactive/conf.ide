#!/usr/bin/env python3
"""Antigravity lifecycle hook adapter for .claude/hooks/*.sh.

Bridges Antigravity's camelCase stdin / JSON stdout hook protocol (.agents/hooks.json)
to the existing Claude/Codex hook scripts under .claude/hooks/ so guard logic stays in
one place.

Usage:
    python3 ../.claude/hooks/agy-hook.py <session-start|pre-invocation|pre-tool-use|post-tool-use|stop>
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

HOOKS_DIR = Path(__file__).resolve().parent


def safe_id(value: str) -> str:
    return re.sub(r"[^A-Za-z0-9._-]", "_", value)


def scratch_dir(cwd: str) -> str | None:
    result = subprocess.run(
        ["bash", str(HOOKS_DIR / "scratch.sh"), cwd],
        capture_output=True,
        text=True,
        errors="replace",
    )
    if result.returncode != 0:
        return None
    path = result.stdout.strip()
    return path or None


def resolve_cwd(payload: dict) -> str:
    cwd = payload.get("cwd")
    if isinstance(cwd, str) and os.path.isdir(cwd):
        return cwd
    workspaces = payload.get("workspacePaths")
    if isinstance(workspaces, list):
        for candidate in workspaces:
            if isinstance(candidate, str) and os.path.isdir(candidate):
                return candidate
    return "."


def project_root(payload: dict, cwd: str) -> str:
    workspaces = payload.get("workspacePaths")
    if isinstance(workspaces, list) and workspaces and isinstance(workspaces[0], str):
        return workspaces[0]
    return cwd


def run_hook(script: str, hook_payload: dict, env_extra: dict[str, str] | None = None) -> tuple[int, str, str]:
    env = os.environ.copy()
    if env_extra:
        env.update(env_extra)
    result = subprocess.run(
        ["bash", str(HOOKS_DIR / script)],
        input=json.dumps(hook_payload),
        capture_output=True,
        text=True,
        errors="replace",
        env=env,
    )
    return result.returncode, result.stdout, result.stderr


def emit(data: dict) -> int:
    print(json.dumps(data, ensure_ascii=False))
    return 0


def handle_session_start(payload: dict, session_id: str, cwd: str) -> int:
    env_extra = {"CLAUDE_PROJECT_DIR": project_root(payload, cwd)}
    base = {"hook_event_name": "SessionStart", "session_id": session_id, "cwd": cwd}
    run_hook("generate.sh", base, env_extra)
    run_hook("dirty-baseline.sh", base, env_extra)
    run_hook("doc-gate.sh", base, env_extra)
    return emit({})


def handle_pre_invocation(payload: dict, session_id: str, cwd: str) -> int:
    scratch = scratch_dir(cwd)
    last_input = payload.get("lastUserInput")
    invocation_num = payload.get("invocationNum")

    if scratch and session_id and isinstance(last_input, str) and last_input:
        digest = hashlib.sha256(last_input.encode("utf-8", "replace")).hexdigest()
        marker = Path(scratch) / f"agy-last-prompt-{safe_id(session_id)}"
        previous = None
        if marker.exists():
            try:
                previous = marker.read_text(encoding="utf-8", errors="replace").strip()
            except OSError:
                previous = None
        # invocationNum is 0-indexed in Antigravity: 0 at turn start, 1+ after tool results.
        if invocation_num == 0 or previous != digest:
            try:
                marker.write_text(digest, encoding="utf-8")
            except OSError:
                pass
            prompt_payload = {
                "hook_event_name": "UserPromptSubmit",
                "session_id": session_id,
                "cwd": cwd,
                "prompt": last_input,
            }
            run_hook("turn-reset.sh", prompt_payload)
            run_hook("no-commit-marker.sh", prompt_payload)

    if scratch and session_id:
        note_path = Path(scratch) / f"agy-comment-note-{safe_id(session_id)}"
        if note_path.exists():
            try:
                note = note_path.read_text(encoding="utf-8", errors="replace").strip()
                note_path.unlink(missing_ok=True)
            except OSError:
                note = ""
            if note:
                return emit({"injectSteps": [{"systemMessage": {"systemMessage": note}}]})

    return emit({})


def is_subagent(payload: dict) -> bool:
    if payload.get("parentConversationId"):
        return True
    transcript_path = payload.get("transcriptPath")
    if not isinstance(transcript_path, str) or not transcript_path:
        return False
    try:
        with open(transcript_path, encoding="utf-8", errors="replace") as handle:
            first_line = handle.readline()
    except OSError:
        return False
    if not first_line:
        return False
    try:
        entry = json.loads(first_line)
    except ValueError:
        return False
    return isinstance(entry, dict) and entry.get("source") == "SYSTEM" and entry.get("type") == "SYSTEM_MESSAGE"


def caller_agent_type(payload: dict, subagent: bool) -> str | None:
    # Main thread: leave agent_type unset so git-guard blocks main-thread commits/pushes.
    if not subagent:
        return None
    agent_name = payload.get("agentName")
    if isinstance(agent_name, str) and agent_name:
        return agent_name
    # Antigravity subagent hooks may omit agentName; fall back to pr-creator so hard git safety
    # bans still run without falsely blocking subagent commits.
    return "pr-creator"


def handle_pre_tool_use(payload: dict, session_id: str, cwd: str) -> int:
    tool_call = payload.get("toolCall")
    if not isinstance(tool_call, dict):
        return emit({"decision": "allow"})
    name = tool_call.get("name")
    args = tool_call.get("args")
    if not isinstance(name, str) or not isinstance(args, dict):
        return emit({"decision": "allow"})

    env_extra = {"CLAUDE_PROJECT_DIR": project_root(payload, cwd)}
    subagent = is_subagent(payload)
    agent_name = payload.get("agentName") if isinstance(payload.get("agentName"), str) else ""

    if name == "ask_question":
        run_hook(
            "asked-marker.sh",
            {
                "hook_event_name": "PreToolUse",
                "tool_name": "AskUserQuestion",
                "session_id": session_id,
                "cwd": cwd,
                "tool_input": args,
            },
            env_extra,
        )
        return emit({"decision": "allow"})

    if name == "invoke_subagent":
        if not (subagent and agent_name):
            return emit({"decision": "allow"})
        subagent_type = args.get("TypeName")
        model = args.get("Model")
        tool_input: dict = {}
        if isinstance(subagent_type, str):
            tool_input["subagent_type"] = subagent_type
        if isinstance(model, str) and model and model != "inherit":
            tool_input["model"] = model
        code, _, stderr = run_hook(
            "worker-guard.sh",
            {
                "hook_event_name": "PreToolUse",
                "tool_name": "Agent",
                "agent_type": agent_name,
                "session_id": session_id,
                "cwd": cwd,
                "tool_input": tool_input,
            },
            env_extra,
        )
        if code == 2:
            return emit({"decision": "deny", "reason": stderr.strip() or "Blocked by worker-guard.sh"})
        return emit({"decision": "allow"})

    if name == "run_command":
        command = args.get("CommandLine")
        if not isinstance(command, str) or not command:
            return emit({"decision": "allow"})
        bash_payload: dict = {
            "hook_event_name": "PreToolUse",
            "tool_name": "Bash",
            "session_id": session_id,
            "cwd": cwd,
            "tool_input": {"command": command},
        }
        git_agent = caller_agent_type(payload, subagent)
        if git_agent:
            bash_payload["agent_type"] = git_agent

        for script in ("capture-guard.sh", "git-guard.sh"):
            code, _, stderr = run_hook(script, bash_payload, env_extra)
            if code == 2:
                reason = stderr.strip() or f"Blocked by {script}"
                return emit({"decision": "deny", "reason": reason})

        if subagent and agent_name:
            worker_payload = {**bash_payload, "agent_type": agent_name}
            code, _, stderr = run_hook("worker-guard.sh", worker_payload, env_extra)
            if code == 2:
                return emit({"decision": "deny", "reason": stderr.strip() or "Blocked by worker-guard.sh"})

        return emit({"decision": "allow"})

    if name == "write_file":
        path = args.get("Path")
        if not isinstance(path, str) or not path:
            return emit({"decision": "allow"})
        code, _, stderr = run_hook(
            "doc-gate.sh",
            {
                "hook_event_name": "PreToolUse",
                "tool_name": "Write",
                "session_id": session_id,
                "cwd": cwd,
                "tool_input": {"file_path": path},
            },
            env_extra,
        )
        if code == 2:
            reason = stderr.strip() or "Blocked by doc-gate.sh"
            return emit({"decision": "deny", "reason": reason})
        return emit({"decision": "allow"})

    return emit({"decision": "allow"})


def build_comment_payload(name: str, args: dict, session_id: str, cwd: str) -> dict | None:
    path = args.get("Path")
    if not isinstance(path, str) or not path:
        return None
    if name == "write_file":
        content = args.get("Content")
        if not isinstance(content, str):
            return None
        return {
            "hook_event_name": "PostToolUse",
            "tool_name": "Write",
            "session_id": session_id,
            "cwd": cwd,
            "tool_input": {"file_path": path, "content": content},
        }
    if name == "edit_file":
        edits = args.get("Edits")
        if isinstance(edits, list):
            mapped = [
                {"new_string": item.get("Replacement", "")}
                for item in edits
                if isinstance(item, dict) and isinstance(item.get("Replacement"), str)
            ]
            return {
                "hook_event_name": "PostToolUse",
                "tool_name": "MultiEdit",
                "session_id": session_id,
                "cwd": cwd,
                "tool_input": {"file_path": path, "edits": mapped},
            }
        replacement = args.get("Replacement")
        if isinstance(replacement, str):
            return {
                "hook_event_name": "PostToolUse",
                "tool_name": "Edit",
                "session_id": session_id,
                "cwd": cwd,
                "tool_input": {"file_path": path, "new_string": replacement},
            }
    return None


def handle_post_tool_use(payload: dict, session_id: str, cwd: str) -> int:
    tool_call = payload.get("toolCall")
    if not isinstance(tool_call, dict):
        return emit({})
    name = tool_call.get("name")
    args = tool_call.get("args")
    if not isinstance(name, str) or not isinstance(args, dict):
        return emit({})

    env_extra = {"CLAUDE_PROJECT_DIR": project_root(payload, cwd)}

    if name == "read_file":
        path = args.get("Path")
        if isinstance(path, str) and path:
            run_hook(
                "doc-gate.sh",
                {
                    "hook_event_name": "PostToolUse",
                    "tool_name": "Read",
                    "session_id": session_id,
                    "cwd": cwd,
                    "tool_input": {"file_path": path},
                },
                env_extra,
            )
        return emit({})

    if name in ("write_file", "edit_file"):
        comment_payload = build_comment_payload(name, args, session_id, cwd)
        if comment_payload is not None:
            _, stdout, _ = run_hook("comment-guard.sh", comment_payload, env_extra)
            if stdout.strip():
                try:
                    parsed = json.loads(stdout)
                    context = parsed.get("hookSpecificOutput", {}).get("additionalContext")
                except (ValueError, AttributeError):
                    context = None
                if isinstance(context, str) and context:
                    scratch = scratch_dir(cwd)
                    if scratch and session_id:
                        note_path = Path(scratch) / f"agy-comment-note-{safe_id(session_id)}"
                        try:
                            with note_path.open("a", encoding="utf-8") as handle:
                                handle.write(context + "\n")
                        except OSError:
                            pass
        return emit({})

    return emit({})


def last_assistant_message(transcript_path: str | None) -> str | None:
    if not isinstance(transcript_path, str) or not transcript_path:
        return None
    base = Path(transcript_path)
    candidates = [base.with_name("transcript_full.jsonl"), base]
    for path in candidates:
        if not path.is_file():
            continue
        try:
            lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            continue
        for line in reversed(lines):
            try:
                entry = json.loads(line)
            except ValueError:
                continue
            if not isinstance(entry, dict):
                continue
            if entry.get("type") == "USER_INPUT":
                break
            if entry.get("type") == "PLANNER_RESPONSE" and isinstance(entry.get("content"), str):
                return entry["content"]
    return None


def handle_stop(payload: dict, session_id: str, cwd: str) -> int:
    # Subagents return uncommitted edits to the orchestrator; mirror stop-guard.sh's agent_id exemption.
    if is_subagent(payload):
        return emit({})
    reason = payload.get("terminationReason")
    if isinstance(reason, str) and reason and reason != "NO_TOOL_CALL":
        return emit({})
    if payload.get("continuationActive") is True:
        return emit({})

    final_output = payload.get("finalModelOutput")
    if isinstance(final_output, str) and final_output:
        message: str | None = final_output
    else:
        message = last_assistant_message(payload.get("transcriptPath"))

    stop_payload: dict = {
        "hook_event_name": "Stop",
        "session_id": session_id,
        "cwd": cwd,
    }
    if message is not None:
        stop_payload["last_assistant_message"] = message

    code, _, stderr = run_hook("stop-guard.sh", stop_payload)
    if code == 2:
        return emit({"decision": "continue", "reason": stderr.strip() or "Uncommitted files from this task."})
    return emit({})


def main() -> int:
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    try:
        raw = sys.stdin.read()
        payload = json.loads(raw) if raw.strip() else {}
    except ValueError:
        payload = {}
    if not isinstance(payload, dict):
        payload = {}

    session_id = payload.get("conversationId")
    if not isinstance(session_id, str):
        session_id = ""
    cwd = resolve_cwd(payload)

    handlers = {
        "session-start": handle_session_start,
        "pre-invocation": handle_pre_invocation,
        "pre-tool-use": handle_pre_tool_use,
        "post-tool-use": handle_post_tool_use,
        "stop": handle_stop,
    }
    handler = handlers.get(mode)
    if handler is None:
        return emit({})
    return handler(payload, session_id, cwd)


if __name__ == "__main__":
    sys.exit(main())
