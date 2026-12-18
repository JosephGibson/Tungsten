#!/usr/bin/env python3
"""Synthetic regression tests for scripts/release.py; no GPU, network or cargo."""

import contextlib
import datetime
import hashlib
import importlib.util
import io
import json
import re
import shutil
import struct
import tempfile
import types
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("release", Path(__file__).with_name("release.py"))
rel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rel)
LAUNCHER = rel.LAUNCHER

CARGO = """\
[workspace.dependencies.decoy]
version = "9.9.9"

[workspace.package]
version = "0.26.0"
edition = "2024"

[workspace]
members = [
    "crates/core",
    "examples/01_demo",
    "examples/02_bare",
]
"""
CHANGELOG = """\
# Changelog

Intro linking [the index](docs/INDEX.md).

## [Unreleased]

### Added

- Release tooling, see [index](docs/INDEX.md), [site](https://example.com) and [anchor](#top).

## [0.26.0] - 2026-07-06

Summary: lighting ([plan](docs/plans/x.md)).

## [0.9.0] - 2026-04-15

- Ninth.

## [0.8.0-alpha] - 2026-04-15

- Alpha.

## [0.2.0-alpha.0] - 2026-04-12

- First.
"""
DATE = datetime.date(2026, 10, 1)
BUILD_ID = bytes(range(20))
GUID = bytes.fromhex("33221100554477668899aabbccddeeff")
# Synthetic stand-ins holding each license's marker phrases, not the license texts themselves.
TEXTS = {
    "MIT": "Copyright (c) {who}\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\n"
           "of this software. The above copyright notice and this permission notice shall be included in all\n"
           "copies or substantial portions of the Software.\n",
    "Apache-2.0": "Apache License\nTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION\n"
                  "2. Grant of Copyright License. ({who})\n",
    "Zlib": "Copyright {who}\nPermission is granted to anyone to use this software for any purpose.\n"
            "2. Altered source versions must be plainly marked as such.\n",
    "Unicode-3.0": "UNICODE LICENSE V3\nPermission is hereby granted, free of charge, to any person obtaining a\n"
                   "copy of data files ({who})\n",
    "GPL-2.0-only": "GNU GENERAL PUBLIC LICENSE, Version 2 ({who})\n",
}
LINUX, WINDOWS = "x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"


def text(license, who="the authors"):
    return TEXTS[license].format(who=who)


def crate(name, license, files, version="1.0.0", fonts=()):
    """One crate's record as `release.py licenses` writes it."""
    return {"name": name, "version": version, "license": license, "license_file": None,
            "repository": f"https://example.com/{name}", "files": files, "fonts": list(fonts)}


def license_data(target, crates):
    return {"target": target, "rustc": "rustc 1.0.0 (fake)", "rust_std_notices": "<html>std notices</html>\n",
            "crates": crates}


def synthetic_elf(build_id=None, sections=()):
    """A 64-bit little-endian ELF: a GNU build-id note when given, then the named sections."""
    body = []
    if build_id is not None:
        note = struct.pack("<III", 4, len(build_id), 3) + b"GNU\0" + build_id
        body.append((".note.gnu.build-id", 7, note + b"\0" * (-len(note) % 4), 4))
    body += [(name, 1, b"\x01" * 16, 1) for name in sections]
    names, offsets = b"\0", []
    for name in [entry[0] for entry in body] + [".shstrtab"]:
        offsets.append(len(names))
        names += name.encode() + b"\0"
    body.append((".shstrtab", 3, names, 1))
    data = bytearray(64)
    headers = [bytes(64)]
    for (_, kind, content, align), name in zip(body, offsets):
        headers.append(struct.pack("<IIQQQQIIQQ", name, kind, 0, 0, len(data), len(content), 0, 0, align, 0))
        data += content
    shoff = len(data)
    data += b"".join(headers)
    struct.pack_into("<4sBB", data, 0, b"\x7fELF", 2, 1)
    struct.pack_into("<Q", data, 0x28, shoff)
    struct.pack_into("<HHH", data, 0x3A, 64, len(headers), len(headers) - 1)
    return bytes(data)


def synthetic_pe(guid, age, pdb_path):
    """A PE32+ file with one section holding its debug directory and a CodeView record."""
    pe, optional_size = 0x40, 240
    optional, sections = pe + 24, pe + 24 + optional_size
    name = pdb_path.encode() + b"\0"
    data = bytearray(0x434 + len(name))
    data[0:2] = b"MZ"
    struct.pack_into("<I", data, 0x3C, pe)
    data[pe:pe + 4] = b"PE\0\0"
    struct.pack_into("<HH", data, pe + 4, 0x8664, 1)
    struct.pack_into("<H", data, pe + 20, optional_size)
    struct.pack_into("<H", data, optional, 0x20B)
    struct.pack_into("<I", data, optional + 108, 16)
    struct.pack_into("<II", data, optional + 112 + 8 * 6, 0x1000, 28)
    data[sections:sections + 8] = b".rdata\0\0"
    struct.pack_into("<IIII", data, sections + 8, 0x200, 0x1000, 0x200, 0x400)
    struct.pack_into("<IIII", data, 0x400 + 12, 2, 24 + len(name), 0, 0x41C)
    data[0x41C:0x420] = b"RSDS"
    data[0x420:0x430] = guid
    struct.pack_into("<I", data, 0x430, age)
    data[0x434:] = name
    return bytes(data)


def synthetic_pdb(guid, age, block_size=512):
    """An MSF 7.0 file: superblock, two free-page maps, the block map, the directory, the info stream."""
    info = struct.pack("<III", 20000404, 0, age) + guid
    directory = struct.pack("<IIII", 2, 0, len(info), 5)
    blocks = [rel.MSF_MAGIC + struct.pack("<6I", block_size, 1, 6, len(directory), 0, 3),
              b"", b"", struct.pack("<I", 4), directory, info]
    return b"".join(block.ljust(block_size, b"\0") for block in blocks)


class Release(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.write("Cargo.toml", CARGO)
        self.write("CHANGELOG.md", CHANGELOG)
        self.write("README.md", "# Engine\n\nBuild and run the examples.\n")
        self.write("DESIGN.md", "Workspace `v0.26.0` on branch `0.26`.\n")
        self.write("examples/01_demo/Cargo.toml", '[package]\nname = "example-01-demo"\nversion.workspace = true\n')
        self.write("examples/01_demo/assets/manifest.json", "{}")
        self.write("examples/02_bare/Cargo.toml", '[package]\nname = "example-02-bare"\n')
        for path in ("tungsten.json", "input.json", "LICENSE", "assets/manifest.json", "assets/sprites/a.png"):
            self.write(path, path)
        for title, path in rel.EMBEDDED_WORKS:
            self.write(path, f"{title}: {text('MIT', 'an embedded work')}")

    def write(self, path, text):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(text, bytes):
            target.write_bytes(text)
        else:
            target.write_text(text)
        return target

    def fake_strip(self, binary):
        """Stands in for objcopy: marks the binary stripped."""
        self.strips.append((binary.parent.name, binary.name))
        binary.write_bytes(binary.read_bytes() + b" (stripped)")

    def edit(self, path, old, new):
        text = (self.root / path).read_text()
        self.assertIn(old, text)
        self.write(path, text.replace(old, new, 1))

    def errors(self, tag=None):
        state = rel.check_tree(self.root)
        return " | ".join(state.errors + (rel.check_tag(state, tag) if tag else []))

    def snapshot(self):
        return {p: (self.root / p).read_text() for p in ("Cargo.toml", "CHANGELOG.md", "README.md", "DESIGN.md")}

    def test_consistent_tree_passes(self):
        state = rel.check_tree(self.root)
        self.assertEqual(state.errors, [])
        self.assertEqual(state.version, "0.26.0")
        self.assertEqual([r.version for r in state.releases], ["0.26.0", "0.9.0", "0.8.0-alpha", "0.2.0-alpha.0"])
        self.assertIn("Release tooling", state.unreleased)

    def test_version_drift_fails(self):
        self.edit("Cargo.toml", 'version = "0.26.0"', 'version = "0.27.0"')
        self.assertIn("!= newest CHANGELOG.md release [0.26.0]", self.errors())
        self.assertIn("status line says v0.26.0", self.errors())

    def test_decoy_version_outside_workspace_package_is_ignored(self):
        self.assertEqual(rel.cargo_version(CARGO), "0.26.0")
        self.assertNotIn("9.9.9", rel.set_cargo_version(CARGO, "1.0.0").split("[workspace.package]")[1])

    def test_status_line_drift_and_absence_fail(self):
        self.edit("DESIGN.md", "v0.26.0", "v0.25.0")
        self.assertIn("DESIGN.md: status line says v0.25.0", self.errors())
        self.write("DESIGN.md", "No status here.\n")
        self.assertIn("DESIGN.md: no 'Workspace", self.errors())

    def test_readme_is_not_part_of_release_state(self):
        self.write("README.md", "Workspace `v9.9.9` is historical prose.\n")
        before = (self.root / "README.md").read_bytes()
        self.assertEqual(rel.cut(self.root, "0.27.0", DATE), [])
        self.assertEqual((self.root / "README.md").read_bytes(), before)
        (self.root / "README.md").unlink()
        self.assertEqual(self.errors(), "")

    def test_unreleased_must_lead_once(self):
        self.edit("CHANGELOG.md", "## [Unreleased]\n", "")
        self.assertIn("exactly one '## [Unreleased]'", self.errors())
        self.setUp()
        self.edit("CHANGELOG.md", "## [0.9.0]", "## [Unreleased]\n\n## [0.9.0]")
        self.assertIn("exactly one", self.errors())
        self.setUp()
        self.edit("CHANGELOG.md", "## [Unreleased]\n", "")
        self.edit("CHANGELOG.md", "## [0.9.0]", "## [Unreleased]\n\n## [0.9.0]")
        self.assertIn("exactly one", self.errors())

    def test_malformed_headings_fail(self):
        malformed = "is not '## [X.Y.Z] - YYYY-MM-DD'"
        for new, message in (("## [0.9] - 2026-04-15", malformed),
                             ("## 0.9.0 - 2026-04-15", malformed),
                             ("## [0.9.0]", malformed),
                             ("## [unreleased]", malformed),
                             ("## [0.9.0] - 2026-02-30", "invalid date")):
            with self.subTest(new=new):
                self.setUp()
                self.edit("CHANGELOG.md", "## [0.9.0] - 2026-04-15", new)
                self.assertIn(f"{new!r} {message}" if message == malformed else message, self.errors())

    def test_order_and_dates_must_descend(self):
        self.edit("CHANGELOG.md", "## [0.9.0] - 2026-04-15", "## [0.26.0] - 2026-04-15")
        self.assertIn("must be above", self.errors())
        self.setUp()
        self.edit("CHANGELOG.md", "## [0.9.0] - 2026-04-15", "## [0.9.0] - 2026-08-01")
        self.assertIn("is before [0.9.0]", self.errors())

    def test_semver_precedence(self):
        ordered = ["0.2.0-alpha.0", "0.8.0-alpha", "1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta",
                   "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0", "1.2.0", "1.10.0"]
        self.assertEqual(sorted(ordered, key=rel.semver_key), ordered)
        for bad in ("1.0", "01.0.0", "1.0.0+build", "1.0.0-01", "v1.0.0", "1.0.\u0663", "1.0.0-\u0663"):
            self.assertIsNone(rel.SEMVER_RE.match(bad), bad)

    def test_release_tags(self):
        self.assertEqual(self.errors("v0.26.0"), "")
        self.assertIn("does not match", self.errors("v0.27.0"))
        for bad in ("0.26.0", "v0.26", "v0.26.0+b1", "release-0.26.0"):
            self.assertIn("is not v<SemVer>", self.errors(bad), bad)

    def test_release_tag_needs_notes(self):
        self.edit("CHANGELOG.md", "Summary: lighting ([plan](docs/plans/x.md)).\n", "")
        self.assertIn("has no notes", self.errors("v0.26.0"))

    def test_prerelease_tag_is_a_rehearsal_on_a_consistent_tree(self):
        self.assertEqual(self.errors("v0.0.0-test"), "")
        self.assertEqual(self.errors("v0.27.0-rc.1"), "")
        self.assertTrue(rel.is_rehearsal(rel.check_tree(self.root), "v0.0.0-test"))
        self.edit("Cargo.toml", 'version = "0.26.0"', 'version = "0.25.0"')
        self.assertIn("!= newest", self.errors("v0.0.0-test"))

    def test_cut_prerelease_version_is_a_release_not_a_rehearsal(self):
        self.assertEqual(rel.cut(self.root, "0.27.0-rc.1", DATE), [])
        self.assertFalse(rel.is_rehearsal(rel.check_tree(self.root), "v0.27.0-rc.1"))
        self.assertEqual(self.errors("v0.27.0-rc.1"), "")
        body = rel.notes(self.root, "v0.27.0-rc.1")
        self.assertTrue(body.startswith("### Added"), body)

    def test_prerelease_tag_with_its_own_section_must_match_the_version(self):
        self.edit("CHANGELOG.md", "## [0.8.0-alpha]", "## [0.9.0-rc.1] - 2026-04-15\n\n- RC.\n\n## [0.8.0-alpha]")
        self.assertEqual(self.errors(), "")
        self.assertIn("does not match", self.errors("v0.9.0-rc.1"))

    def test_cut_moves_unreleased_and_bumps_versions(self):
        readme = (self.root / "README.md").read_bytes()
        self.assertEqual(rel.cut(self.root, "0.27.0", DATE), [])
        text = (self.root / "CHANGELOG.md").read_text()
        self.assertIn("## [Unreleased]\n\n## [0.27.0] - 2026-10-01\n\n### Added\n\n- Release tooling", text)
        state = rel.check_tree(self.root)
        self.assertEqual((state.errors, state.version, state.unreleased), ([], "0.27.0", ""))
        self.assertIn("Release tooling", state.releases[0].body)
        self.assertIn('[workspace.dependencies.decoy]\nversion = "9.9.9"', (self.root / "Cargo.toml").read_text())
        self.assertEqual((self.root / "README.md").read_bytes(), readme)
        self.assertIn("Workspace `v0.27.0`", (self.root / "DESIGN.md").read_text())
        self.assertEqual(self.errors("v0.27.0"), "")
        # A second cut has nothing to release.
        self.assertIn("is empty", " ".join(rel.cut(self.root, "0.28.0", DATE)))

    def test_cut_refuses_without_writing(self):
        before = self.snapshot()
        for version, date, message in (("0.26.0", DATE, "must be above"),
                                       ("0.9.1", DATE, "must be above"),
                                       ("v0.27.0", DATE, "no leading v"),
                                       ("0.27.0", datetime.date(2026, 7, 1), "before the newest")):
            with self.subTest(version=version):
                self.assertIn(message, " ".join(rel.cut(self.root, version, date)))
                self.assertEqual(self.snapshot(), before)
        self.edit("DESIGN.md", "v0.26.0", "v0.25.0")
        before = self.snapshot()
        self.assertIn("inconsistent", " ".join(rel.cut(self.root, "0.27.0", DATE)))
        self.assertEqual(self.snapshot(), before)

    def test_notes_for_release_and_prerelease(self):
        body = rel.notes(self.root, "v0.26.0", "https://github.com/o/r/blob/v0.26.0/")
        self.assertEqual(body, "Summary: lighting ([plan](https://github.com/o/r/blob/v0.26.0/docs/plans/x.md)).\n")
        pre = rel.notes(self.root, "v0.0.0-test", "https://h/b/v0.0.0-test")
        self.assertTrue(pre.startswith("Pre-release build of unreleased changes (`v0.0.0-test`)."))
        self.assertIn("[index](https://h/b/v0.0.0-test/docs/INDEX.md)", pre)
        self.assertIn("[site](https://example.com)", pre)
        self.assertIn("[anchor](#top)", pre)
        with self.assertRaises(ValueError):
            rel.notes(self.root, "v0.3.0", None)

    def test_examples_follow_workspace_members(self):
        self.assertEqual(rel.examples(self.root),
                         [("example-01-demo", "examples/01_demo"), ("example-02-bare", "examples/02_bare")])
        self.edit("Cargo.toml", '    "examples/02_bare",\n', '    # "examples/02_bare",\n')
        self.assertEqual([d for _, d in rel.examples(self.root)], ["examples/01_demo"])
        self.edit("Cargo.toml", '    "examples/01_demo",\n', '    "examples/*",\n')
        self.write("examples/README.md", "not a package")
        self.assertEqual([d for _, d in rel.examples(self.root)], ["examples/01_demo", "examples/02_bare"])

    def template(self):
        """Adds a `templates/basic` member with its own config, bindings and assets (D-186)."""
        self.edit("Cargo.toml", '    "examples/02_bare",\n', '    "examples/02_bare",\n    "templates/basic",\n')
        self.write("templates/basic/Cargo.toml", '[package]\nname = "tungsten-template-basic"\nversion = "0.1.0"\n')
        self.write("templates/basic/tungsten.json", '{ "game": { "id": "tungsten-template-basic" } }')
        self.write("templates/basic/input.json", "{}")
        self.write("templates/basic/assets/manifest.json", "{}")
        self.write("templates/basic/src/main.rs", "fn main() {}")

    def bins(self, target, suffix, levels=("x86-64-v3", "x86-64")):
        """Fake builds per level; on Windows each example and template is a PE whose PDB sits
        beside it."""
        self.strips = []
        builds = [name for name, _ in rel.templates(self.root)]
        for level in levels:
            release = f"target/{level}/{target}/release"
            for name in ("example-01-demo", "example-02-bare", *builds, "tungsten-launcher"):
                content = f"{level} {name}".encode()
                if suffix and name != LAUNCHER:
                    guid, pdb = hashlib.md5(content).digest(), name.replace("-", "_") + ".pdb"
                    self.write(f"{release}/{pdb}", synthetic_pdb(guid, 1))
                    content = synthetic_pe(guid, 1, f"D:\\a\\{level}\\release\\deps\\{pdb}")
                self.write(f"{release}/{name}{suffix}", content).chmod(0o644)
            self.write(f"{release}/example-01-demo.d", "dep-info")
        # The build job's license data lands at the artifact root (D-122).
        self.licenses(target, [crate("anyhow", "MIT OR Apache-2.0", {"LICENSE-MIT": text("MIT", "anyhow")})])

    def licenses(self, target, crates):
        self.write(f"target/{rel.LICENSE_DATA}", json.dumps(license_data(target, crates)))

    def notices(self, *crates, target=LINUX):
        return rel.third_party_notices(self.root, license_data(target, list(crates)))

    def clarify(self, *entries):
        self.write(rel.CLARIFICATIONS, json.dumps({"crates": list(entries)}))

    def package(self, tag, target):
        return rel.package(self.root, tag, target, self.root / "dist", strip=self.fake_strip)

    def members(self, archive):
        """The zip's entries by their path under its one top folder, which carries the archive's name."""
        with zipfile.ZipFile(archive) as zipped:
            infos = zipped.infolist()
        self.assertEqual({info.filename.split("/", 1)[0] for info in infos}, {archive.name.removesuffix(".zip")})
        return {path: info for info in infos if (path := info.filename.split("/", 1)[1].rstrip("/"))}

    def readme_text(self, archive):
        """README.txt with its line breaks and runs of spaces read as single spaces."""
        return " ".join(self.archive_text(archive, f"{archive.name.removesuffix('.zip')}/README.txt").split())

    def test_package_linux_archive_layout(self):
        self.bins(LINUX, "")
        archive = self.package("v0.26.0", LINUX)
        top = "tungsten-examples-0.26.0-linux-x64"
        self.assertEqual(archive.name, f"{top}.zip")
        self.assertEqual([path.name for path in (self.root / "dist").iterdir()], [archive.name], "no debug archive")
        members = self.members(archive)
        for path in ("example-01-demo", "example-02-bare", "README.txt", "LICENSE.txt", rel.NOTICES,
                     "data/bin/x86-64-v3/example-01-demo", "data/bin/x86-64/example-02-bare",
                     "data/tungsten.json", "data/input.json", "data/assets/manifest.json",
                     "data/assets/sprites/a.png", "data/examples/01_demo/assets/manifest.json"):
            self.assertIn(path, members)
        # The top folder holds the launchers and the player's text files; data/ holds the rest.
        self.assertEqual(sorted(path for path in members if "/" not in path),
                         ["LICENSE.txt", "README.txt", rel.NOTICES, "data", "example-01-demo", "example-02-bare"])
        with zipfile.ZipFile(archive) as zipped:
            launcher = zipped.read(f"{top}/example-01-demo")
            fast = zipped.read(f"{top}/data/bin/x86-64-v3/example-01-demo")
        # Launcher copies come from the portable build; each level keeps its own binaries. Every copy is
        # stripped, and no debug file ships.
        self.assertEqual(launcher, b"x86-64 tungsten-launcher (stripped)")
        self.assertEqual(fast, b"x86-64-v3 example-01-demo (stripped)")
        self.assertEqual(sorted(self.strips), sorted(
            [(top, name) for name in ("example-01-demo", "example-02-bare")]
            + [(level, name) for level in ("x86-64-v3", "x86-64") for name in ("example-01-demo", "example-02-bare")]))
        self.assertFalse([path for path in members if path.endswith((".debug", ".pdb", ".d", ".html"))])
        for path in ("tungsten-launcher", "data/bin/x86-64/tungsten-launcher", "data/examples/02_bare/assets",
                     "data/LICENSE"):
            self.assertNotIn(path, members)
        # The executable bit survives the zip, for unzip and the file managers' extractors.
        for path in ("example-01-demo", "data/bin/x86-64-v3/example-01-demo", "data/bin/x86-64/example-02-bare"):
            self.assertEqual((members[path].external_attr >> 16) & 0o111, 0o111, path)
        readme = self.readme_text(archive)
        self.assertTrue(readme.startswith("Tungsten 0.26.0 examples for Linux (x64) ="), readme)
        self.assertIn("Start one from a terminal in this folder: ./example-01-demo ./example-02-bare They need", readme)
        self.assertIn("in data/bin/ that this CPU supports (x86-64-v3, x86-64) and names it on the terminal;", readme)

    def test_package_windows_zip_and_missing_binary(self):
        self.bins(WINDOWS, ".exe")
        archive = self.package("v0.0.0-test", WINDOWS)
        self.assertEqual(archive.name, "tungsten-examples-0.0.0-test-windows-x64.zip")
        members = self.members(archive)
        self.assertIn("example-02-bare.exe", members)
        self.assertIn("data/bin/x86-64-v3/example-02-bare.exe", members)
        # Windows builds keep their debug info in PDBs, which stay out; nothing is stripped.
        self.assertFalse([path for path in members if path.endswith((".debug", ".pdb"))])
        self.assertEqual(self.strips, [])
        readme = self.readme_text(archive)
        self.assertIn("Double-click one to start it: example-01-demo.exe example-02-bare.exe They need a GPU", readme)
        self.assertIn("The programs open no console.", readme)
        self.assertIn("in data\\bin\\ that this CPU supports (x86-64-v3, x86-64);", readme)
        with self.assertRaisesRegex(ValueError, "not a target triple"):
            rel.package(self.root, "v0.0.0-test", "../escape", self.root / "dist")
        (self.root / f"target/x86-64-v3/{WINDOWS}/release/example-02-bare.exe").unlink()
        with self.assertRaisesRegex(ValueError, "missing x86-64-v3/example-02-bare.exe"):
            self.package("v0.0.0-test", WINDOWS)

    def test_readme_names_the_log_folders(self):
        self.write("tungsten.json", '{ "game": { "id": "my-game" } }')
        for target, suffix, folder in ((LINUX, "", "~/.local/state/my-game/logs"),
                                       (WINDOWS, ".exe", "%LOCALAPPDATA%\\my-game\\logs")):
            with self.subTest(target=target):
                self.bins(target, suffix)
                readme = self.readme_text(self.package("v0.26.0", target))
                self.assertIn(folder, readme)
                self.assertIn("TUNGSTEN_USER_DIR=<folder> moves them to <folder>/logs.", readme)
        # Without a game id the README names no folder.
        self.write("tungsten.json", "{}")
        self.assertNotIn("logs", rel.readme("v0.26.0", "t", [("example-01-demo", "")], "", ["x86-64"],
                                            rel.game_id(self.root)))

    def test_elf_build_id_and_split_checks(self):
        self.assertEqual(rel.elf_build_id(synthetic_elf(BUILD_ID, [".debug_line"])), BUILD_ID)
        self.assertIsNone(rel.elf_build_id(synthetic_elf(None, [".text"])))
        self.assertTrue(rel.has_section(synthetic_elf(None, [".debug_line"]), ".debug_line"))
        self.assertFalse(rel.has_section(synthetic_elf(BUILD_ID), ".debug_line"))
        binary = self.write("split/game", synthetic_elf(BUILD_ID, [".text"]))
        debug = self.write("split/game.debug", synthetic_elf(BUILD_ID, [".debug_info", ".debug_line"]))
        rel.check_split(binary, debug)
        self.write("split/game.debug", synthetic_elf(bytes(20), [".debug_line"]))
        with self.assertRaisesRegex(ValueError, r"split/game: build-id 000102.* differs from game\.debug's"):
            rel.check_split(binary, debug)
        self.write("split/game.debug", synthetic_elf(BUILD_ID, [".debug_info"]))
        with self.assertRaisesRegex(ValueError, r"no \.debug_line section; was game built stripped"):
            rel.check_split(binary, debug)
        self.write("split/game", synthetic_elf(None, [".text"]))
        with self.assertRaisesRegex(ValueError, "split/game: no GNU build-id"):
            rel.check_split(binary, debug)
        self.write("split/game", "#!/bin/sh\n")
        with self.assertRaisesRegex(ValueError, "not a 64-bit little-endian ELF"):
            rel.check_split(binary, debug)

    def test_pdb_identity_readers(self):
        path = "D:\\a\\x86-64\\release\\deps\\game.pdb"
        record = rel.codeview(synthetic_pe(GUID, 3, path))
        self.assertEqual(record, rel.CodeView(GUID, 3, path))
        self.assertIsNone(rel.codeview(b"MZ" + bytes(62)))
        self.assertIsNone(rel.codeview(synthetic_elf(BUILD_ID)))
        self.assertEqual(rel.pdb_info(synthetic_pdb(GUID, 3)), (GUID, 3))
        self.assertEqual(rel.pdb_info(synthetic_pdb(GUID, 3, block_size=4096)), (GUID, 3))
        with self.assertRaisesRegex(ValueError, "not an MSF 7.0 PDB"):
            rel.pdb_info(b"Microsoft C/C++ program database 2.00\r\n")
        exe = self.write("win/game.exe", synthetic_pe(GUID, 3, path))
        self.write("win/game.pdb", synthetic_pdb(GUID, 3))
        self.assertEqual(rel.matching_pdb(exe, self.root / "win"), (self.root / "win/game.pdb", "game.pdb"))
        for guid, age in ((GUID, 4), (bytes(16), 3)):
            with self.subTest(guid=guid.hex(), age=age):
                self.write("win/game.pdb", synthetic_pdb(guid, age))
                with self.assertRaisesRegex(ValueError, "game.pdb: GUID and age differ"):
                    rel.matching_pdb(exe, self.root / "win")
        self.write("win/game.exe", "MZ text")
        with self.assertRaisesRegex(ValueError, "no CodeView record"):
            rel.matching_pdb(exe, self.root / "win")

    def test_package_needs_the_portable_baseline_and_launcher(self):
        linux = "x86_64-unknown-linux-gnu"
        self.bins(linux, "", levels=("x86-64-v3",))
        with self.assertRaisesRegex(ValueError, "no x86-64/x86_64-unknown-linux-gnu/release build"):
            self.package("v0.26.0", linux)
        self.bins(linux, "", levels=("x86-64",))
        (self.root / f"target/x86-64/{linux}/release/tungsten-launcher").unlink()
        with self.assertRaisesRegex(ValueError, "missing x86-64/tungsten-launcher"):
            self.package("v0.26.0", linux)

    def test_license_expressions(self):
        for expression, expected in (
                ("MIT", [("MIT",)]),
                ("MIT OR Apache-2.0", [("MIT",), ("Apache-2.0",)]),
                ("MIT/Apache-2.0", [("MIT",), ("Apache-2.0",)]),
                ("Unlicense / MIT", [("Unlicense",), ("MIT",)]),
                ("MIT OR Apache-2.0 OR Zlib", [("MIT",), ("Apache-2.0",), ("Zlib",)]),
                ("(MIT OR Apache-2.0) AND Unicode-3.0", [("MIT", "Unicode-3.0"), ("Apache-2.0", "Unicode-3.0")]),
                ("Apache-2.0 AND MIT", [("Apache-2.0", "MIT")]),
                ("Apache-2.0 OR GPL-2.0-only", [("Apache-2.0",), ("GPL-2.0-only",)]),
                ("Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
                 [("Apache-2.0 WITH LLVM-exception",), ("Apache-2.0",), ("MIT",)]),
                ("MPL-2.0", [("MPL-2.0",)])):
            with self.subTest(expression=expression):
                self.assertEqual(rel.alternatives(expression), expected)
        for bad in ("", "MIT OR", "(MIT OR Apache-2.0", "MIT)", "AND MIT", "MIT WITH", "MIT Apache-2.0"):
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "malformed"):
                rel.alternatives(bad)

    def test_preferred_alternative_with_a_text(self):
        files = {"LICENSE-APACHE": text("Apache-2.0"), "LICENSE-MIT": text("MIT"), "LICENSE-ZLIB": text("Zlib")}
        self.assertEqual(rel.choose("Zlib OR Apache-2.0 OR MIT", files), (("MIT",), [("MIT", "LICENSE-MIT")]))
        del files["LICENSE-MIT"]
        self.assertEqual(rel.choose("Zlib OR Apache-2.0 OR MIT", files),
                         (("Apache-2.0",), [("Apache-2.0", "LICENSE-APACHE")]))
        # Each license of an AND needs a text; of two matching files the more specific one serves.
        files = {"LICENSE": text("MIT") + text("Apache-2.0"), "LICENSE-MIT": text("MIT"),
                 "LICENSE-UNICODE": text("Unicode-3.0")}
        self.assertEqual(rel.choose("(MIT OR Apache-2.0) AND Unicode-3.0", files),
                         (("MIT", "Unicode-3.0"), [("MIT", "LICENSE-MIT"), ("Unicode-3.0", "LICENSE-UNICODE")]))
        del files["LICENSE-UNICODE"]
        self.assertIsNone(rel.choose("(MIT OR Apache-2.0) AND Unicode-3.0", files))
        # A pointer to a license is not its text, and a license outside the preference is never used.
        self.assertIsNone(rel.choose("MIT", {"LICENSE": "Licensed under the MIT license."}))
        self.assertIsNone(rel.choose("GPL-2.0-only", {"COPYING": text("GPL-2.0-only")}))

    def test_notices_leave_out_other_alternatives_and_keep_notice_files(self):
        apache = text("Apache-2.0")
        notices = self.notices(
            crate("self_cell", "Apache-2.0 OR GPL-2.0-only", {"LICENSE-APACHE": apache,
                                                              "LICENSE-GPLv2": text("GPL-2.0-only")}),
            crate("lib-a", "MIT OR Apache-2.0", {"LICENSE-APACHE": apache, "NOTICE.md": "Lib A's notice.\n"}),
            crate("lib-b", "Apache-2.0", {"LICENSE": apache}))
        self.assertNotIn("GNU GENERAL PUBLIC LICENSE", notices)
        self.assertIn("self_cell 1.0.0\n    License: Apache-2.0 OR GPL-2.0-only\n    Used under: Apache-2.0: [1]\n",
                      notices)
        self.assertIn("lib-a 1.0.0\n    License: MIT OR Apache-2.0\n    Used under: Apache-2.0: [1]\n"
                      "    Notices: [2]\n", notices)
        # A text that several crates share appears once, under all of them.
        self.assertEqual(notices.count("TERMS AND CONDITIONS FOR USE"), 1)
        self.assertIn("[1] Apache-2.0\nUsed by self_cell 1.0.0, lib-a 1.0.0, lib-b 1.0.0\n", notices)
        self.assertIn("[2] NOTICE\nUsed by lib-a 1.0.0\n" + "-" * 78 + "\nLib A's notice.\n", notices)
        self.assertIn("built by rustc 1.0.0 (fake); its notices close the file.", notices.replace("\n", " "))

    def test_std_notices_become_plain_text(self):
        """The toolchain's COPYRIGHT-library.html shape: headings, nested boxes, links, license texts."""
        page = """<!DOCTYPE html>
<html><head><meta charset="UTF-8"><title>Notices</title></head>
<body>
<h1>Copyright notices</h1>
<h2>Contents</h2>
<ul>
    <li><a href="#short">Short version</a></li>
</ul>
<p>Under <a href="https://a.example/apache">Apache</a> or <a href="https://a.example/mit">https://a.example/mit</a>.</p>
<div style="border:1px solid black">
    <p><b>File/Directory:</b> <code>.</code></p>
    <p><b>Exceptions:</b></p>
    <div style="border:1px solid black">
        <p><b>File/Directory:</b> <code>library/core/src/unicode</code></p>
    </div>
</div>
<h3>📦 aho-corasick-1.1.4</h3>
<p><b>Authors:</b> Andrew Gallant &#60;jamslam@gmail.com&#62;</p>
<p>""" + "word " * 30 + """</p>
<p><b>Notices:</b>
    <details>
        <summary><code>LICENSE-MIT</code></summary>
        <pre>
The MIT License (MIT)

    indented &#34;as is&#34;, """ + "x" * 80 + """
        </pre>
    </details>
</p>
</body></html>
"""
        words = "word " * 30
        self.assertEqual(rel.plain_text(page), "\n".join([
            "Copyright notices", "=================", "", "Contents", "--------", "", "- Short version", "",
            "Under Apache <https://a.example/apache> or https://a.example/mit.", "",
            "File/Directory: .", "", "Exceptions:", "", "    File/Directory: library/core/src/unicode", "",
            "📦 aho-corasick-1.1.4", "", "Authors: Andrew Gallant <jamslam@gmail.com>", "",
            words[:75].strip(), words[75:].strip(), "",
            "Notices:", "", "LICENSE-MIT", "", "The MIT License (MIT)", "", '    indented "as is", ' + "x" * 80,
        ]) + "\n")

    def test_embedded_works_exist_in_the_repository(self):
        repository = Path(__file__).resolve().parent.parent
        self.assertEqual([path for _, path in rel.EMBEDDED_WORKS if not (repository / path).is_file()], [])

    def test_embedded_works_lead_and_a_missing_one_fails(self):
        notices = self.notices(crate("anyhow", "MIT", {"LICENSE-MIT": text("MIT")}))
        title, path = rel.EMBEDDED_WORKS[0]
        self.assertIn(f"Works compiled into the engine\n{'=' * 78}\n\n{title}\n", notices)
        self.assertLess(notices.index(title), notices.index("anyhow 1.0.0"))
        (self.root / path).unlink()
        with self.assertRaisesRegex(ValueError, f"{re.escape(path)}: missing; EMBEDDED_WORKS"):
            self.notices(crate("anyhow", "MIT", {"LICENSE-MIT": text("MIT")}))

    def test_clarification_supplies_texts_for_its_version_only(self):
        self.write("licenses/bare/LICENSE-MIT", text("MIT", "bare upstream"))
        self.clarify({"name": "bare", "version": "0.11.0", "texts": [
            {"license": "MIT", "file": "bare/LICENSE-MIT", "source": "https://example.com/bare/v0.11.0/LICENSE-MIT"}]})
        bare = crate("bare", "MIT OR Apache-2.0", {}, version="0.11.0")
        notices = self.notices(bare)
        self.assertIn("    Used under: MIT: [1] (from https://example.com/bare/v0.11.0/LICENSE-MIT)\n", notices)
        self.assertIn("Copyright (c) bare upstream", notices)
        with self.assertRaisesRegex(ValueError, r"bare 0\.12\.0: licenses/clarifications\.json checked it at 0\.11\.0"):
            self.notices(crate("bare", "MIT OR Apache-2.0", {}, version="0.12.0"))
        self.clarify({"name": "bare", "version": "0.11.0", "texts": [
            {"license": "Zlib", "file": "bare/LICENSE-MIT", "source": "https://example.com"}]})
        with self.assertRaisesRegex(ValueError, "names Zlib, not an alternative of 'MIT OR Apache-2.0'"):
            self.notices(bare)
        # Without an entry such a crate has no text, and the error names every crate in that state.
        self.clarify()
        with self.assertRaisesRegex(ValueError, r"2 crate\(s\).*bare 0\.11\.0 \(MIT OR Apache-2\.0; files: none\); "
                                                r"other 1\.0\.0 \(MIT; files: LICENSE\)"):
            self.notices(bare, crate("other", "MIT", {"LICENSE": "See the MIT license."}))

    def test_bundled_work_is_written_under_its_crate(self):
        self.write("licenses/decorations/COPYING", "Copyright (c) the font's authors\nSIL OPEN FONT LICENSE Version 1.1\n")
        self.clarify({"name": "decorations", "version": "0.10.1", "bundled": [
            {"work": "the Title font", "license": "OFL-1.1", "file": "decorations/COPYING",
             "source": "https://example.com/font/COPYING"}]})
        decorations = crate("decorations", "MIT", {"LICENSE": text("MIT", "decorations")}, version="0.10.1",
                            fonts=["src/title/Title.ttf"])
        notices = self.notices(decorations)
        self.assertIn("decorations 0.10.1\n    License: MIT\n    Used under: MIT: [1]\n"
                      "    Bundles the Title font, under OFL-1.1: [2] (from https://example.com/font/COPYING)\n", notices)
        self.assertIn("[2] OFL-1.1, the Title font\nUsed by decorations 0.10.1\n", notices)
        self.assertIn("SIL OPEN FONT LICENSE Version 1.1", notices)
        decorations["version"] = "0.10.2"
        with self.assertRaisesRegex(ValueError, r"decorations 0\.10\.2: licenses/clarifications\.json checked it at 0\.10\.1"):
            self.notices(decorations)

    def test_font_files_need_a_bundled_entry_or_a_review(self):
        fonts = crate("fonts-lib", "MIT", {"LICENSE": text("MIT")}, fonts=["tests/fonts/Test.ttf"])
        with self.assertRaisesRegex(ValueError, r"fonts-lib 1\.0\.0: carries font files \(tests/fonts/Test\.ttf\) "
                                                "with neither a bundled entry nor a fonts_reviewed note"):
            self.notices(fonts)
        self.clarify({"name": "fonts-lib", "version": "1.0.0", "fonts_reviewed": "tests/fonts/ serves its tests."})
        self.assertIn("fonts-lib 1.0.0\n", self.notices(fonts))

    def fake_cargo(self, graph, members):
        """A `run` for collect_licenses over `graph` ({package: [(dependency, kind)]}): cargo tree walks the
        edge kinds that `-e` names from each `-p` root and prints them as cargo does; cargo metadata lists
        every package, so the dev-only and build-only ones too."""
        calls = []

        def run(command, cwd=None):
            calls.append(command)
            self.assertEqual(cwd, self.root)
            if command[:2] == ["cargo", "tree"]:
                kinds, lines, seen = command[command.index("-e") + 1].split(","), [], set()

                def walk(name):
                    path = f" ({self.root / 'members' / name})" if name in members else ""
                    macro = " (proc-macro)" if name.endswith("_derive") else ""
                    lines.append(f"{name} v1.0.0{path}{macro}{' (*)' if name in seen else ''}")
                    if name not in seen:
                        seen.add(name)
                        for dependency, kind in graph[name]:
                            if kind in kinds:
                                walk(dependency)

                for name in [command[i + 1] for i, arg in enumerate(command) if arg == "-p"]:
                    walk(name)
                    lines.append("")
                return "\n".join(lines)
            if command[:2] == ["cargo", "metadata"]:
                def package(name):
                    folder = "members" if name in members else "registry"
                    return {"id": f"{folder}+{name}#1.0.0", "name": name, "version": "1.0.0", "license": "MIT",
                            "license_file": None, "repository": f"https://example.com/{name}",
                            "manifest_path": str(self.root / folder / name / "Cargo.toml")}
                return json.dumps({"packages": [package(name) for name in graph],
                                   "workspace_members": [f"members+{name}#1.0.0" for name in members]})
            outputs = {("cargo", "fetch"): "", ("rustc", "--print"): f"{self.root / 'sysroot'}\n",
                       ("rustc", "--version"): "rustc 1.0.0 (fake)\n"}
            return outputs[tuple(command[:2])]

        return run, calls

    def test_collect_follows_normal_edges_from_the_shipped_packages(self):
        graph = {"example-01-demo": [("tungsten", "normal"), ("criterion", "dev")],
                 "example-02-bare": [("tungsten", "normal")], "tungsten-launcher": [("libc", "normal")],
                 "tungsten": [("serde", "normal"), ("cc", "build")], "serde": [("serde_derive", "normal")],
                 "serde_derive": [], "libc": [], "cc": [], "criterion": [("serde", "normal")]}
        members = {"example-01-demo", "example-02-bare", "tungsten-launcher", "tungsten"}
        for name in set(graph) - members:
            self.write(f"registry/{name}/Cargo.toml", f'[package]\nname = "{name}"\n')
            self.write(f"registry/{name}/LICENSE-MIT", text("MIT", name))
        self.write("registry/serde/NOTICE", "serde's notice\n")
        self.write("registry/serde/README.md", "not a license file\n")
        self.write("registry/libc/tests/fonts/Test.TTF", b"font")
        self.write(f"sysroot/{rel.STD_NOTICES_SOURCE}", "<html>standard library notices</html>\n")
        run, calls = self.fake_cargo(graph, members)
        data = rel.collect_licenses(self.root, LINUX, run=run)
        # Build-only (cc), dev-only (criterion) and workspace crates stay out; the launcher is a root.
        self.assertEqual([c["name"] for c in data["crates"]], ["libc", "serde", "serde_derive"])
        self.assertEqual(calls[0], ["cargo", "fetch", "--locked", "--target", LINUX])
        tree = next(command for command in calls if command[:2] == ["cargo", "tree"])
        self.assertEqual((tree[tree.index("-e") + 1], tree[tree.index("--target") + 1]), ("normal", LINUX))
        self.assertEqual([tree[i + 1] for i, arg in enumerate(tree) if arg == "-p"],
                         ["example-01-demo", "example-02-bare", "tungsten-launcher"])
        libc, serde, _ = data["crates"]
        self.assertEqual(sorted(serde["files"]), ["LICENSE-MIT", "NOTICE"])
        self.assertIn("Copyright (c) serde", serde["files"]["LICENSE-MIT"])
        self.assertEqual((libc["fonts"], serde["fonts"]), (["tests/fonts/Test.TTF"], []))
        self.assertEqual((data["target"], data["rustc"]), (LINUX, "rustc 1.0.0 (fake)"))
        self.assertEqual(data["rust_std_notices"], "<html>standard library notices</html>\n")
        shutil.rmtree(self.root / "registry/serde")
        with self.assertRaisesRegex(ValueError, "serde 1.0.0: no source at .*; run cargo fetch"):
            rel.collect_licenses(self.root, LINUX, run=run)
        self.write("registry/serde/Cargo.toml", "")
        (self.root / "sysroot" / rel.STD_NOTICES_SOURCE).unlink()
        with self.assertRaisesRegex(ValueError, "COPYRIGHT-library.html: missing"):
            rel.collect_licenses(self.root, LINUX, run=run)

    def archive_text(self, archive, name):
        with zipfile.ZipFile(archive) as zipped:
            return zipped.read(name).decode()

    def test_package_writes_one_notices_file_into_each_archive(self):
        for target, suffix in ((LINUX, ""), (WINDOWS, ".exe")):
            with self.subTest(target=target):
                self.bins(target, suffix)
                archive = self.package("v0.26.0", target)
                notices = self.archive_text(archive, f"{archive.name.removesuffix('.zip')}/{rel.NOTICES}")
                self.assertTrue(notices.startswith(f"Third-party notices: Tungsten examples for {target}\n"))
                self.assertIn("anyhow 1.0.0\n    License: MIT OR Apache-2.0\n    Used under: MIT: [1]\n", notices)
                # The standard library's notices close the file, as text.
                self.assertTrue(notices.endswith(f"\n\nThe Rust standard library (rustc 1.0.0 (fake))\n{'=' * 78}"
                                                 "\n\nstd notices\n"), notices[-200:])
                self.assertFalse([path for path in self.members(archive) if path.endswith(".html")])
                self.assertIn(f"Tungsten is under the MIT license: LICENSE.txt. {rel.NOTICES} lists the third-party "
                              "software built into the programs, the Rust standard library among it,",
                              self.readme_text(archive))

    def test_package_fails_without_license_data_or_an_entry(self):
        self.bins(LINUX, "")
        self.licenses(LINUX, [crate("bare", "MIT", {}), crate("anyhow", "MIT", {"LICENSE": text("MIT")})])
        with self.assertRaisesRegex(ValueError, r"1 crate\(s\).*bare 1\.0\.0 \(MIT; files: none\)"):
            self.package("v0.26.0", LINUX)
        self.licenses(WINDOWS, [])
        with self.assertRaisesRegex(ValueError, f"license data for {WINDOWS}, not {LINUX}"):
            self.package("v0.26.0", LINUX)
        (self.root / "target" / rel.LICENSE_DATA).unlink()
        with self.assertRaisesRegex(ValueError, r"licenses\.json: missing; the build job's `release\.py licenses`"):
            self.package("v0.26.0", LINUX)
        self.assertFalse((self.root / "dist").exists())

    def test_package_ships_the_template_from_its_folder(self):
        self.template()
        for target, suffix in ((LINUX, ""), (WINDOWS, ".exe")):
            with self.subTest(target=target):
                self.bins(target, suffix)
                archive = self.package("v0.26.0", target)
                names = set(self.members(archive))
                # The template ships under its player-facing name (TITLES).
                exe = f"Template{suffix}"
                for path in (exe, f"data/bin/x86-64/{exe}", f"data/bin/x86-64-v3/{exe}",
                             "data/templates/basic/tungsten.json", "data/templates/basic/input.json",
                             "data/templates/basic/assets/manifest.json", "data/tungsten.json", "LICENSE.txt"):
                    self.assertIn(path, names)
                for path in ("data/templates/basic/Cargo.toml", "data/templates/basic/src/main.rs"):
                    self.assertNotIn(path, names, "only what the game reads")
                self.assertFalse([name for name in names if "tungsten-template-basic" in name], names)
                self.assertFalse([name for name in names if name.endswith((".debug", ".pdb"))])
                if not suffix:
                    self.assertIn((archive.name.removesuffix(".zip"), "Template"), self.strips)
                    self.assertIn(("x86-64-v3", "Template"), self.strips)

    def test_readme_names_the_template_and_its_log_folder(self):
        self.template()
        for target, suffix, run, folder in (
                (LINUX, "", "./Template", "~/.local/state/tungsten-template-basic/logs"),
                (WINDOWS, ".exe", "Template.exe", "%LOCALAPPDATA%\\tungsten-template-basic\\logs")):
            with self.subTest(target=target):
                self.bins(target, suffix)
                archive = self.package("v0.26.0", target)
                readme = self.archive_text(archive, f"{archive.name.removesuffix('.zip')}/README.txt")
                self.assertRegex(readme, rf"\n  {re.escape(run)} +the starting game every new Tungsten project gets\n")
                self.assertIn(f"Template's logs and crash reports go to {folder}.", self.readme_text(archive))

    def test_package_ships_a_folder_game_example_from_its_folder(self):
        """An example whose folder holds its own tungsten.json runs from it, as a template does: its
        config, bindings and assets ship under its folder, and its log folder joins the README;
        the other examples keep the shared root files (D-196)."""
        self.template()
        self.write("examples/01_demo/tungsten.json", '{ "game": { "id": "demo-game" } }')
        self.write("examples/01_demo/input.json", "{}")
        self.write("examples/01_demo/src/main.rs", "fn main() {}")
        self.assertEqual(rel.folder_games(self.root), [("tungsten-template-basic", "templates/basic"),
                                                       ("example-01-demo", "examples/01_demo")])
        self.bins(LINUX, "")
        archive = self.package("v0.26.0", LINUX)
        names = set(self.members(archive))
        for path in ("example-01-demo", "data/bin/x86-64/example-01-demo", "data/examples/01_demo/tungsten.json",
                     "data/examples/01_demo/input.json", "data/examples/01_demo/assets/manifest.json",
                     "data/templates/basic/tungsten.json", "data/tungsten.json", "data/input.json",
                     "data/assets/manifest.json"):
            self.assertIn(path, names)
        for path in ("data/examples/01_demo/Cargo.toml", "data/examples/01_demo/src/main.rs"):
            self.assertNotIn(path, names, "only what the game reads")
        readme = self.readme_text(archive)
        self.assertIn("example-01-demo's logs and crash reports go to ~/.local/state/demo-game/logs.", readme)
        self.assertIn("Template's logs and crash reports go to ~/.local/state/tungsten-template-basic/logs.",
                      readme)

    def test_the_fixtures_crate_is_not_shipped(self):
        """A workspace member that no archive carries: the test-only fixtures crate (D-193)."""
        self.edit("Cargo.toml", '    "examples/02_bare",\n', '    "examples/02_bare",\n    "examples/03_fixtures",\n')
        self.write("examples/03_fixtures/Cargo.toml", '[package]\nname = "example-03-fixtures"\n')
        self.write("examples/03_fixtures/assets/manifest.json", "{}")
        self.assertEqual([d for _, d in rel.members(self.root, "examples")],
                         ["examples/01_demo", "examples/02_bare", "examples/03_fixtures"])
        self.assertEqual(rel.examples(self.root),
                         [("example-01-demo", "examples/01_demo"), ("example-02-bare", "examples/02_bare")])
        self.assertEqual(rel.shipped_packages(self.root), ["example-01-demo", "example-02-bare", LAUNCHER])
        # Packaging needs no fixtures binary, and neither it nor its assets reach the archive.
        self.bins(LINUX, "")
        names = list(self.members(self.package("v0.26.0", LINUX)))
        self.assertIn("example-02-bare", names)
        self.assertIn("data/examples/01_demo/assets/manifest.json", names)
        self.assertFalse([name for name in names if "fixtures" in name], names)

    def test_shipped_packages_include_the_templates(self):
        self.assertEqual(rel.templates(self.root), [])
        self.assertEqual(rel.shipped_packages(self.root), ["example-01-demo", "example-02-bare", LAUNCHER])
        self.template()
        self.assertEqual(rel.templates(self.root), [("tungsten-template-basic", "templates/basic")])
        self.assertEqual(rel.shipped_packages(self.root),
                         ["example-01-demo", "example-02-bare", "tungsten-template-basic", LAUNCHER])

    def test_folders_match_the_launcher(self):
        repo = Path(__file__).resolve().parent.parent
        source = (repo / "tools/launcher/src/main.rs").read_text()
        table = re.search(r"const FOLDERS: \[\(&str, &str\); \d+\] = \[(.*?)\];", source, re.S)
        folders = re.findall(r'\("([^"]+)", "([^"]+)"\)', table[1])
        self.assertEqual(folders, [(rel.title(name), folder) for name, folder in rel.folder_games(repo)])
        self.assertIn(("Platformer", "examples/01_platformer"), folders)
        self.assertEqual(re.search(r'const DATA: &str = "([^"]+)";', source)[1], rel.DATA)

    def test_every_shipped_package_has_a_title(self):
        """Players see each build under its TITLES name; a package without one would show its own."""
        repo = Path(__file__).resolve().parent.parent
        shipped = [name for name, _ in rel.examples(repo) + rel.templates(repo)]
        self.assertEqual(sorted(rel.TITLES), sorted(shipped))
        shown = [rel.title(name) for name in shipped]
        self.assertEqual(len(set(map(str.lower, shown))), len(shown), "titles differ, ignoring case")
        self.assertFalse(set(map(str.lower, shown)) & {rel.DATA, "readme", "license"})

    def test_the_workflow_excludes_every_unshipped_member(self):
        """The release workflow's build of the shipped binaries leaves out each `NOT_SHIPPED` member, whose binary
        would ship otherwise."""
        repo = Path(__file__).resolve().parent.parent
        workflow = (repo / ".github/workflows/release.yml").read_text()

        def built(text):
            build = re.search(r"cargo build --release(?:[^\n]*\\\n)*[^\n]*", text)
            self.assertIn("--bins", build[0])
            return rel.NOT_SHIPPED - set(re.findall(r"--exclude\s+([\w-]+)", build[0]))

        self.assertEqual(built(workflow), set())
        for name in sorted(rel.NOT_SHIPPED):
            dropped = re.sub(rf"--exclude\s+{re.escape(name)}(?![\w-])", "", workflow)
            self.assertEqual(built(dropped), {name}, "the check fails on a workflow without the exclude")

    def test_levels_match_the_launcher(self):
        source = (Path(__file__).resolve().parent.parent / "tools/launcher/src/main.rs").read_text()
        levels = re.search(r"const LEVELS: \[&str; \d+\] = \[([^\]]*)\]", source)
        self.assertEqual(tuple(re.findall(r'"([^"]+)"', levels[1])), rel.LEVELS)
        self.assertEqual(rel.LEVELS[-1], rel.BASELINE)

    def test_cli_exit_codes(self):
        def run(*argv):
            out, err = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                code = rel.main(["--root", str(self.root), *argv])
            return code, out.getvalue() + err.getvalue()

        code, output = run("check")
        self.assertEqual(code, 0)
        self.assertIn("workspace 0.26.0", output)
        self.assertEqual(run("version"), (0, "0.26.0\n"))
        self.assertIn("rehearsal", run("check", "v0.0.0-test")[1])
        self.assertEqual(run("check", "v0.25.0")[0], 1)
        self.assertEqual(run("cut", "0.27.0", "--date", "2026-10-01")[0], 0)
        self.assertEqual(run("check", "v0.27.0")[0], 0)
        self.assertEqual(run("notes", "v9.9.9")[0], 1)
        self.assertEqual(run("package", "v0.27.0", "x86_64-unknown-linux-gnu", "--out", str(self.root / "d"))[0], 1)
        self.assertEqual(run("notices", str(self.root / "none.json"), "--out", str(self.root / "n"))[0], 1)
        self.write("data.json", json.dumps(license_data(LINUX, [crate("anyhow", "MIT", {"LICENSE": text("MIT")})])))
        code, output = run("notices", str(self.root / "data.json"), "--out", str(self.root / "n"))
        self.assertEqual(code, 0, output)
        self.assertIn(f"{LINUX}: notices of 1 crates", output)
        self.assertTrue((self.root / "n" / rel.NOTICES).read_text(encoding="utf-8").endswith("\n\nstd notices\n"))
        self.assertEqual([path.name for path in (self.root / "n").iterdir()], [rel.NOTICES])


class Run(unittest.TestCase):
    """`just release KIND` on a real temporary repository; its steps and the preflight are faked."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        base = Path(temp.name)
        self.root = base / "work"
        self.root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Release Test")
        self.git("config", "user.email", "release@example.invalid")
        self.git("config", "commit.gpgSign", "false")
        self.git("config", "tag.gpgSign", "false")
        self.git("config", "core.hooksPath", str(base / "no-hooks"))
        for path, text in (("Cargo.toml", CARGO), ("CHANGELOG.md", CHANGELOG), ("Cargo.lock", "lock 0.26.0\n"),
                           ("DESIGN.md", "Workspace `v0.26.0`; release summary.\n"), ("README.md", "# Engine\n")):
            (self.root / path).write_text(text)
        self.git("add", ".")
        self.git("commit", "-q", "-m", "chore(release): 0.26.0 lighting")
        self.git("tag", "-a", "v0.26.0", "-m", "Tungsten 0.26.0")
        self.git("tag", "-a", "v0.27.0-rc.1", "-m", "A candidate, not a final release")
        self.git("init", "-q", "--bare", str(base / "origin.git"))
        self.git("remote", "add", "origin", str(base / "origin.git"))
        self.git("switch", "-q", "-c", "0.27")
        self.steps, self.preflights, self.failing, self.ci_passes = [], [], None, True

    CI = ("ci",)  # the CI gate's place among the steps

    def git(self, *args):
        return rel.git(self.root, *args)

    def step(self, root, command):
        self.steps.append(tuple(command))
        if tuple(command) == rel.LOCK:
            (root / "Cargo.lock").write_text("lock 0.27.0\n")
        return tuple(command) != self.failing

    def preflight(self, root, version, rehearsal=False):
        self.preflights.append((version, rehearsal))
        return 0

    def ci(self, root):
        self.steps.append(self.CI)
        return self.ci_passes

    def release(self, kind, summary=None, dry_run=False):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            errors = rel.release_run(self.root, kind, summary, dry_run, DATE, self.step, self.preflight, self.ci)
        return errors, out.getvalue()

    def snapshot(self):
        return (self.git("status", "--porcelain"), self.git("rev-parse", "HEAD"),
                {p: (self.root / p).read_text() for p in rel.CUT_PATHS})

    def test_minor_cuts_checks_and_commits_its_four_paths(self):
        errors, out = self.release("minor", "lighting and tools")
        self.assertEqual(errors, [], out)
        self.assertEqual(self.steps, [self.CI, rel.RATCHET, rel.LOCK, *rel.CHECKS])
        self.assertEqual(self.git("log", "-1", "--format=%s"), "chore(release): 0.27.0 lighting and tools")
        self.assertEqual(sorted(self.git("show", "--name-only", "--format=", "HEAD").split()),
                         sorted(rel.CUT_PATHS))
        self.assertEqual((self.git("status", "--porcelain"), self.preflights), ("", [("0.27.0", False)]))
        self.assertIn("Release 0.27.0 (minor) on 0.27, after v0.26.0: cutting.", out)
        # A rerun finds the commit and repeats the preflight alone.
        self.steps = []
        errors, out = self.release("minor", "lighting and tools")
        self.assertEqual((errors, self.steps, self.preflights[-1]), ([], [], ("0.27.0", False)))
        self.assertIn("the release commit is in place", out)

    def test_minor_refuses_a_branch_named_otherwise(self):
        self.git("switch", "-q", "-c", "feature")
        before = self.snapshot()
        errors, _ = self.release("minor", "lighting")
        self.assertIn("release 0.27.0 runs on branch 0.27, not feature", errors)
        self.assertEqual((self.snapshot(), self.steps, self.preflights), (before, [], []))

    def test_rehearsal_tag_and_kinds_not_switched_on(self):
        sha = self.git("rev-parse", "--short=7", "HEAD")
        before = self.snapshot()
        errors, out = self.release("rehearsal")
        self.assertEqual(errors, [], out)
        self.assertEqual(self.preflights, [(f"0.0.0-test.20261001.g{sha}", True)])
        self.assertEqual((self.snapshot(), self.steps), (before, []))
        self.git("tag", "-a", f"v0.0.0-test.20261001.g{sha}", "-m", "An earlier attempt")
        self.release("rehearsal")
        self.assertEqual(self.preflights[-1], (f"0.0.0-test.20261001.g{sha}.2", True))
        for kind in ("patch", "major", "rc", "promote"):
            errors, _ = self.release(kind, "lighting")
            self.assertIn("9.8", " ".join(errors), kind)
        self.assertEqual(self.steps, [])

    def test_a_73_character_subject_is_refused_before_any_write(self):
        before = self.snapshot()
        errors, _ = self.release("minor", "x" * 50)
        self.assertIn("73 characters, over 72", " ".join(errors))
        self.assertEqual((self.snapshot(), self.steps, self.preflights), (before, [], []))
        self.assertEqual(self.release("minor", "x" * 49)[0], [])

    def test_a_failed_check_leaves_the_cut_uncommitted_and_a_rerun_resumes_at_the_checks(self):
        head = self.git("rev-parse", "HEAD")
        self.failing = ("just", "smoke")
        errors, _ = self.release("minor", "lighting")
        self.assertIn("just smoke failed; the cut stays uncommitted", " ".join(errors))
        self.assertEqual(self.git("rev-parse", "HEAD"), head)
        self.assertEqual(rel.check_tree(self.root).version, "0.27.0")
        self.assertEqual(sorted(rel.changed_paths(self.root)), sorted(rel.CUT_PATHS))
        self.assertEqual(self.preflights, [])
        self.failing, self.steps = None, []
        errors, out = self.release("minor", "lighting")
        self.assertEqual(errors, [], out)
        self.assertIn("the cut is in place; resuming at the checks", out)
        self.assertEqual(self.steps, [self.CI, *rel.CHECKS])
        self.assertEqual(self.git("log", "-1", "--format=%s"), "chore(release): 0.27.0 lighting")
        self.assertEqual(self.git("rev-parse", "HEAD~1"), head)

    def test_ci_that_hasnt_passed_on_head_refuses_before_any_write_and_again_at_a_resume(self):
        before = self.snapshot()
        self.ci_passes = False
        errors, _ = self.release("minor", "lighting")
        self.assertIn("CI hasn't passed on HEAD; nothing is cut", " ".join(errors))
        self.assertEqual((self.snapshot(), self.steps, self.preflights), (before, [self.CI], []))
        # A cut a failed check left in place asks CI again before the checks resume.
        self.ci_passes, self.failing = True, ("just", "smoke")
        self.release("minor", "lighting")
        self.ci_passes, self.failing, self.steps = False, None, []
        errors, _ = self.release("minor", "lighting")
        self.assertIn("CI hasn't passed on HEAD; the cut stays uncommitted", " ".join(errors))
        self.assertEqual((self.steps, self.preflights), ([self.CI], []))
        self.assertEqual(sorted(rel.changed_paths(self.root)), sorted(rel.CUT_PATHS))

    def test_the_ci_gate_asks_about_head_on_origins_branch_and_refuses_when_the_lookup_fails(self):
        calls = []
        pre = types.SimpleNamespace(github_repository=lambda url: "owner/repo",
                                    ci_gate=lambda *args: calls.append(args) or [])
        with patch.object(rel, "load_preflight", return_value=pre):
            self.assertTrue(rel.run_ci_gate(self.root))
        self.assertEqual(calls, [(self.root, "owner/repo", "origin", "0.27", self.git("rev-parse", "HEAD"))])

        def unreachable(*args):
            raise ValueError("GitHub lookup failed: HTTP 502")

        pre.ci_gate = unreachable
        err = io.StringIO()
        with patch.object(rel, "load_preflight", return_value=pre), contextlib.redirect_stderr(err):
            self.assertFalse(rel.run_ci_gate(self.root))
        self.assertIn("ERROR: the CI lookup failed: GitHub lookup failed: HTTP 502", err.getvalue())

    def test_a_dirty_tree_outside_the_cut_is_refused(self):
        (self.root / "README.md").write_text("# Engine, edited\n")
        errors, _ = self.release("minor", "lighting")
        self.assertIn("the tree is dirty (README.md)", " ".join(errors))
        self.assertEqual(self.steps, [])

    def test_dry_run_prints_the_version_and_the_chain_and_writes_nothing(self):
        before = self.snapshot()
        errors, out = self.release("minor", dry_run=True)
        self.assertEqual(errors, [], out)
        self.assertIn("Release 0.27.0 (minor)", out)
        self.assertIn(f"  {rel.CI_GATE}\n", out)
        for command in (rel.RATCHET, rel.LOCK, *rel.CHECKS):
            self.assertIn(f"  {' '.join(command)}\n", out)
        self.assertIn("chore(release): 0.27.0 <summary>", out)
        self.assertEqual((self.snapshot(), self.steps, self.preflights), (before, [], []))
        errors, out = self.release("rehearsal", dry_run=True)
        self.assertEqual((errors, self.preflights), ([], []))
        self.assertIn("release-preflight.py 0.0.0-test.20261001.g", out)

    def test_cli_refuses_a_kind_not_switched_on(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(rel.main(["--root", str(self.root), "run", "patch", "fixes"]), 1)
        self.assertIn("9.8", err.getvalue())


if __name__ == "__main__":
    unittest.main()
