#!/usr/bin/env python3
"""The shared Claude Code hooks in scripts/claude/, run as Claude Code runs them, on fixtures in
temporary folders: no network, cargo or client. Standard library only."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOOKS = ROOT / "scripts" / "claude"

PLAN = """# Demo (`demo`) — in progress

- **status:** in progress
- **ordered steps:** (1) One. (2) Two. (3) Three.

## 3. Steps

### Step 1: One

### Step 2: Two

### Step 3: Three

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-01 | Landed | x | y |
"""


def run(script, stdin, env=None, cwd=None):
    return subprocess.run([sys.executable, "-I", "-B", str(HOOKS / script)], input=stdin, text=True,
                          capture_output=True, env=env, cwd=cwd, timeout=60)


def bash_call(stamp, call_id, command, output, is_error):
    """A Bash tool call and its result, as two transcript records."""
    use = {"type": "assistant", "timestamp": stamp, "message": {"id": "m" + call_id, "role": "assistant", "content": [
        {"type": "tool_use", "id": call_id, "name": "Bash", "input": {"command": command}}]}}
    result = {"type": "user", "timestamp": stamp, "message": {"role": "user", "content": [
        {"type": "tool_result", "tool_use_id": call_id, "content": output, "is_error": is_error}]}}
    return json.dumps(use) + "\n" + json.dumps(result) + "\n"


CARGO_FAIL = ("running 2 tests\ntest tests::alpha ... FAILED\ntest tests::gamma ... ok\n\nfailures:\n\n"
              "---- tests::alpha stdout ----\nthread 'tests::alpha' panicked\n\ntest result: FAILED. 1 passed; 1 failed")
NEXTEST_FAIL = ("    Starting 2 tests across 1 binary\n        FAIL [   0.004s] demo tests::beta\n"
                "     Summary [   0.010s] 2 tests run: 1 passed, 1 failed")
CARGO_PASS = "running 2 tests\n..\ntest result: ok. 2 passed; 0 failed"


class PreCompact(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.root = self.tmp / "repo"
        (self.root / "docs" / "plans").mkdir(parents=True)
        (self.root / "scripts").mkdir()
        shutil.copy(ROOT / "scripts" / "status.py", self.root / "scripts" / "status.py")
        (self.root / "docs" / "plans" / "demo.md").write_text(PLAN)
        (self.root / "docs" / "plans" / "README.md").write_text("# Plans\n")
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        self.main = self.tmp / "session.jsonl"
        self.sub = self.tmp / "session" / "subagents" / "agent-a.jsonl"
        self.sub.parent.mkdir(parents=True)

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def hook(self, stdin=None):
        env = dict(os.environ, CLAUDE_PROJECT_DIR=str(self.root))
        data = stdin if stdin is not None else json.dumps(
            {"hook_event_name": "PreCompact", "trigger": "auto", "transcript_path": str(self.main)})
        result = run("precompact.py", data, env=env)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def test_the_plan_in_progress_and_its_step(self):
        self.main.write_text("")
        out = self.hook()
        self.assertIn("docs/plans/demo.md", out)
        self.assertIn("Step 2: Two", out)
        self.assertIn("?? docs/", out)

    def test_a_cargo_failure_in_the_main_transcript(self):
        self.main.write_text(bash_call("2026-12-01T10:00:00Z", "t1", "cargo test -p demo", CARGO_FAIL, True))
        out = self.hook()
        self.assertIn("test tests::alpha ... FAILED", out)
        self.assertIn("---- tests::alpha stdout ----", out)
        self.assertNotIn("tests::gamma", out)

    def test_a_newer_nextest_failure_in_a_subagent_wins(self):
        self.main.write_text(bash_call("2026-12-01T10:00:00Z", "t1", "cargo test -p demo", CARGO_FAIL, True))
        self.sub.write_text(bash_call("2026-12-01T10:05:00Z", "t2", "cargo nextest run -p demo", NEXTEST_FAIL, True))
        out = self.hook()
        self.assertIn("FAIL [   0.004s] demo tests::beta", out)
        self.assertNotIn("tests::alpha", out)

    def test_a_newer_main_run_wins_over_a_subagent(self):
        self.sub.write_text(bash_call("2026-12-01T10:00:00Z", "t2", "cargo nextest run", NEXTEST_FAIL, True))
        self.main.write_text(bash_call("2026-12-01T10:05:00Z", "t1", "just test", CARGO_FAIL, True))
        out = self.hook()
        self.assertIn("tests::alpha", out)
        self.assertNotIn("tests::beta", out)

    def test_a_passing_latest_run_reads_none(self):
        self.main.write_text(bash_call("2026-12-01T10:00:00Z", "t1", "cargo test", CARGO_FAIL, True)
                             + bash_call("2026-12-01T10:05:00Z", "t2", "cargo test", CARGO_PASS, False))
        self.assertIn("failing tests: none", self.hook())

    def test_the_output_stays_within_10000_characters(self):
        long = "\n".join(f"test tests::case_{i}_{'x' * 400} ... FAILED" for i in range(200))
        self.main.write_text(bash_call("2026-12-01T10:00:00Z", "t1", "cargo test", long, True))
        for i in range(60):
            (self.root / f"file_{i}_{'y' * 100}.txt").write_text("")
        out = self.hook()
        self.assertLessEqual(len(out), 10_001)
        self.assertIn("docs/plans/demo.md", out)

    def test_broken_input_exits_zero(self):
        for stdin in ("not json", "[]", json.dumps({"transcript_path": str(self.tmp / "missing.jsonl")})):
            self.hook(stdin)
        self.main.write_text("{broken\n")
        self.hook()


class StatusLine(unittest.TestCase):
    def test_the_fixture_line(self):
        with tempfile.TemporaryDirectory() as home:
            meter = {"cachedUsageUtilization": {"fetchedAtMs": (time.time() - 2 * 3600 - 60) * 1000,
                                                "utilization": {"seven_day": {"utilization": 31}}},
                     "secret": "never printed"}
            Path(home, ".claude.json").write_text(json.dumps(meter))
            data = {"context_window": {"total_input_tokens": 182_000, "context_window_size": 1_000_000,
                                       "used_percentage": 18.2, "remaining_percentage": 81.8}}
            result = run("statusline.py", json.dumps(data), env=dict(os.environ, HOME=home))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "ctx 182k 18% · week 31% (2h)\n")

    def test_broken_input_prints_a_line(self):
        with tempfile.TemporaryDirectory() as home:
            result = run("statusline.py", "not json", env=dict(os.environ, HOME=home))
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "ctx ? · week ?\n")


if __name__ == "__main__":
    unittest.main()
