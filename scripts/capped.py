#!/usr/bin/env python3
"""Runs one command beside the others without taking the session down (`just capped`).

A build that runs a 20 GB machine out of memory ends whatever shares its systemd scope, an
editor and its agents with it. So the command gets a scope of its own under a memory cap
(`--mem`, 12 GB) and four of cargo's jobs, unless CARGO_BUILD_JOBS says another number. Past the
cap the kernel ends one of its processes and nothing else's, and the command, whatever it goes on
to say, is no pass. It starts once it is its turn: `--free` GB (5) are free now, and the caps
running, from any checkout, leave it room beside 5 GB that none may promise; alone, it starts
whatever its cap. Its whole output goes to a log in target/capped/, whose path, exit code and end
are printed. A wait past `--wait` minutes (30) gives up with 75 and runs nothing. What it leaves
running ends with it, and all of it ends when this is stopped or its terminal closes. Where no
scope holds a cap, and inside another capped command, it runs as it is, logged alike. Standard
library only.
"""

import argparse
import collections
import contextlib
import os
import re
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

try:
    import fcntl
except ImportError:  # Windows: no turns, and no systemd either
    fcntl = None

ROOT = Path(__file__).resolve().parent.parent
MEMINFO = Path("/proc/meminfo")
SPARE = 5.0  # GB of the machine's memory that no cap may promise: the editor's and its agents'
KEPT = 100  # logs, beside every one written to in the last day
INSIDE = "TUNGSTEN_CAPPED"
STOPS = [getattr(signal, name) for name in ("SIGTERM", "SIGINT", "SIGHUP") if hasattr(signal, name)]  # no SIGHUP on Windows
GAVE_UP = 75  # sysexits' EX_TEMPFAIL
HERE = 'IFS=: read -r a b at </proc/self/cgroup; at="/sys/fs/cgroup$at"; '  # the scope a shell runs in
# Around the command, in its scope: as it ends, how many of its processes the kernel ended at the cap,
# in the shell's own words, so that no new process has to fit. Under `OOMPolicy=stop` the scope would
# fail and say so itself, but a desktop shows that to its user as the whole machine running short.
WATCHED = ('"$@"; code=$?; ' + HERE + 'while read -r name count; do [ "$name" != oom_kill ] || echo "$count" >"$0"; '
           'done <"$at/memory.events"; exit $code')


def memory(field):
    """A field of /proc/meminfo in GB, or None where there is none."""
    try:
        found = re.search(rf"^{field}:\s+(\d+) kB", MEMINFO.read_text(), re.M)
    except OSError:
        return None
    return int(found[1]) / 1048576 if found else None


def scope(unit, cap):
    """What runs a command in a scope of its own, `cap` GB of memory its most, a tenth of it in swap."""
    return ["systemd-run", "--user", "--scope", "-q", f"--unit={unit}",
            "--collect",  # or a scope whose command was stopped as it started stays listed as failed
            "--expand-environment=no",  # or systemd fills in the command's own $NAMES
            "-p", f"MemoryMax={int(cap * 1024)}M", "-p", f"MemorySwapMax={int(cap * 1024 / 10)}M",
            "-p", "OOMPolicy=continue", "-p", "TimeoutStopSec=10", "--"]


def scopes():
    """Whether a scope here holds its cap: not in a container, on CI without a user bus, or on an old systemd."""
    if not shutil.which("systemd-run"):
        return False
    asked = subprocess.run([*scope(f"tungsten-capped-{os.getpid()}-asks", 1 / 16), "sh", "-c",
                            HERE + 'cat "$at/memory.max" "$at/memory.events"'], capture_output=True, text=True)
    return asked.stdout.startswith(f"{64 << 20}\n") and "\noom_kill 0\n" in asked.stdout


class Turn:
    """Room among the capped commands running now: a file each in `folder`, holding its cap and
    locked while it or anything it started runs, since they inherit the lock. One waits at a time,
    so a large one is never passed for ever."""

    def __init__(self, folder, cap, free, limit):
        self.folder, self.cap, self.free, self.limit = folder, cap, free, limit
        self.held = None

    def promised(self):
        """The caps of the commands still running; the files of those that ended go."""
        total = 0.0
        for path in self.folder.glob("*.cap"):
            with path.open("a+") as file:
                try:
                    fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    path.unlink(missing_ok=True)
                except BlockingIOError:
                    file.seek(0)
                    total += float(file.read() or 0)
        return total

    def blocked(self):
        """Why it can't start yet, or None; with no other running, its cap is no reason."""
        total, free, promised = memory("MemTotal"), memory("MemAvailable"), self.promised()
        if promised and total and promised + self.cap > total - SPARE:
            return f"{promised:g} GB of caps are running"
        if free is not None and free < self.free:
            return f"{free:.1f} GB are free, not {self.free:g}"
        return None

    def take(self):
        """Waits for room and takes it; False when the wait ran out."""
        self.folder.mkdir(parents=True, exist_ok=True)
        until, said = time.monotonic() + self.limit, None
        with (self.folder / "turn").open("a") as door:
            while said is None or time.monotonic() < until:
                try:
                    fcntl.flock(door, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    why = self.blocked()
                    if why is None:
                        self.held = (self.folder / f"{os.getpid()}.cap").open("w")
                        fcntl.flock(self.held, fcntl.LOCK_EX)
                        self.held.write(f"{self.cap:g}")
                        self.held.flush()
                        return True
                except BlockingIOError:
                    why = "another waits ahead of it"
                if why != said:
                    print(f"capped: waiting, {why}", file=sys.stderr, flush=True)
                    said = why
                time.sleep(max(min(0.5, until - time.monotonic()), 0))
        return False


def run(command, out, report, unit, cap, held):
    """The command's exit code, and what its cap has to add to it. Its output goes to `out`; `unit`
    names its scope, None for none, whose count of kills goes to `report`, and `held` is its turn's file."""
    env = {**os.environ, INSIDE: "1"}
    if unit:
        command, env = [*scope(unit, cap), "sh", "-c", WATCHED, str(report), *command], {"CARGO_BUILD_JOBS": "4", **env}
    child, asked = None, False

    def stop(*_):
        nonlocal asked
        asked = True
        if child:
            child.terminate()

    for name in STOPS:
        signal.signal(name, stop)
    try:
        child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, env=env,
                                 pass_fds=[held.fileno()] if held else [])
        if asked:  # while it was being started
            child.terminate()
        code = child.wait()
    finally:
        if unit:  # what it left running ends with it, a stopped build's compilers among it
            subprocess.run(["systemctl", "--user", "stop", f"{unit}.scope"], capture_output=True)
    code = code if code >= 0 else 128 - code
    if not unit:
        return code, ""
    try:
        kills = int(report.read_text())
    except (OSError, ValueError):
        kills = None
    report.unlink(missing_ok=True)
    # It lost a process, or can't say that it lost none: a 0 is no pass.
    return code or (0 if kills == 0 else 137), (f", past its cap of {cap:g} GB" if kills else "" if code or kills == 0
                                                else ", its kills unread")


def prune(folder):
    """Leaves the newest logs, and any written to in the last day, as a running command's is."""
    for old in sorted(folder.glob("*.log"))[:-KEPT]:
        with contextlib.suppress(OSError):  # another command may have just taken it
            if time.time() - old.stat().st_mtime > 86400:
                old.unlink()


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0], usage="just capped [--mem GB] [--free GB] "
                                     "[--wait MINUTES] [--tail LINES] <command> [argument ...]")
    parser.add_argument("--mem", type=float, default=12.0)
    parser.add_argument("--free", type=float, default=5.0)
    parser.add_argument("--wait", type=float, default=30.0)
    parser.add_argument("--tail", type=int, default=30)
    parser.add_argument("--folder", type=Path, default=ROOT / "target/capped", help=argparse.SUPPRESS)
    parser.add_argument("--turns", type=Path, help=argparse.SUPPRESS)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        parser.error("no command")
    sys.stdout.reconfigure(errors="replace")  # a console without a character of the log's still gets the exit code
    if shutil.which(command[0]) is None:  # systemd-run's own exit for it is 1
        print(f"capped: no command {command[0]!r}", file=sys.stderr)
        return 127
    capped = os.environ.get(INSIDE) is None and scopes()
    # The user's own runtime folder: one count for every checkout, and out of `cargo clean`'s reach.
    runtime = os.environ.get("XDG_RUNTIME_DIR")
    turns = args.turns or (Path(runtime) / "tungsten-capped" if runtime else args.folder)
    turn = Turn(turns, args.mem, args.free, args.wait * 60) if capped and fcntl else None
    if turn and not turn.take():
        print(f"capped: no room in {args.wait:g} minutes, not run", file=sys.stderr)
        return GAVE_UP
    args.folder.mkdir(parents=True, exist_ok=True)
    prune(args.folder)
    name = re.sub(r"[^\w.]+", "-", " ".join(Path(command[0]).name.split() + command[1:]))[:48].strip("-")
    log = args.folder / f"{time.strftime('%Y%m%d-%H%M%S')}-{os.getpid()}-{name}.log"
    begun, unit = time.monotonic(), f"tungsten-capped-{os.getpid()}" if capped else None
    count, last = 0, collections.deque(maxlen=max(args.tail, 0))
    # Both opened now: a clean while it runs takes the log's name away, and not what is in it.
    with log.open("wb") as out, log.open(encoding="utf-8", errors="replace") as lines:
        code, end = run(command, out, turns / f"{os.getpid()}.kills", unit, args.mem, turn.held if turn else None)
        for count, line in enumerate(lines, 1):
            last.append(line.rstrip("\n")[:400])
    print("".join(f"{line}\n" for line in last), end="")
    print(f"capped: exit {code}{end} after "
          f"{time.monotonic() - begun:.0f} s, {count} lines in {log.relative_to(ROOT) if log.is_relative_to(ROOT) else log}")
    return code


if __name__ == "__main__":
    sys.exit(main())
