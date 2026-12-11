#!/usr/bin/env python3
"""Tests for scripts/asset-session.py on synthetic transcripts; no network."""

import contextlib
import importlib.util
import io
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("asset_session", Path(__file__).with_name("asset-session.py"))
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)

PLAN = "Use the tungsten-plan skill. Read docs/plans/demo-loop.md and run every remaining step."
REVIEW = "/repo/perf-runs/2026-12-08-crate-review"


def at(seconds):
    return f"2026-12-08T10:{seconds // 60:02d}:{seconds % 60:02d}.000Z"


def prompt(t, text):
    return {"type": "user", "timestamp": at(t), "message": {"role": "user", "content": text}}


def call(t, mid, out, *content, usage=None):
    return {"type": "assistant", "timestamp": at(t), "requestId": "r-" + mid,
            "message": {"id": mid, "role": "assistant", "content": list(content),
                        "usage": usage or {"input_tokens": 0, "output_tokens": out}}}


def text(s):
    return {"type": "text", "text": s}


def tool(uid, name, **inp):
    return {"type": "tool_use", "id": uid, "name": name, "input": inp}


def result(t, uid):
    return {"type": "user", "timestamp": at(t),
            "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": uid, "content": "ok"}]}}


def write(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(json.dumps(o) + "\n" for o in lines))


class AssetSession(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        heredoc = ("cat > target/tungsten/review/crate/shoot.sh <<'EOF'\necho shoot\nEOF\n"
                   "cat <<'EOF' > perf-runs/x-review/sheets.sh\nmontage a b\nEOF\n"
                   "tee -a review/notes.js <<EOF >/dev/null\nlet a = 1;\nEOF\n"
                   "cat notes.txt <<EOF\nread only\nEOF\n"
                   "python3 - <<'EOF'\nprint(1)\nEOF\n")
        write(self.dir / "aaaa1111-0000.jsonl", [
            prompt(0, PLAN),
            call(60, "m1", 100_000, tool("t1", "Write", file_path=REVIEW + "/tools/page.py", content="x" * 50)),
            # The same message logged again, as one line a content block; t1 and t2 run in parallel.
            call(61, "m1", 100_000, tool("t2", "Bash", command=heredoc)),
            result(90, "t1"),
            result(91, "t2"),
            call(95, "m4", 0, tool("t3", "Write", file_path="/repo/tools/families/crate.json", content="y" * 7)),
            # A gap of 38 minutes, counted as 15. The page as `-o perf-runs/2026-12-08-crate-review` writes it.
            call(2400, "m2", 200_000, text(f"Round 1: [the page]({REVIEW[6:]}/index.html)")),
            prompt(2700, "<ide_opened_file>The user opened crate.json.</ide_opened_file>Looks good"),
            prompt(2701, "[Request interrupted by user]"),
            call(2760, "m3", 50_000, text("Locked.")),
            {"type": "assistant", "timestamp": at(2761),
             "message": {"id": "e1", "model": "<synthetic>", "content": [text("API Error")], "usage": {"output_tokens": 0}}},
        ])
        write(self.dir / "aaaa1111-0000" / "subagents" / "agent-1.jsonl", [
            call(100, "s1", 30_000, text("done"), usage={
                "input_tokens": 0, "cache_creation_input_tokens": 200_000,
                "cache_read_input_tokens": 1_000_000, "output_tokens": 30_000}),
        ])
        write(self.dir / "bbbb2222-0000.jsonl", [
            prompt(0, "Draw the crate."),
            call(30, "b1", 10, text("Wrote docs/index.html and crate.html.")),
            call(60, "b2", 10, text("Round 1 is served: http://127.0.0.1:8766/index.html")),
            prompt(120, PLAN),
        ])
        write(self.dir / "cccc3333-0000.jsonl", [
            prompt(0, "<command-message>tungsten-plan</command-message>\n<command-name>/tungsten-plan</command-name>\n"
                      "<command-args>run docs/plans/demo-loop.md</command-args>"),
            call(10, "c1", 100_000, text("Running.")),
        ])

    def run_main(self, *argv):
        out = io.StringIO()
        self.assertEqual(measure.main([*argv, "--dir", str(self.dir)], out=out), 0)
        return out.getvalue()

    def test_session_measures(self):
        out = self.run_main("--session", "aaaa")
        # Gaps 60 + 1 + 29 + 1 + 4 + 900 (capped) + 300 + 1 + 59 + 1 s.
        self.assertIn("(0.377; a gap over 15 min counted as 15)", out)
        # m1 logged twice counts once; the synthetic error line is no call.
        self.assertIn("model calls: 4; output tokens: 350,000", out)
        # t1 (60-90 s) and t2 (61-91 s) overlap: 31 s.
        self.assertIn("tools: 0.5 min over 3 uses", out)
        self.assertIn("review scripts written by hand: 4", out)
        self.assertIn("  target/tungsten/review/crate/shoot.sh: 10 chars (heredoc)", out)
        self.assertIn("  perf-runs/x-review/sheets.sh: 11 chars (heredoc)", out)
        self.assertIn("  review/notes.js: 10 chars (heredoc)", out)
        self.assertNotIn("notes.txt", out)
        self.assertIn(REVIEW + "/tools/page.py: 50 chars (Write)", out)
        self.assertIn("family", out)
        self.assertIn("subagent agent-1.jsonl: 1 calls, 30,000 output tokens", out)
        self.assertIn("first review page: 16.6 min active (40.0 min from the start), "
                      "after 3 calls and 300,000 output tokens (86 % of the session's)", out)
        self.assertIn("owner's prompts: 2", out)
        self.assertIn("after the page, +5.0 min: 'Looks good'", out)
        self.assertNotIn("Locked", out.split("first review page")[0])

    def test_subagents_calls_writes_and_review_scripts(self):
        # A session that draws through a subagent, as the parallel trial does:
        # the subagent's calls, writes and review scripts beside the main
        # thread's, which keep their own lines, and the session's with it.
        draw = "/repo/target/tungsten/review/items/round-1/draw.py"
        write(self.dir / "eeee5555-0000.jsonl", [
            prompt(0, "Draw the items."),
            call(60, "e1", 1_000, tool("u1", "Write", file_path="/repo/tools/families/items.json", content="z" * 20)),
            result(61, "u1"),
        ])
        write(self.dir / "eeee5555-0000" / "subagents" / "agent-a.jsonl", [
            call(70, "a1", 2_000, tool("v1", "Write", file_path=draw, content="d" * 40)),
            # The same message again, a content block a line.
            call(71, "a1", 2_000, tool("v2", "Bash", command="cat > review/look.sh <<'EOF'\nlook\nEOF\n")),
            call(80, "a2", 500, tool("v3", "Edit", file_path=draw, new_string="e" * 5),
                 # The same script again, named from the review folder.
                 tool("v4", "Bash", command="cat > review/items/round-1/draw.py <<'EOF'\nd\nEOF\n")),
            {"type": "assistant", "timestamp": at(81),
             "message": {"id": "x1", "model": "<synthetic>", "content": [text("API Error")], "usage": {"output_tokens": 9}}},
        ])
        out = self.run_main("--session", "eeee")
        self.assertIn("model calls: 1; output tokens: 1,000", out)
        self.assertIn("review scripts written by hand: 0\n", out)
        self.assertIn("subagent agent-a.jsonl: 2 calls, 2,500 output tokens; 50 characters written "
                      "(review:script 50); review scripts written by hand: 3", out)
        self.assertIn(f"  {draw}: 45 chars (Write, Edit)", out)
        self.assertIn("  review/look.sh: 4 chars (heredoc)", out)
        self.assertIn("  review/items/round-1/draw.py: 1 chars (heredoc)", out)
        # The two names of draw.py are one script in the session's count.
        self.assertIn("with its subagents: model calls 3; output tokens 3,500; characters written 70, "
                      "review scripts 71.4 %, other review files 0.0 %; review scripts written by hand: 2", out)

    def test_served_url_is_a_page_and_index_outside_a_review_folder_is_not(self):
        out = self.run_main("--session", "bbbb")
        self.assertIn("first review page: 1.0 min active", out)
        self.assertIn("http://127.0.0.1:8766/index.html", out)

    def test_page_regex_names_another(self):
        out = self.run_main("--session", "bbbb", "--page", r"crate\.html")
        self.assertIn("first review page: 0.5 min active", out)

    def test_plan_total(self):
        rows = measure.plan_rows(self.dir, "docs/plans/demo-loop.md")
        # Session bbbb names the plan only in its second prompt; cccc's first is a slash command.
        self.assertEqual([r[1] for r in rows], ["aaaa1111-0000", "cccc3333-0000"])
        # m1 once (0.5M), m2 1.0M, m3 0.25M, m4 0, the subagent 0.5M.
        self.assertEqual(rows[0][2], 2_250_000)
        out = self.run_main("--plan", "demo-loop")
        self.assertIn("total: 2.75M weighted units over 2 sessions naming docs/plans/demo-loop.md", out)

    def test_slug_rule(self):
        self.assertEqual(measure.transcripts_dir(Path("/home/x/My Repo.git"), Path("/h")),
                         Path("/h/.claude/projects/-home-x-My-Repo-git"))

    def test_review_rounds(self):
        folder = self.dir / "review" / "crate"
        folder.mkdir(parents=True)
        (folder / "review.json").write_text(json.dumps({"rounds": [
            {"round": 1,
             "families": {
                 "crate": {"files": {}, "entries": ["sprites.crate", "sprites.lid", "sounds.thud"],
                           "checks": {"passed": 4, "missed": 3, "misses": [
                               "palette sprites.crate: 16 pixels off the palette",
                               "palette sprites.lid: 2 pixels off the palette",
                               "lit sprites.crate: 0.40 of its opaque pixels reach 255"]}},
                 "rock": {"files": {}, "entries": ["sprites.rock", "sprites.crate"]}},
             "scenes": {},
             "notes": [{"id": "sprites.crate", "note": "Too flat.", "answer": "Planks added."},
                       {"id": "sprites.rock", "note": "Darker"},
                       {"note": "Reads fast.\nSlower."}],
             "look": {"stamp": "ab", "items": [
                 {"id": "sprites.crate", "reads": "a red tile", "miss": "no planks"},
                 {"id": "sprites.lid", "reads": "a lid"},
                 {"id": "sprites.rock", "reads": "a grey blob", "miss": "a blob"}]}},
            {"round": 2,
             "families": {"crate": {"files": {}, "entries": ["sprites.crate"],
                                    "checks": {"passed": 7, "missed": 0, "misses": []}}},
             "scenes": {}, "notes": []},
        ]}))
        out = io.StringIO()
        self.assertEqual(measure.main(["--review", str(folder)], out=out), 0)
        self.assertEqual(out.getvalue().splitlines(), [
            "round 1: crate, rock",
            "  crate: 3 items; checks 4 passed, 3 missed (lit 1, palette 2); look 2 read, 1 missed",
            "    note sprites.crate: Too flat. (answer: Planks added.)",
            "  rock: 2 items; look 2 read, 2 missed",
            "    note sprites.rock: Darker",
            "  note (the round): Reads fast. / Slower.",
            "round 2: crate",
            "  crate: 1 item; checks 7 passed, 0 missed",
        ])
        with self.assertRaises(SystemExit):
            measure.main(["--review", str(self.dir / "review")], out=io.StringIO())
        # A record of another shape exits as cleanly, printing nothing.
        (self.dir / "odd").mkdir()
        (self.dir / "odd" / "review.json").write_text(json.dumps({"rounds": [{"round": 1, "notes": ["Darker"]}]}))
        out = io.StringIO()
        with self.assertRaises(SystemExit):
            measure.main(["--review", str(self.dir / "odd")], out=out)
        self.assertEqual(out.getvalue(), "")
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            measure.main(["--review", str(folder), "--dir", str(self.dir)], out=io.StringIO())

    def test_refusals(self):
        with self.assertRaises(SystemExit):
            self.run_main("--session", "dddd")
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            self.run_main("--plan", "demo-loop", "--page", "x")


if __name__ == "__main__":
    unittest.main()
