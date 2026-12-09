#!/usr/bin/env python3
"""Stop hook for unattended (headless chain) sessions: inert unless `TUNGSTEN_UNATTENDED=1`.

Then uncommitted work (a tracked file that differs from HEAD, a staged new file or an untracked
one) or a failing `cargo fmt --all -- --check` blocks the stop once: exit 2 with the reason and
what to do on stderr, which Claude Code hands back to the model. A stop the hook already sent back
(`stop_hook_active`) passes, and so does any internal error. Claude Code runs it as
`python3 -I -B "$CLAUDE_PROJECT_DIR"/scripts/claude/stop-check.py`. Standard library only.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

GIT_TIMEOUT = 10
FMT_TIMEOUT = 100  # with three git calls, inside the settings' 150 s hook timeout


def paths(root, *args):
    result = subprocess.run(["git", *args], cwd=root, capture_output=True, timeout=GIT_TIMEOUT)
    if result.returncode != 0:
        return []
    return [p.decode(errors="replace") for p in result.stdout.split(b"\0") if p]


def shown(items):
    return ", ".join(items[:10]) + (f" and {len(items) - 10} more" if len(items) > 10 else "")


def reasons(root):
    out = []
    changed = paths(root, "diff", "--name-only", "-z", "--diff-filter=MDT", "HEAD", "--")
    added = paths(root, "diff", "--name-only", "-z", "--diff-filter=A", "HEAD", "--")
    untracked = paths(root, "ls-files", "--others", "--exclude-standard", "-z")
    parts = [f"{label}: {shown(items)}" for label, items in
             (("modified or deleted", changed), ("added", added), ("untracked", untracked)) if items]
    if parts:
        out.append("uncommitted work (" + "; ".join(parts) + "). Commit this session's changes as their step on "
                   "the current branch (`git add <paths>`, then `git commit`; no new branch). Undo a change this "
                   "session made and does not keep with `git show HEAD:<path> > <path>` for a modified or deleted "
                   "file, or by deleting a file it created. Leave anything that predates the session as it is and "
                   "name it in the hand-off")
    if (root / "Cargo.toml").is_file():
        fmt = subprocess.run(["cargo", "fmt", "--all", "--", "--check"], cwd=root, capture_output=True,
                             timeout=FMT_TIMEOUT)
        if fmt.returncode != 0:
            out.append("`cargo fmt --all -- --check` fails: run `cargo fmt --all` and commit the result")
    return out


def main():
    try:
        if os.environ.get("TUNGSTEN_UNATTENDED") != "1":
            return 0
        data = json.loads(sys.stdin.read() or "{}")
        if not isinstance(data, dict) or data.get("stop_hook_active"):
            return 0
        root = Path(os.environ.get("CLAUDE_PROJECT_DIR") or data.get("cwd") or os.getcwd())
        found = reasons(root)
        if found:
            sys.stderr.write("Not finished (unattended stop check): " + "; ".join(found) + ".\n")
            return 2
    except BaseException:
        return 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
