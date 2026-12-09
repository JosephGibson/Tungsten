#!/usr/bin/env python3
"""Status line: `ctx <tokens> <used %> · week <percent> (<age>)`.

Claude Code runs it as `python3 -I -B "$CLAUDE_PROJECT_DIR"/scripts/claude/statusline.py` with the
session's JSON on stdin. The context comes from its `context_window` (`total_input_tokens`,
`used_percentage`); the week from `~/.claude.json`'s `.cachedUsageUtilization` alone, which
`/usage` refreshes, and its age. Nothing else from that file is printed. One line, exit 0
whatever happens. Standard library only.
"""

import json
import os
import sys
import time


def tokens(n):
    return f"{n / 1000:.0f}k" if n >= 1000 else str(n)


def age(seconds):
    if seconds < 3600:
        return f"{int(seconds // 60)}m"
    if seconds < 2 * 86400:
        return f"{int(seconds // 3600)}h"
    return f"{int(seconds // 86400)}d"


def week(home, now):
    try:
        with open(os.path.join(home, ".claude.json")) as fh:
            meter = json.load(fh).get("cachedUsageUtilization") or {}
        percent = meter["utilization"]["seven_day"]["utilization"]
        fetched = meter["fetchedAtMs"] / 1000
        return f"week {percent:.0f}% ({age(max(0.0, now - fetched))})"
    except Exception:
        return "week ?"


def line(data, home, now):
    window = data.get("context_window") if isinstance(data, dict) else None
    window = window if isinstance(window, dict) else {}
    total, used = window.get("total_input_tokens"), window.get("used_percentage")
    if isinstance(total, (int, float)) and isinstance(used, (int, float)):
        context = f"ctx {tokens(total)} {used:.0f}%"
    else:
        context = "ctx ?"
    return f"{context} · {week(home, now)}"


def main():
    try:
        data = json.loads(sys.stdin.read() or "{}")
    except Exception:
        data = {}
    try:
        print(line(data, os.path.expanduser("~"), time.time()))
    except Exception:
        print("ctx ? · week ?")
    return 0


if __name__ == "__main__":
    sys.exit(main())
