#!/usr/bin/env python3
"""Real commands in real scopes; the cases that need a scope that holds its cap skip without one."""

import contextlib
import importlib.util
import io
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).with_name("capped.py")
spec = importlib.util.spec_from_file_location("capped", SCRIPT)
capped = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capped)
SCOPES = capped.scopes()
SMALL = "0.0625"  # GB, 64 MB
EAT = "b = [bytearray(4 << 20) for _ in range(100)]\nfor x in b: x[::4096] = b'1' * len(x[::4096])\nprint('survived')"


class Case(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.temp = Path(temp.name)
        self.folder, self.turns = self.temp / "capped", self.temp / "turns"

    def start(self, *args, **env):
        kept = {k: v for k, v in os.environ.items() if k not in (capped.INSIDE, "CARGO_BUILD_JOBS")}
        return subprocess.Popen([*self.tool(), "--free", "0.1", *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                text=True, env={**kept, **env})

    def tool(self):
        return [sys.executable, "-B", str(SCRIPT), "--folder", str(self.folder), "--turns", str(self.turns)]

    def run_one(self, *args, **env):
        child = self.start(*args, **env)
        out, err = child.communicate(timeout=60)
        return child.returncode, out, err

    def until(self, what, done):
        end = time.monotonic() + 20
        while not done():
            self.assertLess(time.monotonic(), end, what)
            time.sleep(0.01)

    def started(self, child):
        """Waits for `child`'s turn, just before its command starts."""
        self.until("it never started", lambda: child.poll() is not None or list(self.turns.glob(f"{child.pid}.cap")))
        self.assertIsNone(child.poll())

    def turn(self, limit=1):
        return capped.Turn(self.turns, 1, 0.1, limit)

    def shown(self, child, what):
        return subprocess.run(["systemctl", "--user", "show", f"tungsten-capped-{child.pid}.scope", "-p", what, "--value"],
                              capture_output=True, text=True).stdout.strip()

    def journal(self, child, since):
        return subprocess.run(["journalctl", "--user", f"--user-unit=tungsten-capped-{child.pid}.scope",
                               f"--since=@{since:.0f}", "-q", "-o", "cat"], capture_output=True, text=True).stdout


class Anywhere(Case):
    def test_the_exit_code_the_log_and_its_end_come_back(self):
        code, out, _ = self.run_one("--tail", "2", "bash", "-c", "for i in 1 2 3 4; do echo line $i; done; echo wrong >&2; exit 7")
        self.assertEqual(code, 7)
        self.assertTrue(out.startswith("line 4\nwrong\ncapped: exit 7 after "), out)
        log, = self.folder.glob("*.log")
        self.assertIn(f"5 lines in {log}", out)
        self.assertEqual(log.read_text(), "line 1\nline 2\nline 3\nline 4\nwrong\n")
        self.assertTrue(self.run_one("--tail", "0", "echo", "unsaid")[1].startswith("capped: exit 0 "))

    def test_arguments_pass_as_they_are_and_a_missing_command_is_127(self):
        self.assertIn("a b|--mem|$HOME", self.run_one("printf", "%s|%s|%s", "a b", "--mem", "$HOME")[1])
        self.assertEqual(self.run_one("no-such-command-here")[0], 127)

    def test_old_logs_go_and_one_still_written_stays(self):
        self.folder.mkdir()
        logs = [self.folder / f"2026010{day}-000000-{day}-x.log" for day in (1, 2, 3)]
        for log in logs:
            log.touch()
            os.utime(log, (0, 0))
        logs[0].touch()  # the oldest by name, written to just now
        with mock.patch.object(capped, "KEPT", 1):
            capped.prune(self.folder)
        self.assertEqual([log.exists() for log in logs], [True, False, True])

    def test_a_console_without_a_character_still_gets_the_exit_code(self):
        code, out, _ = self.run_one("bash", "-c", "echo 'a → b'; exit 3", PYTHONIOENCODING="cp1252")
        self.assertEqual(code, 3)
        self.assertTrue(out.startswith("a ? b\ncapped: exit 3 "), out)

    def test_a_clean_that_takes_its_log_costs_it_nothing(self):
        code, out, _ = self.run_one("bash", "-c", 'rm -r "$0"; echo cleaned', str(self.folder))
        self.assertEqual(code, 0, out)
        self.assertTrue(out.startswith("cleaned\ncapped: exit 0 "), out)
        self.assertFalse(self.folder.exists())

    def test_it_runs_where_there_is_no_systemd(self):
        with tempfile.TemporaryDirectory() as empty:
            bash = Path(empty) / "bash"
            bash.symlink_to("/bin/bash")
            code, out, _ = self.run_one("bash", "-c", "echo bare; exit 3", PATH=empty)
        self.assertEqual(code, 3)
        self.assertIn("bare", out)


@unittest.skipUnless(SCOPES, "no systemd user scope that holds a cap here")
class Scoped(Case):
    def test_past_its_cap_a_command_ends_alone_and_no_unit_fails(self):
        beside = self.start("--mem", SMALL, "bash", "-c", "sleep 1.5; echo beside")
        begun = time.time() - 1
        child = self.start("--mem", SMALL, sys.executable, "-c", EAT)
        out, _ = child.communicate(timeout=60)
        self.assertEqual(child.returncode, 137)
        self.assertIn(f"past its cap of {SMALL} GB", out)
        self.assertNotIn("survived", out)
        # A unit failed for memory is what a desktop shows its user. The journal says so of one that is
        # gone, which `systemctl show` calls a success whatever became of it.
        self.until("the journal never named the kill", lambda: "OOM killer" in self.journal(child, begun))
        self.assertNotIn("Failed with result", self.journal(child, begun))
        out, _ = beside.communicate(timeout=60)
        self.assertEqual(beside.returncode, 0)
        self.assertIn("beside", out)

    def test_a_command_that_goes_on_past_a_killed_child_is_no_pass(self):
        code, out, _ = self.run_one("--mem", SMALL, "bash", "-c", f'{sys.executable} -c "$0"; echo went on', EAT)
        self.assertIn("went on", out)
        self.assertEqual(code, 137)
        self.assertIn(f"past its cap of {SMALL} GB", out)

    def test_a_count_of_kills_that_cannot_be_read_is_no_pass(self):
        code, out, _ = self.run_one("chmod", "a-w", str(self.turns))
        self.turns.chmod(0o755)
        self.assertEqual(code, 137)
        self.assertIn("exit 137, its kills unread", out)

    def test_nothing_it_started_outlives_it(self):
        # Stopped, its terminal closed, and done with a child left behind.
        for ending, code, stop in (("wait", 143, signal.SIGTERM), ("wait", 143, signal.SIGHUP), ("exit 0", 0, None)):
            said = self.temp / f"pid-{stop}"
            child = self.start("bash", "-c", f'sleep 300 & echo $! >"$0.new"; mv "$0.new" "$0"; {ending}', str(said))
            self.until("it never started", said.exists)
            if stop:
                child.send_signal(stop)
            child.communicate(timeout=30)
            self.assertEqual(child.returncode, code)
            self.assertFalse(Path(f"/proc/{said.read_text().strip()}").exists(), stop)
            self.assertEqual(self.turn().promised(), 0.0)

    def test_a_stop_while_it_starts_leaves_no_scope(self):
        for wait in (0.0, 0.004, 0.01, 0.02, 0.04):
            child = self.start("bash", "-c", "sleep 300 & sleep 300")
            self.started(child)
            time.sleep(wait)
            child.terminate()
            child.communicate(timeout=30)
            self.assertIn(child.returncode, (143, -15), wait)
            self.assertEqual(self.shown(child, "ActiveState"), "inactive", wait)
            self.assertEqual(self.turn().promised(), 0.0, wait)

    def test_what_runs_on_keeps_its_cap_promised(self):
        child = self.start("--mem", "0.25", "sleep", "300")
        self.started(child)
        self.until("its scope never came", lambda: self.shown(child, "ActiveState") == "active")
        child.kill()  # nothing it could answer
        child.communicate(timeout=30)
        self.assertEqual(self.turn().promised(), 0.25)
        subprocess.run(["systemctl", "--user", "stop", f"tungsten-capped-{child.pid}.scope"], check=True)
        self.assertEqual(self.turn().promised(), 0.0)

    def test_room_that_comes_after_its_wait_is_not_taken(self):
        for limit, taken in ((0.05, False), (30, True)):
            turn = self.turn(limit)
            with (mock.patch.object(capped.Turn, "blocked", side_effect=["busy", None]),
                  contextlib.redirect_stderr(io.StringIO()) as said):
                self.assertEqual(turn.take(), taken)
            self.assertIn("waiting, busy", said.getvalue())
            if turn.held:
                turn.held.close()

    def test_cargo_gets_four_jobs_unless_told(self):
        self.assertTrue(self.run_one("printenv", "CARGO_BUILD_JOBS")[1].startswith("4\n"))
        self.assertTrue(self.run_one("printenv", "CARGO_BUILD_JOBS", CARGO_BUILD_JOBS="2")[1].startswith("2\n"))

    def test_a_command_waits_its_turn_and_gives_up_after_its_wait(self):
        big = str(capped.memory("MemTotal"))
        first = self.start("--mem", big, "sleep", "3")  # alone, it starts whatever its cap
        self.started(first)
        code, _, err = self.run_one("--mem", big, "--wait", "0.01", "echo", "never")
        self.assertEqual(code, capped.GAVE_UP)
        self.assertIn("GB of caps are running", err)
        code, out, _ = self.run_one("--mem", big, "echo", "second")
        self.assertEqual(code, 0)
        self.assertIsNotNone(first.poll())
        first.communicate()
        # A command inside a capped one takes no second turn.
        self.assertIn("inner", self.run_one("--mem", big, *self.tool(), "--mem", big, "echo", "inner")[1])


if __name__ == "__main__":
    unittest.main()
