#!/usr/bin/env python3
"""The shared Claude Code hooks in scripts/claude/, run as Claude Code runs them, on fixtures in
temporary folders: no network, cargo or client. The format hook's cases need the pinned toolchain's
rustfmt and are skipped without it. Standard library only."""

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


class FormatRust(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.root = self.tmp / "repo"
        (self.root / "src").mkdir(parents=True)
        # rustup finds rustfmt through the pinned toolchain; a machine may have no default.
        for name in ("rust-toolchain.toml", "rustfmt.toml"):
            shutil.copy(ROOT / name, self.root / name)
        try:
            found = subprocess.run(["rustfmt", "--version"], cwd=self.root, capture_output=True, timeout=60)
        except (OSError, subprocess.SubprocessError):
            found = None
        if found is None or found.returncode != 0:
            shutil.rmtree(self.tmp)
            self.skipTest("no rustfmt for the pinned toolchain")

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def hook(self, path):
        data = json.dumps({"hook_event_name": "PostToolUse", "tool_name": "Edit", "tool_input": {"file_path": str(path)}})
        result = run("format-rust.py", data, env=dict(os.environ, CLAUDE_PROJECT_DIR=str(self.root)))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "")

    def test_a_misformatted_rust_file_is_formatted(self):
        path = self.root / "src" / "lib.rs"
        path.write_text("pub fn  one( )->i32{1}\n")
        self.hook(path)
        self.assertEqual(path.read_text(), "pub fn one() -> i32 {\n    1\n}\n")

    def test_other_files_are_left_alone(self):
        notes = self.root / "notes.txt"
        notes.write_text("pub fn  one( )->i32{1}\n")
        outside = self.tmp / "outside.rs"
        outside.write_text("pub fn  one( )->i32{1}\n")
        for path in (notes, outside):
            self.hook(path)
            self.assertEqual(path.read_text(), "pub fn  one( )->i32{1}\n")

    def test_a_child_module_and_an_unchanged_file_are_not_rewritten(self):
        lib = self.root / "src" / "lib.rs"
        lib.write_text("mod child;\n\npub fn one() -> i32 {\n    1\n}\n")
        child = self.root / "src" / "child.rs"
        child.write_text("pub fn  two( )->i32{2}\n")
        before = lib.stat().st_mtime_ns
        self.hook(lib)
        self.assertEqual(child.read_text(), "pub fn  two( )->i32{2}\n")
        self.assertEqual(lib.stat().st_mtime_ns, before)

    def test_a_syntax_error_is_left_as_it_is(self):
        path = self.root / "src" / "bad.rs"
        path.write_text("pub fn ( {\n")
        self.hook(path)
        self.assertEqual(path.read_text(), "pub fn ( {\n")

    def test_broken_input_exits_zero(self):
        for stdin in ("not json", "[]", json.dumps({"tool_input": {"file_path": 7}})):
            self.assertEqual(run("format-rust.py", stdin).returncode, 0)


class StopCheck(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.git = ["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false",
                    "-c", "core.hooksPath=/dev/null"]
        subprocess.run(["git", "init", "-q", str(self.tmp)], check=True)
        (self.tmp / "notes.txt").write_text("one\n")
        (self.tmp / "my notes.txt").write_text("one\n")
        subprocess.run(self.git + ["add", "notes.txt", "my notes.txt"], cwd=self.tmp, check=True)
        subprocess.run(self.git + ["commit", "-q", "-m", "seed"], cwd=self.tmp, check=True)

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def hook(self, unattended=True, active=False):
        env = dict(os.environ, CLAUDE_PROJECT_DIR=str(self.tmp))
        env.pop("TUNGSTEN_UNATTENDED", None)
        if unattended:
            env["TUNGSTEN_UNATTENDED"] = "1"
        return run("stop-check.py", json.dumps({"hook_event_name": "Stop", "stop_hook_active": active}), env=env)

    def test_inert_without_the_variable(self):
        (self.tmp / "notes.txt").write_text("two\n")
        self.assertEqual(self.hook(unattended=False).returncode, 0)

    def test_a_modified_tracked_file_blocks_once(self):
        (self.tmp / "my notes.txt").write_text("two\n")
        result = self.hook()
        self.assertEqual(result.returncode, 2)
        self.assertIn("modified or deleted: my notes.txt", result.stderr)
        self.assertIn("git show HEAD:<path> > <path>", result.stderr)
        self.assertEqual(self.hook(active=True).returncode, 0)

    def test_staged_and_untracked_new_files_block(self):
        (self.tmp / "staged.rs").write_text("new\n")
        subprocess.run(self.git + ["add", "staged.rs"], cwd=self.tmp, check=True)
        (self.tmp / "loose.rs").write_text("new\n")
        result = self.hook()
        self.assertEqual(result.returncode, 2)
        self.assertIn("added: staged.rs", result.stderr)
        self.assertIn("untracked: loose.rs", result.stderr)

    def test_a_clean_tree_passes(self):
        self.assertEqual(self.hook().returncode, 0)


if __name__ == "__main__":
    unittest.main()
