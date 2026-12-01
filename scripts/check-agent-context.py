#!/usr/bin/env python3
"""Check agent instruction budgets, navigation links and shared-skill symlinks.

Prints repo-byte totals for the root and render instruction sets. They are file
sizes, not token counts and not total session context (client system prompts
and user settings are excluded). Claude Code's memory index for this checkout,
~/.claude/projects/<slug>/memory/MEMORY.md, is held to its cap when it exists
and reads "none" when it does not, as in CI. Links into the deleted records'
folders (docs/plans/archive/, docs/plans/1.0/; D-314) are left unresolved. Standard library only.

Usage: check-agent-context.py [--root DIR] [--self-test]
"""

import argparse
import os
import re
import sys
import tempfile
from pathlib import Path

# The deleted records' folders (D-314), whose last commit keeps them.
HISTORICAL = ("docs/plans/archive", "docs/plans/1.0")
IMPORT_ONLY = "@AGENTS.md\n"
# path -> (max bytes, max lines or None); lines must stay below the limit.
BUDGETS = {
    "AGENTS.md": (6144, 200),
    "crates/tungsten-render/AGENTS.md": (4096, 200),
    "docs/LLM_INDEX.md": (12288, None),
    # Every game's agent reads it at the start of each session (D-183, with
    # 7.16's index of the engine's files).
    "templates/basic/AGENTS.md": (13312, 100),
}
# The template's index of the engine's files, in Cargo's checkout at the game's
# version: each path it names must exist in this repository.
TEMPLATE_INDEX = ("templates/basic/AGENTS.md", "## The engine's files")
IMPORT_FILES = ["CLAUDE.md", "crates/tungsten-render/CLAUDE.md", "templates/basic/CLAUDE.md"]
LINK_FILES = [
    "AGENTS.md",
    "crates/tungsten-render/AGENTS.md",
    "docs/LLM_INDEX.md",
    "docs/DECISION_INDEX.md",
    "docs/agent-setup.md",
    "docs/plans/README.md",
]
INDEX = "docs/LLM_INDEX.md"
INDEX_PREFIXES = {
    "core/": "crates/tungsten-core/src/",
    "render/": "crates/tungsten-render/src/",
    "tungsten/": "crates/tungsten/src/",
}
SKILLS = ".claude/skills"
SHARED_SKILLS = ".agents/skills"
SKILL_DESCRIPTION_MAX = 300
SKILL_BODY_MAX = 8192
# Claude Code's memory index loads into every session's first turn (8.15).
MEMORY_INDEX_MAX = 8192

LINK_RE = re.compile(r"\]\(([^)\s#]+)(?:#[^)]*)?\)")
CODE_RE = re.compile(r"`([^`\s]+)`")
PATHLIKE_RE = re.compile(r"/|\.(md|json|rs|wgsl|toml|sh|py)$")


def in_archive(rel: str) -> bool:
    rel = rel.rstrip("/")
    return any(rel == h or rel.startswith(h + "/") for h in HISTORICAL)


def check_links(root: Path, doc: str, base_dir: str, errors: list) -> None:
    """Markdown links in `doc`, resolved lexically against `base_dir`."""
    text = (root / doc).read_text(encoding="utf-8")
    for target in LINK_RE.findall(text):
        if re.match(r"^[a-z]+:", target):
            continue
        rel = os.path.normpath(os.path.join(base_dir, target))
        if in_archive(rel):
            continue
        if not (root / rel).exists():
            errors.append(f"{doc}: broken link {target} (from {base_dir or '.'}/)")


def check_index_paths(root: Path, errors: list) -> None:
    # Markdown links are checked relative to the index by check_links; only
    # bare backticked paths are repo-root-relative (with crate prefixes).
    text = re.sub(r"\[[^\]]*\]\([^)]*\)", "", (root / INDEX).read_text(encoding="utf-8"))
    for token in CODE_RE.findall(text):
        if token in INDEX_PREFIXES or not PATHLIKE_RE.search(token):
            continue
        if any(c in token for c in "*<>{}") or "NN" in token or token.startswith("D-"):
            continue
        rel = token
        for prefix, expansion in INDEX_PREFIXES.items():
            if token.startswith(prefix):
                rel = expansion + token[len(prefix):]
                break
        if in_archive(rel):
            continue
        if not (root / rel).exists():
            errors.append(f"{INDEX}: path `{token}` does not resolve ({rel})")


def check_template_index(root: Path, errors: list) -> None:
    """Each engine path the template's index names resolves in this tree,
    which is the checkout a game's Cargo keeps at its version."""
    rel, heading = TEMPLATE_INDEX
    text = (root / rel).read_text(encoding="utf-8")
    start = text.find("\n" + heading + "\n")
    if start < 0:
        errors.append(f"{rel}: missing its index section {heading!r}")
        return
    body = text[start + len(heading) + 2:]
    end = body.find("\n## ")
    body = body if end < 0 else body[:end]
    for token in CODE_RE.findall(body):
        if not PATHLIKE_RE.search(token) or any(c in token for c in "*{}") or token.startswith("<") and "/" not in token:
            continue
        path = token.removeprefix("<root>/")
        if "<" in path or ">" in path:
            continue
        if not (root / path).exists():
            errors.append(f"{rel}: its index names `{token}`, which is not in the engine's tree")


def frontmatter(text: str):
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---\n", 4)
    if end < 0:
        return None, text
    fields = {}
    for line in text[4:end].splitlines():
        key, _, value = line.partition(":")
        fields[key.strip()] = value.strip()
    return fields, text[end + 5:]


def check_skills(root: Path, errors: list) -> None:
    skills_dir = root / SKILLS
    names = sorted(p.name for p in skills_dir.iterdir() if p.is_dir()) if skills_dir.is_dir() else []
    if not names:
        errors.append(f"{SKILLS}: no skills found")
    for name in names:
        skill = f"{SKILLS}/{name}/SKILL.md"
        if not (root / skill).is_file():
            errors.append(f"{skill}: missing")
            continue
        fields, body = frontmatter((root / skill).read_text(encoding="utf-8"))
        if fields is None:
            errors.append(f"{skill}: missing frontmatter")
            continue
        if fields.get("name") != name:
            errors.append(f"{skill}: frontmatter name {fields.get('name')!r} != directory {name!r}")
        description = fields.get("description", "")
        if not description or len(description) > SKILL_DESCRIPTION_MAX:
            errors.append(f"{skill}: description is {len(description)} chars (1..{SKILL_DESCRIPTION_MAX})")
        if len(body.encode()) > SKILL_BODY_MAX:
            errors.append(f"{skill}: body is {len(body.encode())} B (max {SKILL_BODY_MAX})")
        link = root / SHARED_SKILLS / name
        expected = f"../../{SKILLS}/{name}"
        if not link.is_symlink():
            errors.append(f"{SHARED_SKILLS}/{name}: missing symlink to {expected}")
        elif os.readlink(link) != expected or not (link / "SKILL.md").is_file():
            errors.append(f"{SHARED_SKILLS}/{name}: points at {os.readlink(link)!r}, expected {expected!r}")
        for base in (f"{SKILLS}/{name}", f"{SHARED_SKILLS}/{name}"):
            check_links(root, skill, base, errors)
    shared = root / SHARED_SKILLS
    if shared.is_dir():
        for entry in sorted(shared.iterdir()):
            if entry.name not in names:
                errors.append(f"{SHARED_SKILLS}/{entry.name}: no matching {SKILLS}/{entry.name}")


def memory_index(root: Path, home: Path) -> Path:
    """Claude Code's memory index for a checkout: the project folder is the
    checkout's resolved path with each character outside [A-Za-z0-9] as '-'."""
    slug = re.sub(r"[^A-Za-z0-9]", "-", str(root.resolve()))
    return home / ".claude" / "projects" / slug / "memory" / "MEMORY.md"


def memory_line(root: Path, home: Path, errors: list) -> str:
    path = memory_index(root, home)
    if not path.is_file():
        return "memory index: none"
    size = path.stat().st_size
    if size > MEMORY_INDEX_MAX:
        errors.append(f"memory index {path}: {size} B exceeds {MEMORY_INDEX_MAX} B")
    return f"memory index: {size} B (max {MEMORY_INDEX_MAX} B)"


def check(root: Path, home: Path | None = None) -> list:
    errors = []
    memory_line(root, Path.home() if home is None else home, errors)
    for rel, (max_bytes, max_lines) in BUDGETS.items():
        path = root / rel
        if not path.is_file():
            errors.append(f"{rel}: missing")
            continue
        data = path.read_bytes()
        lines = data.count(b"\n")
        if len(data) > max_bytes:
            errors.append(f"{rel}: {len(data)} B exceeds {max_bytes} B")
        if max_lines is not None and lines >= max_lines:
            errors.append(f"{rel}: {lines} lines, must stay below {max_lines}")
    for rel in IMPORT_FILES:
        path = root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != IMPORT_ONLY:
            errors.append(f"{rel}: must contain only '@AGENTS.md'")
    for rel in LINK_FILES:
        if (root / rel).is_file():
            check_links(root, rel, os.path.dirname(rel), errors)
        else:
            errors.append(f"{rel}: missing")
    if (root / INDEX).is_file():
        check_index_paths(root, errors)
    if (root / TEMPLATE_INDEX[0]).is_file():
        check_template_index(root, errors)
    check_skills(root, errors)
    return errors


def size(root: Path, *rels: str) -> int:
    return sum((root / rel).stat().st_size for rel in rels if (root / rel).is_file())


def report(root: Path) -> None:
    render = "crates/tungsten-render"
    print(memory_line(root, Path.home(), []))
    rows = [
        ("Claude, repo root", size(root, "CLAUDE.md", "AGENTS.md")),
        ("Codex, repo root", size(root, "AGENTS.md")),
        ("Claude, render crate", size(root, "CLAUDE.md", "AGENTS.md", f"{render}/CLAUDE.md", f"{render}/AGENTS.md")),
        ("Codex, render crate", size(root, "AGENTS.md", f"{render}/AGENTS.md")),
        ("On demand: LLM_INDEX.md", size(root, INDEX)),
    ]
    print("Instruction repo bytes (file sizes, not tokens or total session context):")
    for label, total in rows:
        print(f"  {label:26s} {total:>6} B")


def self_test() -> int:
    """Synthetic fixtures: a valid tree passes, each corruption fails."""
    ok = "# Rules\n\nSee [index](docs/LLM_INDEX.md).\n"
    files = {
        "AGENTS.md": ok,
        "CLAUDE.md": IMPORT_ONLY,
        "crates/tungsten-render/AGENTS.md": "# Render\n",
        "crates/tungsten-render/CLAUDE.md": IMPORT_ONLY,
        "crates/tungsten-core/src/lib.rs": "",
        "docs/LLM_INDEX.md": "| ECS | `core/lib.rs` |\n",
        "docs/DECISION_INDEX.md": "# Decisions\n",
        "docs/agent-setup.md": "[rules](../AGENTS.md)\n",
        "docs/plans/README.md": "# Plans\n",
        "templates/basic/AGENTS.md": "# Game rules\n\n## The engine's files\n\n- `<root>/docs/LLM_INDEX.md` and `docs/agent-setup.md`.\n",
        "templates/basic/CLAUDE.md": IMPORT_ONLY,
        f"{SKILLS}/demo/SKILL.md": "---\nname: demo\ndescription: Demo skill.\n---\n[rules](../../../AGENTS.md)\n",
    }
    cases = {
        "valid": lambda r: None,
        "oversize AGENTS.md": lambda r: (r / "AGENTS.md").write_text(ok + "x" * 7000),
        "too many lines": lambda r: (r / "AGENTS.md").write_text(ok + "\n" * 200),
        "oversize index": lambda r: (r / INDEX).write_text(files[INDEX] + "x" * 12288),
        "oversize template rules": lambda r: (r / "templates/basic/AGENTS.md").write_text(
            files["templates/basic/AGENTS.md"] + "x" * 13312),
        "template rules too long": lambda r: (r / "templates/basic/AGENTS.md").write_text(
            files["templates/basic/AGENTS.md"] + "-\n" * 100),
        "template index missing": lambda r: (r / "templates/basic/AGENTS.md").write_text("# Game rules\n"),
        "template index path gone": lambda r: (r / "templates/basic/AGENTS.md").write_text(
            "# Game rules\n\n## The engine's files\n\n- `docs/gone.md`\n"),
        "broken link": lambda r: (r / "docs/agent-setup.md").write_text("[gone](missing.md)\n"),
        "broken index path": lambda r: (r / INDEX).write_text("`core/nope.rs`\n"),
        "CLAUDE.md with body": lambda r: (r / "CLAUDE.md").write_text(IMPORT_ONLY + "extra\n"),
        "long skill description": lambda r: (r / f"{SKILLS}/demo/SKILL.md").write_text(
            "---\nname: demo\ndescription: " + "d" * 301 + "\n---\n"),
        "broken skill link": lambda r: (r / f"{SKILLS}/demo/SKILL.md").write_text(
            "---\nname: demo\ndescription: Demo.\n---\n[x](../../AGENTS.md)\n"),
        "missing symlink": lambda r: (r / SHARED_SKILLS / "demo").unlink(),
        "oversize memory index": lambda r: memory_index(r, r / ".home").write_text("x" * (MEMORY_INDEX_MAX + 1)),
        "no memory index": lambda r: memory_index(r, r / ".home").unlink(),
    }
    passing = {"valid", "no memory index"}
    failures = 0
    for name, corrupt in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for rel, text in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text)
            (root / SHARED_SKILLS).mkdir(parents=True)
            os.symlink(f"../../{SKILLS}/demo", root / SHARED_SKILLS / "demo")
            index = memory_index(root, root / ".home")
            index.parent.mkdir(parents=True)
            index.write_text("# Memory Index\n")
            corrupt(root)
            errors = check(root, root / ".home")
            passed = not errors if name in passing else bool(errors)
            print(f"  {'ok  ' if passed else 'FAIL'} {name}: {len(errors)} error(s)")
            if not passed:
                failures += 1
                for error in errors:
                    print(f"       {error}")
    print("self-test:", "OK" if failures == 0 else f"{failures} failure(s)")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument("--self-test", action="store_true", help="run synthetic fixture checks")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    errors = check(args.root)
    report(args.root)
    if errors:
        print(f"\n{len(errors)} problem(s):")
        for error in errors:
            print(f"  - {error}")
        return 1
    print("\nAgent context checks: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
