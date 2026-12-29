#!/usr/bin/env python3
"""Tests for session-review.py on transcripts written here; none is copied from a real one."""

import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("session-review.py")
spec = importlib.util.spec_from_file_location("session_review", SCRIPT)
review = importlib.util.module_from_spec(spec)
spec.loader.exec_module(review)

ROADMAP = """### Step 1: Alpha

- **Plan:** `{phase}/alpha.md`. Its work.

### Step 2a: Beta

- **Plan:** `beta`, its session.

## Forced-change log

| # | Change |
| --- | --- |
| 1 | `worked around` (5 lines): a gap |
| 2 | `landed`: another |
| 3 | `landed`: a third |
"""


def said(minute, ident, usage, *uses):
    """An assistant line: a message's usage and the tools it called."""
    content = [{"type": "tool_use", "id": f"{ident}-{n}", "name": name, "input": given} for n, (name, given) in enumerate(uses)]
    fields = ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens")
    return {"type": "assistant", "timestamp": f"2026-01-02T10:{minute:02}:00Z",
            "message": {"id": ident, "content": content, "usage": dict(zip(fields, usage))}}


def back(minute, use, text, error=False):
    return {"type": "user", "timestamp": f"2026-01-02T10:{minute:02}:00Z",
            "message": {"content": [{"type": "tool_result", "tool_use_id": use, "content": text, "is_error": error}]}}


def asked(text, stamp="2026-01-02T10:00:00Z"):
    return {"type": "user", "timestamp": stamp, "message": {"content": text}}


class SessionReview(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.phase, self.dir = Path(temp.name) / "phase", Path(temp.name) / "transcripts"
        self.phase.mkdir()
        (self.phase / "roadmap.md").write_text(ROADMAP.format(phase=self.phase), encoding="utf-8")
        scope = ("Bash", {"command": "R='systemd-run --user --scope'; $R cargo test\nyes | systemd-run --user --scope cat"})
        self.write("aaaa", asked(f"Read {self.phase}/alpha.md and run it."),
                   said(1, "m1", (100, 0, 0, 10), scope), said(1, "m1", (100, 0, 0, 10), scope),  # streamed twice
                   back(2, "m1-0", "x" * 20000),
                   {"type": "system", "subtype": "compact_boundary", "timestamp": "2026-01-02T10:03:00Z"},
                   said(33, "m2", (0, 80, 1000, 0), ("Bash", {"command": "git push -q origin 0.1 2>&1"}),
                        ("Bash", {"command": "just capped just check"})),
                   back(34, "m2-0", "Agents push only a version branch", error=True),
                   back(34, "m2-1", "<persisted-output>\nOutput too large. Full output saved to: /x/tool-results/abc.txt\n"),
                   said(35, "m3", (0, 0, 0, 0), ("Read", {"file_path": "/x/tool-results/abc.txt"})),
                   # Named, not run or read.
                   said(36, "m4", (0, 0, 0, 0), ("Bash", {"command": "rg -n 'systemd-run --user|just capped just' docs"}),
                        ("Bash", {"command": "echo 'first; just capped just check' && git log --grep systemd-run -3"}),
                        ("Bash", {"command": "cat > run.sh <<'E'\nsystemd-run --user --scope cargo test\nE\nls"}),
                        ("Write", {"file_path": "/x/note.md", "content": "see abc.txt"})),
                   back(37, "m4-0", "Agents push only a version branch"),  # the guard's text, read
                   said(38, "m5", (0, 0, 0, 0), ("Bash", {"command": "cat > note.md <<'E'\n`git push` alone\nE"})),
                   back(39, "m5-0", "Agents push only a version branch", error=True))
        self.write("aaaa/subagents/agent-1", asked("Look at it."), said(5, "s1", (0, 0, 0, 200)))
        self.write("bbbb", asked(f"Write the plan for step 2a (Beta) from {self.phase}/roadmap.md, its critique last."), said(1, "m1", (1000, 0, 0, 0)))
        self.write("cccc", asked("Read docs/plans/other.md and run its step 2a."), said(1, "m1", (500, 0, 0, 0)))
        self.write("dddd", asked(f"Read {self.phase}/alpha.md.", "2026-01-01T10:00:00Z"), said(1, "m1", (9000, 0, 0, 0)))

    def write(self, name, *lines):
        path = self.dir / f"{name}.jsonl"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("".join(json.dumps(line) + "\n" for line in lines) + "not json\n", encoding="utf-8")

    def ran(self, *args):
        # As a command: a pool can't take a function of a module loaded by its path.
        return subprocess.run([sys.executable, "-B", str(SCRIPT), "--phase", f"{self.phase}/", "--dir", str(self.dir), *args],
                              capture_output=True, text=True)

    def table(self, *args):
        ran = self.ran(*args)
        self.assertEqual((ran.returncode, ran.stderr), (0, ""))
        return ran.stdout, {line.split()[0]: line.split()[1:] for line in ran.stdout.splitlines() if line}

    def test_each_step_has_its_sessions_cost_and_counts(self):
        text, rows = self.table("--since", "2026-01-02")
        # 100 + 50, then 100 + 100, and the subagent's 1000: 1350 of 2850 weighted tokens.
        self.assertEqual(rows["1"][:2] + rows["1"][3:4], ["1", "1", "47.4%"])
        self.assertEqual((rows["2a"][3], rows["other"][3]), ("35.1%", "17.5%"))
        # Five calls brought back 20,183 characters; the 30 minutes' pause counts five.
        self.assertEqual(rows["1"][5:7], ["1009", "99%"])
        self.assertEqual(rows["1"][8], "0.2")
        self.assertEqual(rows["1"][9:], ["2", "1", "2", "1", "1"])
        self.assertIn("refused 1: git push -q origin 0.1 2>&1\n", text)
        self.assertIn("refused 1: no push, a text that names one\n", text)
        self.assertIn("forced-change log: 2 landed, 1 worked around", text)
        self.assertEqual(rows["all"][:2], ["3", "1"])

    def test_a_plan_session_and_its_subagent_count_to_the_plan_and_a_run_does_not(self):
        self.write("bbbb/subagents/agent-1", asked("Look at it."), said(5, "s1", (0, 0, 0, 100)))
        # A run that quotes the words is a run; a plan written again, pasted, is a plan.
        self.write("eeee", asked(f"Read {self.phase}/beta.md and run it. End with: Write the plan for step 3."),
                   said(1, "m1", (500, 0, 0, 0)))
        self.write("ffff", asked(f'<pasted_content id="1a2b">\nUse the tungsten-plan skill. Rewrite {self.phase}/alpha.md for my pick.'),
                   said(1, "m1", (1350, 0, 0, 0)))
        _, rows = self.table("--since", "2026-01-02", "--sessions")
        # Of step 2a's 2,000 weighted tokens the plan's session took 1,000, its subagent 500 and the run the rest.
        self.assertEqual([rows[name][5] for name in ("bbbb", "eeee", "ffff", "aaaa")], ["100%", "0%", "100%", "0%"])
        self.assertEqual((rows["2a"][4], rows["1"][4], rows["all"][4]), ("75%", "50%", "55%"))

    def test_a_command_counts_where_a_shell_would_run_it(self):
        scope, capped = "systemd-run --user --scope x", "just capped just check"
        for command, scopes, caps in (
                (scope, 1, 0), (f"cd /x && timeout 600 {scope}; {capped}", 1, 1), (f"A=1 {capped} | tail -1", 0, 1),
                (f"if ! {capped}; then {scope}; fi", 1, 1), (f"while {capped}; do env B=2 {capped}; done", 0, 2),
                (f"(time {scope}) 2>&1\n{{ nohup {scope}\n}}", 2, 0), ("systemd-run \\\n  --user --scope x", 1, 0),
                (f"R='{scope}'; $R a; $R b", 1, 0), (f"# don't\n{scope}\necho 'a'", 1, 0),
                (f"echo it\\'s; {capped}; echo it\\'s", 0, 1), (f"python3 - <<'E' && {capped}\nit's\nE\n{scope}", 1, 1),
                (f"echo '{scope}; {scope}'", 0, 0), (f'git log --grep "a; {scope}"', 0, 0), (f"# {scope}", 0, 0),
                (f"ls # ; {capped}", 0, 0), (f"echo {scope}", 0, 0), ("systemd-run is typed", 0, 0),
                (f"cat > a.sh <<E\n{scope}\nE", 0, 0), (f"cat > a.sh <<\\EOF\n{scope}\nEOF", 0, 0),
                (f"cat > a.sh <<'RUN-SH'\n{scope}\n{capped}\nRUN-SH", 0, 0), (f'tee a <<-"E O"\n\t{scope}\n\tE O', 0, 0)):
            with self.subTest(command=command):
                self.assertEqual((review.typed(command, review.SCOPED), review.typed(command, review.CAPPED)), (scopes, caps))

    def test_the_dates_hold_a_session_by_its_first_line(self):
        self.assertEqual(self.table("--since", "2026-01-01", "--until", "2026-01-02")[1]["all"][:2], ["1", "0"])
        self.assertEqual(self.table("--since", "2026-01-01")[1]["1"][0], "2")

    def test_a_row_a_session_shows_no_more_than_its_prompts_start(self):
        text, _ = self.table("--since", "2026-01-02", "--sessions")
        self.assertRegex(text, r"(?m)^bbbb .*'Write the plan for step 2a \(Beta\) from ")
        self.assertNotIn("critique", text)
        shown = re.findall(r"'(.*)'$", text, re.M)
        self.assertEqual(len(shown), 3)
        self.assertTrue(all(len(prompt) <= 60 for prompt in shown), shown)

    def test_a_folder_or_a_day_that_is_none_says_so(self):
        for given, said in ((["--since", "2026-01-02", "--dir", str(self.dir / "gone")], "no transcripts folder"),
                            (["--since", "yesterday"], "invalid day value: 'yesterday'")):
            ran = self.ran(*given)
            self.assertNotEqual(ran.returncode, 0)
            self.assertIn(said, ran.stderr)


if __name__ == "__main__":
    unittest.main()
