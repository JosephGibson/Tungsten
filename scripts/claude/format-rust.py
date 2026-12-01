#!/usr/bin/env python3
"""PostToolUse hook on Edit, Write and MultiEdit: formats an edited `.rs` file inside the project.

Claude Code runs it as `python3 -I -B "$CLAUDE_PROJECT_DIR"/scripts/claude/format-rust.py` with the
hook's JSON on stdin (`tool_input.file_path`). It pipes that file alone through
`rustfmt --edition 2024 --emit stdout` (the project's rustfmt.toml applies; through stdin rustfmt
does not follow `mod` declarations, so no other file changes under the session) and writes the
result back only when it differs. At most 10 s, silent, exit 0 whatever happens, so a syntax error
is left for the compiler to report. Standard library only.
"""

import json
import os
import subprocess
import sys
from pathlib import Path


def target(data):
    path = ((data.get("tool_input") or {}) if isinstance(data, dict) else {}).get("file_path")
    if not isinstance(path, str) or not path.endswith(".rs"):
        return None
    root = Path(os.environ.get("CLAUDE_PROJECT_DIR") or data.get("cwd") or os.getcwd()).resolve()
    file = (root / path).resolve()
    return (root, file) if root in file.parents and file.is_file() else None


def main():
    try:
        found = target(json.loads(sys.stdin.read() or "{}"))
        if found:
            root, file = found
            source = file.read_bytes()
            command = ["rustfmt", "--edition", "2024", "--emit", "stdout"]
            config = next((root / name for name in ("rustfmt.toml", ".rustfmt.toml") if (root / name).is_file()), None)
            if config:
                command += ["--config-path", str(config)]
            result = subprocess.run(command, input=source, cwd=root, capture_output=True, timeout=10)
            if result.returncode == 0 and result.stdout and result.stdout != source:
                file.write_bytes(result.stdout)
    except BaseException:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
