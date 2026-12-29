#!/usr/bin/env python3
"""How a phase's steps were built, from its sessions' transcripts (`just session-review`).

  session-review.py --since DATE [--until DATE] [--sessions] [--phase FOLDER] [--dir DIR]

One row a step: its sessions and their subagents; their cost in weighted tokens
(asset-session.py's weights) and its share; `plan`, the share of that cost in the sessions whose
first prompt opens with "Write the plan" or "Rewrite <file>.md", their subagents with them; the
text a call brought back, in tokens of four characters, and the share of it in outputs over 16,000
characters; compactions an active hour (a pause counts five minutes at most); builds typed into a
scope by hand, and through `just capped`; commands the push guard refused; and outputs cut to a
file, with the later calls that name one. Then what was refused and the phase's forced-change log
by status. Calls, text and hours are the sessions' own; a subagent adds to the cost and to the
counts after the hours.

A session belongs to the step whose plan its first prompt names (`<phase>/<topic>.md`, by the
roadmap's `- **Plan:**` lines), else to the first `step <N>` of a prompt that names the phase's
folder, else to `other`; and to the dates by its first line, UTC days, `--until`'s own left out.
`--sessions` adds a row a session. It prints numbers and the first 60 characters of a prompt,
reads transcripts alone and writes nothing. What was made twice and what the owner played it
can't see. Standard library only.
"""

import argparse
import collections
import importlib.util
import json
import multiprocessing
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("asset_session", ROOT / "scripts/asset-session.py")
transcripts = importlib.util.module_from_spec(spec)
spec.loader.exec_module(transcripts)

PAUSE = 300.0  # seconds, the most a pause counts as active
LONG = 16000  # characters: .claude/settings.json's `bashOutputMaxChars`
# How a plan session's first prompt opens, past a paste's tag and the skill's name.
PLANS = re.compile(r"(?:<pasted_content[^>]*>\s*)?(?:Use the tungsten-plan skill\.\s*)?(?:Write the plan|Rewrite \S+\.md)\b")
PLAN = re.compile(r"^### Step (\w+):[^\n]*\n\n- \*\*Plan:\*\* `(?:[\w/]*/)?([\w-]+?)(?:\.md)?`", re.M)
PUSH = re.compile(r"git push(?:2>&1|[^\n;&|])*")
HEREDOC = re.compile(r"(?<!<)<<-?[ \t]*(?:([\"'])([^\n]+?)\1|\\?([\w.-]+))([^\n]*)\n.*?^[ \t]*(?:\2|\3)[ \t]*$", re.S | re.M)
ASIDE = re.compile(r"\\.|'[^']*'|\"(?:\\.|[^\"\\])*\"|(?<!\S)#[^\n]*", re.S)  # an escape, a quoted text, a comment
# Where a shell takes a command: a line's start, or past `;`, `&`, `|`, `(` or `{`, then words such as `if` or `A=1`.
TAKES = (r"(?:^|[;&|({])\s*(?:(?:!|if|elif|then|else|while|until|do|time|nohup|exec|env|sudo|timeout \S+)\s+"
         r"|\w+=\S*\s+)*")
SCOPED, CAPPED = r"systemd-run\s+-", r"just capped\s+\S"
READERS = ("Bash", "Read", "Grep")
OWN = ("chars", "long", "compactions", "active", "calls")  # counted in a session's own thread
ALL = ("cost", "plan", "scopes", "capped", "refused", "cut", "reread")


def bare(command):
    """`command` without what it only carries: a heredoc's text, a quoted text, a comment."""
    return ASIDE.sub(lambda found: " " if found[0] == "\\\n" else "''", HEREDOC.sub(r"\4\n", command))


def typed(command, what):
    """How often `command` runs `what`. A search, a note or a script it writes names it for nothing;
    a name that keeps it to run from (`R="systemd-run -..."`) counts once."""
    kept = re.sub(rf"\b\w+=([\"'])({what}.*?)\1", r"; \2", command, flags=re.S)
    return len(re.findall(TAKES + what, bare(kept), re.M))


def text_of(content):
    if isinstance(content, str):
        return content
    return "".join(b.get("text", "") for b in content or [] if isinstance(b, dict))


def scan(path):
    """One transcript's numbers."""
    row, usage, calls, saved = collections.Counter(), {}, {}, set()
    pushes, first, last = collections.Counter(), None, None
    for line in transcripts.load(Path(path)):
        if line.get("timestamp"):
            now = transcripts.ts(line["timestamp"]).timestamp()
            first = first or now
            if last and now > last:
                row["active"] += min(now - last, PAUSE)
            last = max(last or now, now)
        row["compactions"] += line.get("subtype") == "compact_boundary"
        message = line.get("message") or {}
        if line.get("type") == "assistant":
            if message.get("id") and isinstance(message.get("usage"), dict):
                cost = transcripts.weighted(message["usage"])
                usage[message["id"]] = max(usage.get(message["id"], 0.0), cost)
            for use in transcripts.blocks(line):
                if use.get("type") != "tool_use" or use["id"] in calls:
                    continue  # a streamed message repeats its blocks
                given = use.get("input") or {}
                command = given.get("command", "") if use.get("name") == "Bash" else ""
                calls[use["id"]] = command
                row["scopes"] += typed(command, SCOPED)
                row["capped"] += typed(command, CAPPED)
                row["reread"] += use.get("name") in READERS and any(name in json.dumps(given) for name in saved)
        elif line.get("type") == "user":
            for result in transcripts.blocks(line):
                if result.get("type") != "tool_result":
                    continue
                text = text_of(result.get("content"))
                row["chars"] += len(text)
                row["long"] += len(text) if len(text) > LONG else 0
                if result.get("is_error") and "Agents push only" in text:
                    row["refused"] += 1
                    push = PUSH.search(bare(calls.get(result.get("tool_use_id"), "")))
                    pushes[push[0].strip()[:60] if push else "no push, a text that names one"] += 1
                kept = re.search(r"saved to: (\S+)", text) if "<persisted-output>" in text[:200] else None
                if kept:
                    row["cut"] += 1
                    saved.add(Path(kept[1]).name)
    row["calls"], row["cost"] = len(usage), sum(usage.values())
    return first, row, pushes


def step_of(prompt, phase, plans):
    """The phase's step a first prompt is about. Another plan numbers steps of its own, so a bare
    `step <N>` counts only beside the phase's folder."""
    for topic in re.findall(re.escape(phase) + r"/([\w-]+)\.md", prompt):
        if topic in plans:
            return plans[topic]
    named = re.search(r"\bstep (\d+[a-z]?)\b", prompt, re.I) if phase in prompt else None
    return named[1] if named else "other"


def day(text):
    """A UTC day's first second."""
    return transcripts.ts(text + "T00:00:00Z").timestamp()


def order(step):
    number = re.match(r"\d+", step)
    return (number is None, int(number[0]) if number else 0, step)


def shown(name, q, total, sessions, subagents):
    hours = q["active"] / 3600
    return (f"{name:6}{sessions:9}{subagents:6}{q['cost'] / 1e6:8.1f}{100 * q['cost'] / max(total, 1):6.1f}%"
            f"{100 * q['plan'] / max(q['cost'], 1):5.0f}%{q['chars'] / 4 / max(q['calls'], 1):9.0f}{100 * q['long'] / max(q['chars'], 1):5.0f}%"
            f"{q['compactions'] / hours if hours else 0:10.2f}{hours:7.1f}"
            f"{q['scopes']:7}{q['capped']:7}{q['refused']:8}{q['cut']:5}{q['reread']:7}")


def main(argv=None, out=sys.stdout):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--since", type=day, required=True, help="a UTC day, 2026-12-17")
    parser.add_argument("--until", type=day, default=float("inf"), help="the day after the last")
    parser.add_argument("--sessions", action="store_true")
    parser.add_argument("--phase", type=Path, default=Path("docs/plans/sexton"), help="its folder, with a roadmap.md")
    parser.add_argument("--dir", type=Path, default=transcripts.transcripts_dir(ROOT, Path.home()))
    args = parser.parse_args(argv)
    if not args.dir.is_dir():
        sys.exit(f"session-review: no transcripts folder {args.dir}")
    phase = args.phase.as_posix()  # as a prompt writes it, no slash at its end
    roadmap = (ROOT / phase / "roadmap.md").read_text(encoding="utf-8")
    plans = {topic: step for step, topic in PLAN.findall(roadmap)}

    mains = [path for path in args.dir.glob("*.jsonl") if path.stat().st_mtime >= args.since]
    files = {str(file): path for path in mains for file in [path, *transcripts.subagent_files(path)]}
    largest = sorted(files, key=lambda file: -Path(file).stat().st_size)
    with multiprocessing.Pool(min(8, max(len(largest), 1))) as pool:
        got = dict(zip(largest, pool.map(scan, largest, chunksize=1)))
    held = {path: (transcripts.first_prompt(path) or "") for path in mains
            if got[str(path)][0] and args.since <= got[str(path)][0] < args.until}

    steps, sessions, subagents = collections.defaultdict(collections.Counter), collections.Counter(), collections.Counter()
    pushes, each = collections.Counter(), collections.defaultdict(collections.Counter)
    for file, path in files.items():
        if path not in held:
            continue
        step, (_, row, refused) = step_of(held[path], phase, plans), got[file]
        own = file == str(path)
        row["plan"] = row["cost"] if PLANS.match(held[path]) else 0
        (sessions if own else subagents)[step] += 1
        for name in ALL + (OWN if own else ()):
            steps[step][name] += row[name]
            each[path][name] += row[name]
        pushes.update(refused)
    total = sum(q["cost"] for q in steps.values())
    print("step   sessions  subs  cost M  share  plan tok/call  long compact/h  hours scopes capped refused  cut reread", file=out)
    for step in sorted(steps, key=order):
        print(shown(step, steps[step], total, sessions[step], subagents[step]), file=out)
    print(shown("all", sum(steps.values(), collections.Counter()), total, sum(sessions.values()), sum(subagents.values())), file=out)
    for form, times in pushes.most_common():
        print(f"refused {times}: {form}", file=out)
    log = roadmap[roadmap.find("## Forced-change log"):]
    states = collections.Counter(re.findall(r"^\| \d+ \| `([a-z ]+)`", log, re.M))
    print("forced-change log: " + ", ".join(f"{n} {state}" for state, n in states.most_common()), file=out)
    if args.sessions:
        for path in sorted(held, key=lambda path: got[str(path)][0]):
            step = step_of(held[path], phase, plans)
            print(f"{path.stem[:8]} {shown(step, each[path], total, 1, len(transcripts.subagent_files(path)))}"
                  f"  {held[path][:60]!r}", file=out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
