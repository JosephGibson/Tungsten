#!/usr/bin/env python3
"""PreCompact hook: ask the compaction summary to keep, verbatim, the plan in progress and
its step, the uncommitted files and the failing tests of the session's latest test run.

Claude Code runs it as `python3 -I -B "$CLAUDE_PROJECT_DIR"/scripts/claude/precompact.py` with
the hook's JSON on stdin (`transcript_path`, `trigger`, `custom_instructions`) and adds what it
prints, at most 10,000 characters, to the summary's instructions. It exits 0 whatever happens:
a PreCompact hook that blocks stops the compaction. Standard library only.
"""

import glob
import importlib.util
import json
import os
import re
import subprocess
import sys
from pathlib import Path

LIMIT = 10_000
GIT_LINES = 20
FAIL_LINES = 40
TEST_CMD = re.compile(r"\b(cargo (test|nextest)|just (test|check|ci|physics-release|quick)\b)")
FAIL_LINE = re.compile(r"^(test \S.* \.\.\. FAILED|---- \S.* stdout ----|\s*FAIL \[.*)$")


def project_root():
    env = os.environ.get("CLAUDE_PROJECT_DIR")
    return Path(env) if env else Path(__file__).resolve().parents[2]


def load_status(root):
    spec = importlib.util.spec_from_file_location("tungsten_status", root / "scripts" / "status.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def plans_in_progress(root):
    """(path, step heading) of each plan whose status is in progress: its step is the first
    `### Step` heading without an evidence row, by status.py's parsers."""
    status = load_status(root)
    out = []
    for path in sorted((root / "docs" / "plans").glob("*.md")):
        if path.name == "README.md":
            continue
        text = path.read_text(errors="replace")
        if "in progress" not in (status.header(text, "status") or "").lower():
            continue
        done = {row.get("step", "").strip() for row in status.evidence_rows(text)}
        step = next((m.group(1) for m in re.finditer(r"^### (Step (\d+)\b.*)$", text, re.M)
                     if m.group(2) not in done), None)
        out.append((path.relative_to(root).as_posix(), step))
    return out


def git_status(root):
    result = subprocess.run(["git", "status", "--porcelain"], cwd=root, capture_output=True, text=True,
                            timeout=20)
    lines = result.stdout.splitlines()
    more = len(lines) - GIT_LINES
    return lines[:GIT_LINES] + ([f"… and {more} more"] if more > 0 else [])


def text_of(content):
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        return "\n".join(b.get("text", "") for b in content if isinstance(b, dict) and b.get("type") == "text")
    return ""


def test_runs(path):
    """(timestamp, command, output, is_error) of each test-runner call in one transcript."""
    commands, runs = {}, []
    with open(path, errors="replace") as fh:
        for line in fh:
            if '"tool_use"' not in line and '"tool_result"' not in line:
                continue
            try:
                record = json.loads(line)
            except ValueError:
                continue
            content = (record.get("message") or {}).get("content")
            if not isinstance(content, list):
                continue
            for block in content:
                if not isinstance(block, dict):
                    continue
                if block.get("type") == "tool_use" and block.get("name") == "Bash":
                    command = (block.get("input") or {}).get("command", "")
                    if TEST_CMD.search(command):
                        commands[block.get("id")] = command
                elif block.get("type") == "tool_result" and block.get("tool_use_id") in commands:
                    runs.append((record.get("timestamp") or "", commands[block["tool_use_id"]],
                                 text_of(block.get("content")), bool(block.get("is_error"))))
    return runs


def latest_failures(transcript):
    """The newest test run across the main transcript and its subagents', with its failures."""
    if not transcript or not os.path.exists(transcript):
        return None
    files = [transcript] + sorted(glob.glob(os.path.join(transcript[:-len(".jsonl")], "subagents", "**", "*.jsonl"),
                                            recursive=True))
    runs = []
    for path in files:
        runs += test_runs(path)
    if not runs:
        return None
    stamp, command, output, is_error = max(runs, key=lambda run: run[0])
    failures = [line.rstrip() for line in output.splitlines() if FAIL_LINE.match(line)]
    if not failures and is_error:
        first = next((line for line in output.splitlines() if line.startswith("error")), "")
        failures = [f"(the run failed without a test failure line{': ' + first if first else ''})"]
    return stamp, command, failures[:FAIL_LINES]


def instructions(data, root):
    out = ["Keep the following verbatim in the summary; the session needs them to carry on:"]
    for path, step in plans_in_progress(root):
        out.append(f"- Plan in progress: {path}; step in progress: {step or 'none left (closing)'}.")
    files = git_status(root)
    out.append("- Uncommitted files (git status --porcelain): " + ("none" if not files else ""))
    out += [f"    {line}" for line in files]
    latest = latest_failures(data.get("transcript_path"))
    if latest is None:
        out.append("- Latest test run: none in this session.")
    else:
        stamp, command, failures = latest
        out.append(f"- Latest test run ({stamp}, `{command[:160]}`): failing tests: " + ("none" if not failures else ""))
        out += [f"    {line}" for line in failures]
    return "\n".join(out)[:LIMIT]


def main():
    try:
        data = json.loads(sys.stdin.read() or "{}")
        text = instructions(data if isinstance(data, dict) else {}, project_root())
        sys.stdout.write(text + "\n")
    except BaseException:  # never block a compaction
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
