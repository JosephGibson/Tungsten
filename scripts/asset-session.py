#!/usr/bin/env python3
"""An asset session's measures from its Claude Code transcript, a plan's
weighted units, and a review's rounds (stdlib only; it reads transcripts and
review records and writes nothing).

  asset-session.py --session ID [--page REGEX] [--dir DIR]
  asset-session.py --plan TOPIC [--dir DIR]
  asset-session.py --review FOLDER

Transcripts sit in ~/.claude/projects/<slug>/, the slug being this checkout's
resolved path with each character outside [A-Za-z0-9] as '-' (the rule of
check-agent-context.py); --dir names another folder.

--session takes a session ID or a prefix of one and prints, for its main thread:
active hours (a gap over 15 minutes counted as 15), model calls (distinct message
IDs) and output tokens; the tools' time and the model's share of the active time;
the characters written by kind and the scripts written by hand under a review
folder (a folder named `review` or ending in `-review`); and the first review
page, the first assistant text that links one (`review.html`, an `index.html`
under a review folder, or a 127.0.0.1 URL as `tungsten asset review --serve`
prints it; --page names another), with its minute, calls and output tokens, then
the owner's prompts after it. Each subagent's transcript follows: its calls,
output tokens, characters written by kind and review scripts written by hand,
then the session's calls, output tokens and characters written with its
subagents, as a trial that draws through subagents writes. These are the roadmap
redo's §5.14 baseline measures, which 8.16's retake reads again (D-334).

--plan sums the weighted units (per token: input 1, cache write 1.25, cache read
0.1, output 5; each message ID once) of every session whose first prompt names
docs/plans/<topic>.md, its subagents' transcripts included: a row a session, then
the total.

--review reads the review.json of a `tungsten asset review` folder and prints
each round: per family, its items, its checks passed and missed with the misses
by check, the look's read and missed (`--look`), and the owner's notes taken on
the round by item; a note naming no family's item follows the families. 8.4's
retake quotes it beside the session's measures.
"""

import argparse
import json
import re
import sys
from datetime import datetime
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
GAP = 900.0
SCRIPT_EXT = (".py", ".sh", ".js")
WEIGHTS = (
    ("input_tokens", 1.0),
    ("cache_creation_input_tokens", 1.25),
    ("cache_read_input_tokens", 0.1),
    ("output_tokens", 5.0),
)
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1[^\n]*\n(.*?)\n[ \t]*\2(?=\s|$)", re.S)
TEE = re.compile(r"\btee\s+(?:-\S+\s+)*(['\"]?)([^\s'\"<>|;&]+)\1")
CAT = re.compile(r"\bcat\b[^|;&]*?(?<![0-9&])>>?\s*(['\"]?)([^\s'\"<>|;&]+)\1")
TOKEN = re.compile(r"[^\s()\[\]<>`'\"]+")
SERVED = re.compile(r"https?://127\.0\.0\.1[:/]")


def transcripts_dir(root: Path, home: Path) -> Path:
    slug = re.sub(r"[^A-Za-z0-9]", "-", str(root.resolve()))
    return home / ".claude" / "projects" / slug


def ts(s: str) -> datetime:
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def load(path: Path) -> list:
    lines = []
    with open(path, errors="replace") as f:
        for raw in f:
            try:
                o = json.loads(raw)
            except ValueError:
                continue
            if isinstance(o, dict):
                lines.append(o)
    return lines


def blocks(o: dict) -> list:
    c = (o.get("message") or {}).get("content")
    return [b for b in c if isinstance(b, dict)] if isinstance(c, list) else []


def human_text(o: dict):
    """A human prompt's text, or None for tool results, meta lines and summaries."""
    if o.get("type") != "user" or o.get("isMeta") or o.get("isCompactSummary"):
        return None
    c = (o.get("message") or {}).get("content")
    if isinstance(c, list):
        if any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c):
            return None
        c = "\n".join(b.get("text", "") for b in c if isinstance(b, dict) and b.get("type") == "text")
    txt = c if isinstance(c, str) else ""
    txt = re.sub(r"<ide_[a-z_]+>.*?</ide_[a-z_]+>\s*", "", txt, flags=re.S).strip()
    if txt.startswith(("<command-name>", "<command-message>")):
        name = re.search(r"<command-name>(.*?)</command-name>", txt, re.S)
        args = re.search(r"<command-args>(.*?)</command-args>", txt, re.S)
        txt = " ".join(m.group(1).strip() for m in (name, args) if m)
    skip = ("<local-command", "<command-", "<system-reminder>", "<task-notification>", "Caveat:", "[Request interrupted")
    return None if not txt or txt.startswith(skip) else txt


def in_review_folder(path: str) -> bool:
    return any(p == "review" or p.endswith("-review") for p in PurePosixPath(path).parts[:-1])


def heredoc_writes(cmd: str) -> list:
    """(path, characters) for each heredoc a command writes with `cat >` or `tee`."""
    found = []
    for m in HEREDOC.finditer(cmd):
        line = cmd[cmd.rfind("\n", 0, m.start()) + 1 : m.start() + len(m.group(0).split("\n", 1)[0])]
        target = TEE.search(line) or CAT.search(line)
        if target:
            found.append((target.group(2), len(m.group(3))))
    return found


def kind(path: str) -> str:
    path = path if path.startswith("/") else "/" + path
    if in_review_folder(path):
        ext = PurePosixPath(path).suffix.lower()
        return "review:script" if ext in SCRIPT_EXT else "review:page" if ext == ".html" else "review:other"
    if re.search(r"/tools/families/[^/]+\.json$", path):
        return "family"
    if re.search(r"/tools/[^/]+\.py$", path):
        return "generator"
    if "/scratchpad/" in path or path.startswith("/tmp/"):
        return "scratch"
    if "/docs/plans/" in path:
        return "plan"
    return "other"


def links_page(text: str, page) -> bool:
    if page is not None:
        return page.search(text) is not None
    if "review.html" in text or SERVED.search(text):
        return True
    return any(t.endswith("index.html") and in_review_folder(t) for t in TOKEN.findall(text))


def weighted(usage: dict) -> float:
    return sum(w * (usage.get(k) or 0) for k, w in WEIGHTS)


def first_prompt(path: Path):
    """The session's first human prompt, reading no further than it."""
    with open(path, errors="replace") as f:
        for raw in f:
            if '"user"' not in raw:
                continue
            try:
                o = json.loads(raw)
            except ValueError:
                continue
            h = human_text(o) if isinstance(o, dict) and not o.get("isSidechain") else None
            if h is not None:
                return h
    return None


def session_file(folder: Path, sid: str) -> Path:
    found = sorted(folder.glob(f"{sid}*.jsonl"))
    if len(found) != 1:
        sys.exit(f"asset-session: {len(found)} transcripts match {sid!r} in {folder}")
    return found[0]


def subagent_files(path: Path) -> list:
    return sorted((path.parent / path.stem).glob("subagents/**/*.jsonl"))


def writes_of(uses) -> list:
    """(path, characters, how) for each write among tool uses (time, name, input), in time order."""
    writes = []
    for _, name, inp in sorted(uses, key=lambda u: u[0]):
        if name == "Write":
            writes.append((inp.get("file_path", ""), len(inp.get("content") or ""), name))
        elif name == "Edit":
            writes.append((inp.get("file_path", ""), len(inp.get("new_string") or ""), name))
        elif name == "MultiEdit":
            n = sum(len(e.get("new_string") or "") for e in inp.get("edits") or [])
            writes.append((inp.get("file_path", ""), n, name))
        elif name == "NotebookEdit":
            writes.append((inp.get("notebook_path", ""), len(inp.get("new_source") or ""), name))
        elif name == "Bash":
            for p, n in heredoc_writes(inp.get("command") or ""):
                writes.append((p, n, "heredoc"))
    return writes


def kinds_of(writes) -> dict:
    """The characters written, by kind."""
    found = {}
    for p, n, _ in writes:
        found[kind(p)] = found.get(kind(p), 0) + n
    return found


def hand_scripts(writes) -> dict:
    """Each review script written by hand: its path to [characters, hows]."""
    scripts = {}
    for p, n, how in writes:
        if kind(p) == "review:script":
            scripts.setdefault(p, [0, []])
            scripts[p][0] += n
            scripts[p][1].append(how)
    return scripts


def subagent(path: Path) -> tuple:
    """A subagent's calls (its message IDs, a synthetic line's aside), output tokens and writes."""
    ids, uses = {}, {}
    for o in load(path):
        if o.get("type") != "assistant" or not o.get("timestamp"):
            continue
        m = o.get("message") or {}
        if m.get("id") and m.get("model") != "<synthetic>":
            ids[m["id"]] = max(ids.get(m["id"], 0), (m.get("usage") or {}).get("output_tokens") or 0)
        for b in blocks(o):
            if b.get("type") == "tool_use":
                uses[b.get("id") or id(b)] = (ts(o["timestamp"]), b.get("name"), b.get("input") or {})
    return len(ids), sum(ids.values()), writes_of(uses.values())


def script_key(path: str) -> str:
    """A review script's path from its review folder down, one key however a write named it."""
    parts = PurePosixPath(path).parts
    at = max(i for i, p in enumerate(parts[:-1]) if p == "review" or p.endswith("-review"))
    return "/".join(parts[at:])


def measure(path: Path, page, out) -> None:
    lines = load(path)
    main = [o for o in lines if o.get("type") in ("user", "assistant") and not o.get("isSidechain") and o.get("timestamp")]
    if not main:
        sys.exit(f"asset-session: {path.name} has no main-thread lines")
    times = sorted(ts(o["timestamp"]) for o in main)
    start, end = times[0], times[-1]

    def active(until) -> float:
        total, prev = 0.0, None
        for t in times:
            if t > until:
                break
            if prev is not None:
                total += min((t - prev).total_seconds(), GAP)
            prev = t
        return total

    calls = {}  # message ID -> [first timestamp, output tokens]
    uses, results = {}, {}
    for o in main:
        t = ts(o["timestamp"])
        if o["type"] == "assistant":
            m = o.get("message") or {}
            n = (m.get("usage") or {}).get("output_tokens") or 0
            if not m.get("id") or m.get("model") == "<synthetic>":
                continue
            c = calls.setdefault(m["id"], [t, n])
            c[1] = max(c[1], n)
        for b in blocks(o):
            if o["type"] == "assistant" and b.get("type") == "tool_use":
                uses[b.get("id") or id(b)] = (t, b.get("name"), b.get("input") or {})
            elif o["type"] == "user" and b.get("type") == "tool_result":
                results.setdefault(b.get("tool_use_id"), t)
    total_out = sum(c[1] for c in calls.values())

    def calls_until(t) -> int:
        return sum(1 for c in calls.values() if c[0] <= t)

    def out_until(t) -> int:
        return sum(c[1] for c in calls.values() if c[0] <= t)

    # Tool calls as intervals, each clipped as a gap is and merged, so parallel calls count once.
    tools, span = 0.0, None
    for a, b in sorted((t0, min((results[k] - t0).total_seconds(), GAP)) for k, (t0, _, _) in uses.items() if k in results):
        b = a.timestamp() + b
        if span and a.timestamp() <= span[1]:
            span[1] = max(span[1], b)
        else:
            tools += span[1] - span[0] if span else 0.0
            span = [a.timestamp(), b]
    tools += span[1] - span[0] if span else 0.0
    act = active(end)

    writes = writes_of(uses.values())  # (path, chars, how)
    by_kind = kinds_of(writes)
    written = sum(by_kind.values())
    scripts = hand_scripts(writes)

    link = None
    for o in main:
        if o["type"] == "assistant":
            text = next((b.get("text", "") for b in blocks(o) if b.get("type") == "text" and links_page(b.get("text", ""), page)), None)
            if text is not None:
                link = (ts(o["timestamp"]), text)
                break
    humans = [(ts(o["timestamp"]), h) for o in main for h in [human_text(o)] if h is not None]
    subs = [(f.name, *subagent(f)) for f in subagent_files(path)]

    print(f"session: {path.stem}", file=out)
    print(f"active: {act / 3600:.2f} h ({act / 3600:.3f}; a gap over 15 min counted as 15), "
          f"wall {(end - start).total_seconds() / 3600:.2f} h", file=out)
    print(f"model calls: {len(calls):,}; output tokens: {total_out:,}", file=out)
    share = 100.0 * (act - tools) / act if act else 0.0
    print(f"tools: {tools / 60:.1f} min over {len(uses)} uses; the model's share of the active time: {share:.1f} %", file=out)
    print(f"characters written: {written:,}", file=out)
    for k, n in sorted(by_kind.items(), key=lambda kv: -kv[1]):
        print(f"  {k:14s} {n:9,}  {100.0 * n / written if written else 0:5.1f} %", file=out)
    print(f"review scripts written by hand: {len(scripts)}", file=out)
    for p, (n, hows) in scripts.items():
        print(f"  {p}: {n:,} chars ({', '.join(hows)})", file=out)
    every, keys = dict(by_kind), {script_key(p) for p in scripts}
    for name, n, o_, sub_writes in subs:
        kinds, made = kinds_of(sub_writes), hand_scripts(sub_writes)
        for k, c in kinds.items():
            every[k] = every.get(k, 0) + c
        shares = ", ".join(f"{k} {c:,}" for k, c in sorted(kinds.items(), key=lambda kv: -kv[1]))
        print(f"subagent {name}: {n} calls, {o_:,} output tokens; {sum(kinds.values()):,} characters written"
              f"{f' ({shares})' if shares else ''}; review scripts written by hand: {len(made)}", file=out)
        for p, (c, hows) in made.items():
            print(f"  {p}: {c:,} chars ({', '.join(hows)})", file=out)
        keys |= {script_key(p) for p in made}
    if subs:
        whole = sum(every.values())

        def share(*ks) -> float:
            return 100.0 * sum(every.get(k, 0) for k in ks) / whole if whole else 0.0

        print(f"with its subagents: model calls {len(calls) + sum(s[1] for s in subs):,}; "
              f"output tokens {total_out + sum(s[2] for s in subs):,}; characters written {whole:,}, "
              f"review scripts {share('review:script'):.1f} %, other review files "
              f"{share('review:page', 'review:other'):.1f} %; review scripts written by hand: {len(keys)}", file=out)
    if link is None:
        print("first review page: none", file=out)
    else:
        t = link[0]
        print(f"first review page: {active(t) / 60:.1f} min active ({(t - start).total_seconds() / 60:.1f} min from the start), "
              f"after {calls_until(t):,} calls and {out_until(t):,} output tokens "
              f"({100.0 * out_until(t) / total_out if total_out else 0:.0f} % of the session's)", file=out)
        print("  " + link[1][:300].replace("\n", " / "), file=out)
    print(f"owner's prompts: {len(humans)}", file=out)
    for t, h in humans:
        if link is not None and t > link[0]:
            print(f"  after the page, +{(t - link[0]).total_seconds() / 60:.1f} min: {h[:300]!r}", file=out)


def plan_rows(folder: Path, needle: str) -> list:
    """(first timestamp, session, weighted units, calls, first prompt) a session."""
    rows = []
    for path in sorted(folder.glob("*.jsonl")):
        prompt = first_prompt(path)
        if prompt is None or needle not in prompt:
            continue
        lines = load(path)
        seen = {}
        for f in [path] + subagent_files(path):
            for o in lines if f == path else load(f):
                m = o.get("message") or {}
                u = m.get("usage")
                if o.get("type") == "assistant" and isinstance(u, dict) and m.get("id"):
                    seen[m["id"]] = max(seen.get(m["id"], 0.0), weighted(u))
        first = min((o["timestamp"] for o in lines if o.get("timestamp")), default="")
        rows.append((first, path.stem, sum(seen.values()), len(seen), prompt))
    return sorted(rows)


def plan(folder: Path, topic: str, out) -> None:
    needle = f"docs/plans/{topic}.md"
    rows = plan_rows(folder, needle)
    for first, stem, units, n, prompt in rows:
        print(f"{stem[:8]}  {first[:16]}  {units / 1e6:8.2f}M  {n:6,} calls  {prompt[:70]!r}", file=out)
    total = sum(r[2] for r in rows)
    print(f"total: {total / 1e6:.2f}M weighted units over {len(rows)} sessions naming {needle}", file=out)


def review(folder: Path, out) -> None:
    """Each round of the review in `folder`, from its review.json."""
    path = folder / "review.json"
    try:
        lines = review_lines(json.loads(path.read_text(encoding="utf-8"))["rounds"])
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as e:
        sys.exit(f"asset-session: no review record at {path}: {e!r}")
    for line in lines:
        print(line, file=out)


def review_lines(rounds: list) -> list:
    """The measure's lines for a review record's rounds; a note goes under the
    first family with its item, or after the families."""
    lines = []
    for r in rounds:
        families = r.get("families") or {}
        look = r.get("look")
        notes = r.get("notes") or []
        lines.append(f"round {r.get('round')}: {', '.join(families) or 'no family'}")
        placed = set()
        for name, family in families.items():
            entries = set(family.get("entries") or [])
            parts = [f"{len(entries)} item{'' if len(entries) == 1 else 's'}"]
            checks = family.get("checks")
            if checks is not None:
                by = {}
                for miss in checks.get("misses") or []:
                    check = miss.split(" ", 1)[0]
                    by[check] = by.get(check, 0) + 1
                missed = f"{checks.get('missed', 0)} missed"
                if by:
                    missed += " (" + ", ".join(f"{c} {n}" for c, n in sorted(by.items())) + ")"
                parts.append(f"checks {checks.get('passed', 0)} passed, {missed}")
            if look is not None:
                read = [item for item in look.get("items") or [] if item.get("id") in entries]
                parts.append(f"look {len(read)} read, {sum(1 for item in read if item.get('miss'))} missed")
            lines.append(f"  {name}: {'; '.join(parts)}")
            for i, note in enumerate(notes):
                if i not in placed and note.get("id") in entries:
                    placed.add(i)
                    lines.append(f"    note {note_text(note)}")
        lines.extend(f"  note {note_text(note)}" for i, note in enumerate(notes) if i not in placed)
    return lines


def note_text(note: dict) -> str:
    """A note as the measure prints it: `<id>: <note>`, its answer after."""
    text = f"{note.get('id') or '(the round)'}: {note.get('note', '')}"
    if note.get("answer"):
        text += f" (answer: {note['answer']})"
    return text.replace("\n", " / ")


def main(argv=None, out=sys.stdout) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    what = ap.add_mutually_exclusive_group(required=True)
    what.add_argument("--session", help="a session ID or a prefix of one")
    what.add_argument("--plan", help="a plan's topic: docs/plans/<topic>.md")
    what.add_argument("--review", type=Path, help="a review's folder, holding review.json")
    ap.add_argument("--page", help="a regex for the first review page's link")
    ap.add_argument("--dir", type=Path, help="the transcripts' folder")
    a = ap.parse_args(argv)
    if a.page and not a.session:
        ap.error("--page goes with --session")
    if a.review:
        if a.dir:
            ap.error("--dir goes with --session or --plan")
        review(a.review, out)
        return 0
    folder = a.dir or transcripts_dir(ROOT, Path.home())
    if not folder.is_dir():
        sys.exit(f"asset-session: no transcripts folder {folder}")
    if a.session:
        measure(session_file(folder, a.session), re.compile(a.page) if a.page else None, out)
    else:
        plan(folder, a.plan, out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
