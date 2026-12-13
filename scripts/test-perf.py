#!/usr/bin/env python3
"""Synthetic tests for scripts/perf.py and scripts/perf_stats.py; no GPU or cargo."""

import contextlib
import io
import json
import math
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import perf  # noqa: E402
import perf_stats  # noqa: E402

APP = "[2026-10-29T00:00:00Z DEBUG tungsten::app] "
BENCH = "[2026-10-29T00:00:00Z DEBUG bench] "
CONFIG = {"bench": "physics", "preset": "default", "row": "physics", "knobs": {"balls": 8000}}
BACKEND = APP + "backend: Vulkan adapter: AMD Radeon 660M (RADV REMBRANDT) present_mode: immediate max_frame_latency: 1 timestamp_query: true"
GUARDS = [
    {"kind": "physics_max", "field": "sleeping", "max": 0},
    {"kind": "counter_min", "counter": "teleports", "min": 1},
]


def frame_line(total, update=6.0):
    return APP + f"frame: total={total:.2f}ms update={update:.2f}ms flush=0.10ms extract=1.00ms render=2.00ms"


def physics_log(frames, *, tail=0, config=CONFIG):
    """A bench log of `frames` frames plus `tail`: each frame's `frame:`,
    `systems:` and `physics:` lines, and the frame before's `bench:` line
    printed in the next frame, as the bench prints it."""
    lines = [BENCH.replace("DEBUG", "INFO ") + "bench-config: " + json.dumps(config), BACKEND]
    for index in range(frames + tail):
        if index > 0:
            lines.append(BENCH + f"bench: balls=8 teleports={index}")
        lines.append(frame_line(10.0 + index % 3))
        lines.append(APP + f"systems: physics_step={4.0 + index % 2:.2f}ms")
        lines.append(APP + f"physics: proxies=10 dynamic=8 sleeping=0 pairs={index} contacts=3")
    return "\n".join(lines) + "\n"


def row(**changes):
    base = {
        "name": "physics",
        "package": "example-02-bench",
        "folder": ".",
        "launch": {"bench": "physics", "preset": "default"},
        "resolution": [1920, 1080],
        "warmup": 2,
        "frames": 5,
        "repeat": 3,
        "gpu": False,
        "owned": [{"metric": "stage.update", "stats": ["p50"]}, {"metric": "system.physics_step", "stats": ["p50"]}],
        "guards": GUARDS,
        "known_drift": [],
        "budgets": [],
        "workload_version": 1,
    }
    base.update(changes)
    return base


def capture(updates=(10.0, 10.1, 9.9), **changes):
    """A schema-2 capture whose runs' `stage.update` p50s are `updates`."""
    runs = []
    for index, value in enumerate(updates, start=1):
        stats = {"stages": {"update": {"p50": value, "p95": value, "p99": value, "mean": value}}, "systems": {}, "counters": {}}
        runs.append({"index": index, "valid": True, "reasons": [], "digest": "d1", "rss_peak_kib": 100_000 + index, "cpu": stats, "gpu": None})
    data = {
        "schema": 2,
        "kind": "capture",
        "row": "physics",
        "sitting": None,
        "tree": {"commit": "abc1234", "dirty": "no", "ref": None},
        "build": {"flags": perf.ALIGNED_FLAGS, "package": "example-02-bench"},
        "workload": {"version": 1, "config": {"knobs": {"balls": 8000}}, "script_sha256": None, "resolution": [1920, 1080], "warmup": 120, "frames": 300, "tail": 0},
        "renderer": {"backend": "Vulkan", "adapter": "AMD", "present_mode": "immediate", "max_frame_latency": 1},
        "machine": {"fingerprint": "236ad1576f1c"},
        "valid": True,
        "runs": runs,
    }
    for key, value in changes.items():
        data[key] = value
    return data


OWNED = [{"metric": "stage.update", "stats": ["p50"]}]


class Parsing(unittest.TestCase):
    def test_companion_lines_attach_to_the_frame_before_them(self):
        log = perf_stats.parse_log(physics_log(3))
        self.assertEqual(len(log.frames), 3)
        self.assertEqual(log.frames[0].bench, {"balls": 8.0, "teleports": 1.0}, "frame 1's bench prints in frame 2")
        self.assertIsNone(log.frames[2].bench, "the last frame's bench line never printed")
        self.assertEqual(log.frames[1].physics["pairs"], 1.0)
        self.assertEqual(log.backend["present_mode"], "immediate")
        self.assertEqual(json.loads(log.bench_config)["row"], "physics")

    def test_a_chemistry_line_reads_as_counters_outside_the_digest(self):
        plain = physics_log(3)
        lines = plain.splitlines()
        chemistry = []
        for line in lines:
            chemistry.append(line)
            if "physics: " in line:
                count = len([seen for seen in chemistry if "physics: " in seen])
                chemistry.append(APP + f"chemistry: runs=1 taken={count} take=0.25ms handler.steam=3 handler.steam.time=1.50ms")
        text = "\n".join(chemistry) + "\n"
        log = perf_stats.parse_log(text)
        self.assertEqual(log.orphans, 0)
        self.assertEqual(log.frames[1].chemistry["taken"], 2.0)
        self.assertEqual(log.frames[0].chemistry["handler.steam.time"], 1.5)
        stats = perf_stats.cpu_stats(log.frames)
        self.assertIn("chemistry.take", stats["counters"])
        self.assertIn("chemistry.handler.steam", stats["counters"])
        self.assertEqual(
            perf_stats.digest(log.frames),
            perf_stats.digest(perf_stats.parse_log(plain).frames),
            "the digest hashes physics: and bench: lines alone",
        )

    def test_orphans_and_values(self):
        log = perf_stats.parse_log(APP + "systems: a=1.00ms\n" + frame_line(9.0) + "\n" + APP + "counters: draw_calls=12 upload_bytes=n/a")
        self.assertEqual(log.orphans, 1)
        self.assertEqual(log.frames[0].counters, {"draw_calls": 12.0, "upload_bytes": None})

    def test_cpu_stats_group_stages_systems_and_counters(self):
        frames = perf_stats.parse_log(physics_log(4)).frames
        stats = perf_stats.cpu_stats(frames)
        self.assertEqual(set(stats["stages"]["update"]), {"p50", "p95", "p99", "mean"})
        self.assertIn("unattributed", stats["stages"])
        self.assertIn("physics_step", stats["systems"])
        self.assertIn("bench.teleports", stats["counters"])
        self.assertIn("physics.pairs", stats["counters"])

    def test_startup_line_reads_as_metrics(self):
        startup = APP + "startup: window=3.00ms renderer=40.00ms boot=0.00ms load=900.50ms sprites=n/a sounds=n/a pack=n/a startup=2.00ms audio=80.00ms first_frame=1100.00ms loaded=1050.00ms boot_frames=0 slice_max=0.00ms"
        text = physics_log(4) + startup + "\n"
        log = perf_stats.parse_log(text)
        self.assertEqual(log.startup["loaded"], 1050.0)
        self.assertIsNone(log.startup["sprites"], "n/a is not measured")
        self.assertEqual(log.orphans, 0, "a startup line is the run's, not a frame's")
        measured = perf_stats.analyze(text, 1, 3, [])["measured"]
        stats = perf_stats.cpu_stats(measured)["startup"]
        self.assertEqual(stats["loaded"], {"p50": 1050.0, "p95": 1050.0, "p99": 1050.0, "mean": 1050.0}, "one sample a run")
        self.assertEqual(stats["boot_frames"]["mean"], 0.0)
        self.assertNotIn("sprites", stats)
        # Per-run values, as a verdict reads them.
        runs = [{"cpu": {"startup": {"loaded": {"mean": value}}}} for value in (1050.0, 1040.0)]
        self.assertEqual(perf_stats.metric_values({"runs": runs}, "startup.loaded", "mean"), [1050.0, 1040.0])
        self.assertEqual(perf_stats.cpu_stats(perf_stats.parse_log(physics_log(4)).frames)["startup"], {}, "no line, no startup")

    def test_percentiles_are_nearest_rank(self):
        summary = perf_stats.summarize([float(value) for value in range(1, 101)])
        self.assertEqual((summary["p50"], summary["p95"], summary["p99"]), (50.0, 95.0, 99.0))
        self.assertIsNone(perf_stats.summarize([None]))


def gpu_log(frames, delays, *, tail=0):
    """A GPU run's log: each frame's `frame:` line, then the `gpu_passes:`
    lines of the frames `delays` says it reads back, `{frame: delay}`."""
    lines = [BACKEND]
    due = {}
    for frame, delay in delays.items():
        due.setdefault(frame + delay, []).append(frame)
    for number in range(1, frames + tail + 1):
        lines.append(frame_line(10.0))
        for measured in sorted(due.get(number, [])):
            lines.append(APP + f"gpu_passes: from={measured} scene={measured / 10:.2f}ms render_span=1.00ms")
    return "\n".join(lines) + "\n"


class FromAttribution(unittest.TestCase):
    """`gpu_passes: from=N` lines attach to frame N, whenever they print."""

    def test_a_warm_up_frames_sample_inside_the_window_is_dropped(self):
        # Warm-up 2: frame 2's sample prints in frame 3, the window's first.
        analysis = perf_stats.analyze(gpu_log(6, {2: 1}), 2, 3, [])
        self.assertTrue(all(frame.gpu_passes is None for frame in analysis["measured"]))
        self.assertEqual(analysis["log"].frames[1].gpu_passes["scene"], 0.2, "it stays with frame 2")

    def test_two_samples_read_in_one_frame_attach_to_their_own_frames(self):
        log = perf_stats.parse_log(gpu_log(6, {2: 2, 3: 1}))
        self.assertEqual(log.frames[1].gpu_passes["scene"], 0.2)
        self.assertEqual(log.frames[2].gpu_passes["scene"], 0.3)
        self.assertNotIn("from", log.frames[1].gpu_passes)

    def test_the_windows_last_frames_are_sampled_from_the_tail(self):
        delays = {frame: 3 for frame in range(1, 8)}
        analysis = perf_stats.analyze(gpu_log(7, delays, tail=4), 2, 5, [], gpu=True)
        self.assertEqual(analysis["problems"], [])
        self.assertTrue(all(frame.gpu_passes for frame in analysis["measured"]))
        short = perf_stats.analyze(gpu_log(7, delays), 2, 5, [], gpu=True)
        self.assertIn("GPU timings on 2 of 5 window frames, under 95%", short["problems"])

    def test_a_window_under_95_percent_sampled_is_invalid(self):
        delays = {frame: 1 for frame in range(1, 101) if frame != 50}
        ok = perf_stats.analyze(gpu_log(100, delays, tail=4), 0, 100, [], gpu=True)
        self.assertEqual(ok["problems"], [], "99 of 100 sampled")
        sparse = {frame: 1 for frame in range(1, 101) if frame % 10}
        bad = perf_stats.analyze(gpu_log(100, sparse, tail=4), 0, 100, [], gpu=True)
        self.assertIn("GPU timings on 90 of 100 window frames, under 95%", bad["problems"])
        no_timestamps = gpu_log(100, {}).replace("timestamp_query: true", "timestamp_query: false")
        self.assertEqual(perf_stats.analyze(no_timestamps, 0, 100, [], gpu=True)["problems"], [])


class Guards(unittest.TestCase):
    def test_guards_pass_and_fail(self):
        frames = perf_stats.parse_log(physics_log(5)).frames
        results = [perf_stats.evaluate_guard(guard, frames) for guard in GUARDS]
        self.assertTrue(all(result["ok"] for result in results), results)
        failing = perf_stats.evaluate_guard({"kind": "counter_min", "counter": "teleports", "min": 3}, frames)
        self.assertFalse(failing["ok"])
        self.assertIn("first: measured frame 1", failing["detail"])
        const = perf_stats.evaluate_guard({"kind": "counter_const", "counter": "teleports"}, frames)
        self.assertFalse(const["ok"])

    def test_analysis_reports_missing_frames_and_guards(self):
        analysis = perf_stats.analyze(physics_log(4), 2, 5, GUARDS)
        self.assertIn("2 measured frames of 5 (4 logged, 2 warm-up)", analysis["problems"])


class Digest(unittest.TestCase):
    def test_the_last_window_frames_bench_line_and_the_tail_stay_out(self):
        without = perf_stats.analyze(physics_log(7), 2, 5, [])["digest"]
        with_tail = perf_stats.analyze(physics_log(7, tail=4), 2, 5, [])["digest"]
        self.assertEqual(without, with_tail)
        frames = perf_stats.parse_log(physics_log(7, tail=4)).frames[2:7]
        self.assertIsNotNone(frames[-1].bench, "the tail printed the last frame's bench line")

    def test_a_workload_change_moves_the_digest(self):
        base = perf_stats.analyze(physics_log(7), 2, 5, [])["digest"]
        moved = perf_stats.analyze(physics_log(7).replace("pairs=3", "pairs=99"), 2, 5, [])["digest"]
        self.assertNotEqual(base, moved)


class Provenance(unittest.TestCase):
    def git(self, repo, *args):
        return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()

    def test_an_export_records_its_refs_commit_and_the_tree_its_own(self):
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory) / "repo"
            repo.mkdir()
            self.git(repo, "init", "-q")
            self.git(repo, "config", "user.email", "t@example.com")
            self.git(repo, "config", "user.name", "t")
            (repo / "a.txt").write_text("one\n")
            self.git(repo, "add", "a.txt")
            self.git(repo, "commit", "-q", "-m", "one")
            self.git(repo, "tag", "v1")
            first = self.git(repo, "rev-parse", "--short", "HEAD")
            (repo / "a.txt").write_text("two\n")
            self.git(repo, "commit", "-q", "-am", "two")
            second = self.git(repo, "rev-parse", "--short", "HEAD")
            export = Path(directory) / "export"
            self.assertEqual(perf.tree_state(export, ref="v1", repo=repo), {"commit": first, "dirty": "no", "ref": "v1"})
            self.assertEqual(perf.tree_state(repo), {"commit": second, "dirty": "no", "ref": None})
            (repo / "a.txt").write_text("three\n")
            dirty = perf.tree_state(repo)["dirty"]
            self.assertTrue(dirty.startswith("yes (diff "), dirty)


class Comparability(unittest.TestCase):
    def test_each_hard_gate_suppresses_every_verdict(self):
        base = capture()
        cases = {
            "row": lambda c: c.update(row="ecs"),
            "workload version": lambda c: c["workload"].update(version=2),
            "knob balls": lambda c: c["workload"]["config"]["knobs"].update(balls=4000),
            "script": lambda c: c["workload"].update(script_sha256="beef"),
            "resolution": lambda c: c["workload"].update(resolution=[3840, 2160]),
            "warm-up": lambda c: c["workload"].update(warmup=60),
            "frames": lambda c: c["workload"].update(frames=150),
            "build flags": lambda c: c["build"].update(flags=perf.PLAIN_FLAGS),
            "backend": lambda c: c["renderer"].update(backend="Metal"),
            "adapter": lambda c: c["renderer"].update(adapter="Other"),
            "present mode": lambda c: c["renderer"].update(present_mode="fifo"),
            "max frame latency": lambda c: c["renderer"].update(max_frame_latency=2),
            "machine": lambda c: c["machine"].update(fingerprint="000000000000"),
            "physics workers": lambda c: c["machine"].update(physics_workers_env="1"),
        }
        for label, change in cases.items():
            with self.subTest(label=label):
                cand = capture(updates=(12.0, 12.1, 11.9))
                change(cand)
                report = perf_stats.compare(base, cand, OWNED)
                self.assertTrue(any(item.startswith(label) for item in report["hard"]), report["hard"])
                self.assertTrue(all(result["verdict"] is None for result in report["owned"]))
        report = perf_stats.compare(base, capture(updates=(12.0, 12.1, 11.9)), OWNED)
        self.assertEqual(report["hard"], [])
        self.assertEqual(report["owned"][0]["verdict"], "regressed")
        # A capture without the field ran at the engine's own count, as `auto` does.
        pinned = capture(updates=(12.0, 12.1, 11.9))
        pinned["machine"].update(physics_workers_env="auto")
        self.assertEqual(perf_stats.compare(base, pinned, OWNED)["hard"], [])
        both = capture()
        both["machine"].update(physics_workers_env="1")
        pinned["machine"].update(physics_workers_env="1")
        self.assertEqual(perf_stats.compare(both, pinned, OWNED)["hard"], [])

    def test_an_invalid_side_suppresses_verdicts(self):
        report = perf_stats.compare(capture(), capture(updates=(12.0, 12.1, 11.9), valid=False), OWNED)
        self.assertEqual(report["invalid"], ["candidate invalid"])
        self.assertIsNone(report["owned"][0]["verdict"])


class Verdicts(unittest.TestCase):
    """The `D-078` rule on the old runner's fixtures."""

    def test_labels_and_too_few_runs(self):
        judge = perf_stats.judge
        base = [10.0, 10.1, 9.9]
        self.assertEqual(judge(base, [11.0, 11.1, 10.9], 0.05, 0.05)["verdict"], "regressed")
        self.assertEqual(judge(base, [9.0, 9.1, 8.9], 0.05, 0.05)["verdict"], "improved")
        steady = judge([10.0, 10.02, 9.98], [10.01, 10.03, 9.99], 0.03, 0.05)
        self.assertEqual(steady["verdict"], "unchanged")
        self.assertLess(steady["interval"][0], 0.0)
        self.assertEqual(judge([10.0, 12.0, 8.0], [10.5, 12.5, 8.5], 0.03, 0.05)["verdict"], "noisy")
        few = judge([10.0, 10.0], [11.0, 11.0, 11.0], 0.05, 0.05)
        self.assertIsNone(few["verdict"])
        self.assertAlmostEqual(few["delta"], 1.0)
        self.assertAlmostEqual(few["delta_pct"], 10.0)

    def test_absolute_floors_and_rss_thresholds(self):
        judge = perf_stats.judge
        system, stage = perf_stats.TAU_ABS_MS["systems"], perf_stats.TAU_ABS_MS["stages"]
        small = judge([0.1] * 3, [0.115] * 3, perf_stats.TAU_REL["p95"], system)
        self.assertAlmostEqual(small["tau"], 0.02)
        self.assertEqual(small["verdict"], "unchanged")
        self.assertEqual(judge([0.1] * 3, [0.13] * 3, perf_stats.TAU_REL["p95"], system)["verdict"], "regressed")
        self.assertEqual(judge([0.5] * 3, [0.54] * 3, perf_stats.TAU_REL["p50"], stage)["verdict"], "unchanged")
        self.assertEqual(judge([0.5] * 3, [0.56] * 3, perf_stats.TAU_REL["p50"], stage)["verdict"], "regressed")
        rss = (perf_stats.RSS_TAU_REL, perf_stats.RSS_TAU_ABS_KIB)
        peaks = [100_000, 100_100, 99_900]
        self.assertEqual(judge(peaks, [peak + 500 for peak in peaks], *rss)["verdict"], "unchanged")
        self.assertEqual(judge(peaks, [peak + 3_000 for peak in peaks], *rss)["verdict"], "regressed")
        large = [400_000, 400_200, 399_800]
        self.assertEqual(judge(large, [peak + 2_000 for peak in large], *rss)["tau"], 8_000)
        self.assertEqual(judge(large, [peak + 14_000 for peak in large], *rss)["verdict"], "regressed")


class Rss(unittest.TestCase):
    def test_rss_is_judged_within_a_sitting_only(self):
        base, cand = capture(), capture()
        for run in cand["runs"]:
            run["rss_peak_kib"] += 60 * 1024
        across = perf_stats.compare(base, cand, OWNED)["rss"]
        self.assertIsNone(across["verdict"])
        self.assertIn("different sittings", across["note"])
        self.assertIsNotNone(across["cand"], "both values are still printed")
        base["sitting"] = cand["sitting"] = "20261029T000000Z"
        self.assertEqual(perf_stats.compare(base, cand, OWNED)["rss"]["verdict"], "regressed")
        cand["sitting"] = "20261030T000000Z"
        self.assertIsNone(perf_stats.compare(base, cand, OWNED)["rss"]["verdict"])


class Budgets(unittest.TestCase):
    def test_within_near_and_over(self):
        self.assertEqual(perf_stats.budget_verdict([10.0, 10.1, 9.9], 11.0), "within")
        self.assertEqual(perf_stats.budget_verdict([10.0, 10.1, 9.9], 10.0), "near")
        self.assertEqual(perf_stats.budget_verdict([10.0, 10.1, 9.9], 9.0), "over")
        self.assertIsNone(perf_stats.budget_verdict([10.0], 9.0))
        budget = {"metric": "stage.update", "stat": "p50", "ms": 9.0}
        report = perf_stats.compare(capture(), capture(), OWNED, [budget])
        self.assertEqual(report["budgets"][0]["verdict"], "over")


def fake_game(directory, log_text, *, report=None, exit_code=0):
    """An executable standing in for a game: it records its environment in
    `env-<n>.json`, writes a script report when asked, prints `log_text`
    and exits with `exit_code`."""
    script = Path(directory) / "fake-game"
    script.write_text(
        f"#!{sys.executable}\n"
        "import json, os, pathlib, sys\n"
        f"state = pathlib.Path({str(directory)!r})\n"
        "count = len(list(state.glob('env-*.json'))) + 1\n"
        "(state / f'env-{count}.json').write_text(json.dumps(dict(os.environ)))\n"
        f"report = {json.dumps(report)!r}\n"
        "if os.environ.get('TUNGSTEN_REPORT') and report != 'null':\n"
        "    pathlib.Path(os.environ['TUNGSTEN_REPORT']).write_text(report)\n"
        f"sys.stdout.write({log_text!r})\n"
        f"sys.exit({exit_code})\n"
    )
    script.chmod(0o755)
    return script


PROVENANCE = {"commit": "abc1234", "dirty": "no", "ref": None}


class Runner(unittest.TestCase):
    def run_capture(self, test_row, log_text, **kwargs):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        report = kwargs.pop("report", None)
        exit_code = kwargs.pop("exit_code", 0)
        binary = fake_game(root, log_text, report=report, exit_code=exit_code)
        out = root / "out"
        out.mkdir()
        with contextlib.redirect_stdout(io.StringIO()):
            result = self.capture_row(test_row, binary, root, out, kwargs)
        envs = [json.loads(path.read_text()) for path in sorted(root.glob("env-*.json"))]
        return result, envs, out

    @staticmethod
    def capture_row(test_row, binary, root, out, kwargs):
        return perf.capture_row(
            test_row, binary, root, out, flags=perf.ALIGNED_FLAGS, provenance=PROVENANCE, machine_info={"fingerprint": "f"},
            lister=kwargs.pop("lister", lambda: []), tree_reader=kwargs.pop("tree_reader", lambda: {"commit": "abc1234", "dirty": "no"}),
            **kwargs,
        )  # fmt: skip

    def test_a_bench_row_is_valid_with_its_config_guards_and_digest(self):
        capture, envs, out = self.run_capture(row(), physics_log(7))
        self.assertTrue(capture["valid"], capture["reasons"])
        self.assertEqual(len(capture["runs"]), 3)
        self.assertEqual(capture["workload"]["config"]["knobs"], {"balls": 8000})
        self.assertEqual(capture["renderer"]["adapter"], "AMD Radeon 660M (RADV REMBRANDT)")
        self.assertEqual(envs[0]["TUNGSTEN_SMOKE_FRAMES"], "7")
        self.assertEqual(envs[0]["TUNGSTEN_BENCH_PRESET"], "default")
        self.assertTrue((out / "capture.json").is_file() and (out / "README.md").is_file())

    def test_a_gpu_run_takes_tail_frames_and_digests_alike(self):
        lines, frame = [], 0
        for line in physics_log(11).splitlines():
            if "frame:" in line:
                frame += 1
                if frame > 1:
                    lines.append(APP + f"gpu_passes: from={frame - 1} scene=1.00ms render_span=2.00ms")
            lines.append(line)
        capture, envs, _ = self.run_capture(row(gpu=True, repeat=1), "\n".join(lines) + "\n")
        self.assertTrue(capture["valid"], capture["reasons"])
        timing, gpu = envs
        self.assertNotIn("TUNGSTEN_GPU_TIMING", timing)
        self.assertEqual(gpu["TUNGSTEN_GPU_TIMING"], "1")
        self.assertEqual(int(gpu["TUNGSTEN_SMOKE_FRAMES"]), 7 + perf.GPU_TAIL)
        self.assertEqual(capture["workload"]["tail"], perf.GPU_TAIL)

    def test_invalid_on_a_wrong_preset_a_short_window_an_exit_or_a_guard(self):
        wrong = {**CONFIG, "preset": "min"}
        cases = {
            "names preset min": (physics_log(7, config=wrong), 0),
            "measured frames of 5": (physics_log(4), 0),
            "exited with 1": (physics_log(7), 1),
        }
        for label, (text, code) in cases.items():
            with self.subTest(label=label):
                capture, _, _ = self.run_capture(row(repeat=1), text, exit_code=code)
                self.assertFalse(capture["valid"])
                self.assertTrue(any(label in reason for reason in capture["reasons"]), capture["reasons"])
        guarded = row(repeat=1, guards=[{"kind": "counter_min", "counter": "teleports", "min": 100}])
        capture, _, _ = self.run_capture(guarded, physics_log(7))
        self.assertFalse(capture["valid"])

    def script_row(self, **changes):
        script = {"steps": [{"frame": 2, "action": "start_run"}, {"frame": 3, "until": "end", "action": "hold"}],
                  "asserts": [{"probe": "pit", "path": "/balls", "op": "==", "value": 12000}]}  # fmt: skip
        return row(name="e01-pit", package="example-01-platformer", folder=".", launch={"script": script}, guards=[], repeat=1, **changes)

    def test_a_scripted_row_needs_its_report_to_pass(self):
        text = "\n".join(frame_line(10.0) for _ in range(7)) + "\n"
        capture, envs, out = self.run_capture(self.script_row(), text, report={"passed": True, "asserts": []})
        self.assertTrue(capture["valid"], capture["reasons"])
        self.assertIsNone(capture["workload"]["config"])
        self.assertEqual(capture["workload"]["script_sha256"], perf.script_sha256(self.script_row()))
        written = json.loads((out / "run-1" / "timing-script.json").read_text())
        self.assertEqual(written["frames"], 7)
        self.assertEqual(written["steps"][1]["until"], 7)
        self.assertEqual(written["steps"][-1], {"frame": 7, "assert": {"probe": "pit", "path": "/balls", "op": "==", "value": 12000}})
        self.assertIn("TUNGSTEN_USER_DIR", envs[0])
        self.assertNotIn("TUNGSTEN_SMOKE_FRAMES", envs[0])
        failed = {"passed": False, "asserts": [{"probe": "pit", "path": "/balls", "op": "==", "value": 12000, "actual": 3, "passed": False}]}
        capture, _, _ = self.run_capture(self.script_row(), text, report=failed)
        self.assertFalse(capture["valid"])
        self.assertIn("actual 3", " ".join(capture["reasons"]))
        capture, _, _ = self.run_capture(self.script_row(), text)
        self.assertIn("timing: no script report", " ".join(capture["reasons"]))

    def test_a_row_runs_to_its_own_deadline(self):
        deadlines = []
        real = perf.run_child

        def spy(*args, **kwargs):
            deadlines.append(kwargs["deadline_s"])
            return real(*args, **kwargs)

        with mock.patch.object(perf, "run_child", spy):
            for test_row in (row(repeat=1), row(repeat=1, deadline_per_frame_s=2.5)):
                capture, _, _ = self.run_capture(test_row, physics_log(7))
                self.assertTrue(capture["valid"], capture["reasons"])
        self.assertEqual([round(deadline, 6) for deadline in deadlines], [30.35, 47.5])

    def test_each_run_drops_its_binary_and_the_other_sides_from_the_page_cache_first(self):
        dropped = []
        with mock.patch.object(perf, "drop_page_cache", dropped.append):
            capture, _, _ = self.run_capture(row(repeat=2), physics_log(7), cold=[Path("/other/side")])
        self.assertTrue(capture["valid"], capture["reasons"])
        self.assertEqual([path.name for path in dropped], ["fake-game", "side", "fake-game", "side"])
        with tempfile.NamedTemporaryFile() as handle:
            handle.write(b"binary")
            handle.flush()
            self.assertEqual(perf.drop_page_cache(handle.name), hasattr(os, "posix_fadvise"))
        self.assertFalse(perf.drop_page_cache("/no/such/binary"))

    def test_background_load_invalidates_unless_allowed(self):
        lister = lambda: [(4242, 1, "nxcodec.bin")]  # noqa: E731
        capture, _, _ = self.run_capture(row(repeat=1), physics_log(7), lister=lister)
        self.assertFalse(capture["valid"])
        self.assertIn("background load: nxcodec.bin", " ".join(capture["reasons"]))
        capture, _, _ = self.run_capture(row(repeat=1), physics_log(7), lister=lister, allow_background=True)
        self.assertTrue(capture["valid"], capture["reasons"])
        self.assertTrue(capture["notes"])
        moved = lambda: {"commit": "abc1234", "dirty": "yes (diff 1)"}  # noqa: E731
        capture, _, _ = self.run_capture(row(repeat=1), physics_log(7), tree_reader=moved)
        self.assertIn("tree changed", " ".join(capture["reasons"]))

    def test_own_builds_are_not_background_load(self):
        own = [(os.getpid(), 1, "python3"), (900_001, os.getpid(), "cargo"), (900_002, 900_001, "rustc")]
        self.assertEqual(perf.background_offenders(own, os.getpid()), [])
        self.assertEqual(perf.background_offenders([(5, 1, "cargo")], os.getpid()), ["cargo"])

    def test_child_env_clears_measuring_variables(self):
        env = perf.child_env({"TUNGSTEN_BENCH_SCALE": "2", "RUST_LOG": "trace", "TUNGSTEN_SCRIPT": "x", "HOME": "/h"}, {"A": "1"})
        self.assertEqual(env, {"HOME": "/h", "A": "1"})


class Registry(unittest.TestCase):
    def test_every_row_is_well_formed_and_groups_select(self):
        registry = perf.load_registry()
        names = [entry["name"] for entry in registry["rows"]]
        self.assertEqual(len(names), len(set(names)))
        for entry in registry["rows"]:
            with self.subTest(row=entry["name"]):
                self.assertEqual(set(entry["launch"]) & {"bench", "script"}, set(entry["launch"]) - {"preset", "scale"})
                for owned in entry["owned"]:
                    self.assertIn(owned["metric"].partition(".")[0], perf_stats.METRIC_GROUPS)
                per_frame = entry.get("deadline_per_frame_s", perf.RUN_DEADLINE_PER_FRAME_S)
                self.assertIn(type(per_frame), (int, float))
                self.assertTrue(math.isfinite(per_frame) and per_frame >= perf.RUN_DEADLINE_PER_FRAME_S, per_frame)
        self.assertEqual(len(perf.select_rows(registry, "e01-areas")), 6)
        with self.assertRaises(perf.PerfError):
            perf.select_rows(registry, "nope")

    def test_baselines_refuse_schema_one(self):
        with tempfile.TemporaryDirectory() as directory:
            old = Path(directory) / "old"
            old.mkdir()
            (old / "capture.json").write_text(json.dumps({"schema": 1}))
            with self.assertRaisesRegex(perf.PerfError, "schema 1"):
                perf.load_capture(str(old), root=Path(directory))


STEADY = (10.0, 10.05, 9.95)
SLOW = (11.0, 11.05, 10.95)
FAST = (9.0, 9.05, 8.95)


def sitting(values, row_entry=None, quick=False, base_ready=True, valid=None):
    """Runs `sit_row` on fake captures whose `stage.update` p50s come from
    `values[label]` (default STEADY); returns the outcome and the order."""
    order = []
    valid = valid or {}

    def take(side, label):
        order.append(label)
        return capture(updates=values.get(label, STEADY), valid=valid.get(label, True))

    outcome = perf.sit_row(row_entry or row(owned=OWNED), take, quick=quick, base_ready=base_ready)
    return outcome, order


class Sittings(unittest.TestCase):
    def test_a_row_runs_a1_b1_a2_b2_and_reads_ok(self):
        outcome, order = sitting({})
        self.assertEqual(order, ["A1", "B1", "A2", "B2"])
        self.assertEqual(outcome["verdict"], "ok")
        self.assertFalse(outcome["reran"])

    def test_an_aa_that_fails_once_reruns_and_reads_ok_and_twice_unresolved(self):
        outcome, order = sitting({"A2": SLOW})
        self.assertEqual(order, ["A1", "B1", "A2", "B2", "A3", "B3", "A4", "B4"])
        self.assertTrue(outcome["reran"])
        self.assertEqual(outcome["verdict"], "ok")
        outcome, _ = sitting({"A2": SLOW, "A4": FAST})
        self.assertEqual(outcome["verdict"], "unresolved")

    def test_a_known_drift_metric_regressed_in_a_pair_reruns(self):
        drifting = row(owned=OWNED, known_drift=OWNED)
        outcome, order = sitting({"B1": SLOW}, drifting)
        self.assertEqual(len(order), 8)
        self.assertEqual(outcome["verdict"], "ok", "the rerun's pairs read it unchanged")
        outcome, _ = sitting({"B1": SLOW}, row(owned=OWNED))
        self.assertEqual(outcome["verdict"], "ok", "one regressed pair is not a regression")
        self.assertFalse(outcome["reran"])

    def test_regressed_in_both_pairs_twice_reads_regressed_unless_the_rerun_aa_fails(self):
        outcome, _ = sitting({"B1": SLOW, "B2": SLOW})
        self.assertEqual((outcome["verdict"], outcome["regressed"]), ("regressed", ["stage.update p50"]))
        drifting = row(owned=OWNED, known_drift=OWNED)
        both = {"B1": SLOW, "B2": SLOW, "B3": SLOW, "B4": SLOW}
        outcome, _ = sitting(both, drifting)
        self.assertTrue(outcome["reran"])
        self.assertEqual((outcome["verdict"], outcome["regressed"]), ("regressed", ["stage.update p50"]))
        outcome, _ = sitting({**both, "A4": SLOW}, drifting)
        self.assertEqual(outcome["verdict"], "unresolved")

    def test_a_row_the_base_cannot_run_reads_new(self):
        outcome, order = sitting({}, base_ready=False)
        self.assertEqual((outcome["verdict"], order), ("new", ["B1"]))
        outcome, order = sitting({}, valid={"A1": False})
        self.assertEqual((outcome["verdict"], order), ("new", ["A1", "B1"]))
        outcome, _ = sitting({}, valid={"B2": False})
        self.assertEqual(outcome["verdict"], "invalid")

    def test_a_script_changed_at_one_workload_version_is_named(self):
        steps = [{"frame": 2, "action": "start_run"}]
        scripted = lambda name, steps=steps, version=1: row(name=name, launch={"script": {"steps": steps}}, workload_version=version)  # noqa: E731
        moved = [{"frame": 3, "action": "start_run"}]
        base = {"rows": [scripted("same"), scripted("moved"), scripted("bumped"), row(name="bench"), row(name="was-bench")]}
        rows = [scripted("same"), scripted("moved", moved), scripted("bumped", moved, 2), scripted("new", moved), row(name="bench"),
                scripted("was-bench")]  # fmt: skip
        self.assertEqual(perf.changed_scripts(rows, base), ["moved", "was-bench"])
        self.assertEqual(perf.changed_scripts(rows, {}), [], "a base with no rows freezes nothing")
        registry = perf.load_registry()
        self.assertEqual(perf.changed_scripts(registry["rows"], registry), [])

    def test_quick_runs_cpu_rows_a1_b1_a2_without_a_rerun(self):
        outcome, order = sitting({"A2": SLOW}, quick=True)
        self.assertEqual(order, ["A1", "B1", "A2"])
        self.assertEqual(outcome["verdict"], "unresolved")
        self.assertFalse(outcome["reran"])
        registry = perf.load_registry()
        rows = perf.sitting_rows(registry, [], quick=True)
        self.assertTrue(rows)
        self.assertNotIn("e01-area-clearing", [entry["name"] for entry in rows])
        frames = {entry["name"]: entry["frames"] for entry in registry["rows"]}
        self.assertTrue(all(entry["repeat"] == 3 and entry["frames"] == min(frames[entry["name"]], 150) and entry["gpu"] is False
                            for entry in rows))  # fmt: skip
        short = perf.sitting_rows({"rows": [row(name="short", frames=30), row(name="long", frames=300)]}, [], quick=True)
        self.assertEqual([entry["frames"] for entry in short], [30, 150], "quick never lengthens a row")
        cpu_only = perf.sitting_rows(registry, ["gpu", "e01-areas"], cpu_only=True)
        self.assertEqual([(entry["name"], entry["gpu"], entry["repeat"]) for entry in cpu_only], [("gpu", False, 5)])


def ticks(table):
    """A tick reader over `table`, `{pid: (ppid, name, ticks)}`."""
    return lambda: table


class StartCheck(unittest.TestCase):
    OWN = os.getpid()

    def check(self, before, after, trees=("no", "no")):
        readers = iter([before, after])
        tree = iter(trees)
        return perf.start_check(
            own_pid=self.OWN, tick_reader=lambda: next(readers), tree_reader=lambda: next(tree),
            sleep=lambda _: None, seconds=5, ticks_per_s=100,
        )  # fmt: skip

    def base(self):
        # The runner under a shell under an agent session, and an idle desktop.
        return {1: (0, "systemd", 0), 400: (1, "claude", 0), 500: (400, "bash", 0), self.OWN: (500, "python3", 0), 600: (1, "plasmashell", 0)}

    def test_refuses_the_encoder_a_foreign_build_and_a_busy_process(self):
        cases = {
            "background load: nxcodec.bin": {700: (1, "nxcodec.bin", 0)},
            "background load: cargo": {700: (1, "cargo", 0)},
            "busy process: code (700) at 40% of a core": {700: (1, "code", 0)},
        }
        for label, extra in cases.items():
            with self.subTest(label=label):
                before = {**self.base(), **extra}
                after = {**before, 700: (*extra[700][:2], 200)}
                refusals, record = self.check(before, after)
                self.assertIn(label, refusals)
                self.assertEqual(record["top"][0]["pid"], 700)
        refusals, _ = self.check(self.base(), self.base(), trees=("no", "yes (diff 1)"))
        self.assertEqual(refusals, ["the tree changed during the check"])

    def test_passes_an_idle_agent_session_and_a_busy_ancestor(self):
        before = {**self.base(), 800: (1, "claude", 0)}
        after = {**before, 800: (1, "claude", 50), 400: (1, "claude", 450), 500: (400, "bash", 300)}
        refusals, record = self.check(before, after)
        self.assertEqual(refusals, [], "an idle session (10%) and the runner's ancestors pass")
        self.assertEqual([entry["pid"] for entry in record["top"]], [800, 600], "ancestors stay out of the record")

    def test_wait_quiet_gives_up_at_its_limit(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.wait_quiet_cases()

    def wait_quiet_cases(self):
        now = [0.0]
        busy = (["busy process: code (7) at 90% of a core"], {"load_1m": "1.0"})
        refusals, _ = perf.wait_quiet(30, lambda: busy, sleep=lambda s: now.__setitem__(0, now[0] + s), clock=lambda: now[0])
        self.assertEqual(refusals, busy[0])
        self.assertGreaterEqual(now[0], 30)
        quiet = ([], {"load_1m": "0.1"})
        now[0] = 0.0
        refusals, _ = perf.wait_quiet(3600, lambda: quiet, sleep=lambda s: now.__setitem__(0, now[0] + s), clock=lambda: now[0])
        self.assertEqual(refusals, [])
        self.assertEqual(now[0], perf.QUIET_SPAN_S, "60 s of quiet, polled every 10 s")


class BaseExport(unittest.TestCase):
    def test_the_export_holds_the_ref_and_records_its_commit(self):
        git = Provenance.git
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory) / "repo"
            repo.mkdir()
            git(self, repo, "init", "-q")
            git(self, repo, "config", "user.email", "t@example.com")
            git(self, repo, "config", "user.name", "t")
            (repo / "a.txt").write_text("one\n")
            git(self, repo, "add", "a.txt")
            git(self, repo, "commit", "-q", "-m", "one")
            git(self, repo, "tag", "v1")
            first = git(self, repo, "rev-parse", "--short", "HEAD")
            (repo / "a.txt").write_text("two\n")
            git(self, repo, "commit", "-q", "-am", "two")
            export = Path(directory) / "export"
            state = perf.export_tree("v1", export, repo=repo)
            self.assertEqual(state, {"commit": first, "dirty": "no", "ref": "v1"})
            self.assertEqual((export / "a.txt").read_text(), "one\n")

    def test_a_fresh_export_takes_new_mtimes_and_a_kept_one_its_commit_time(self):
        git = Provenance.git
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory) / "repo"
            repo.mkdir()
            git(self, repo, "init", "-q")
            git(self, repo, "config", "user.email", "t@example.com")
            git(self, repo, "config", "user.name", "t")
            (repo / "a.txt").write_text("one\n")
            git(self, repo, "add", "a.txt")
            old = {"GIT_COMMITTER_DATE": "2020-01-01T00:00:00Z", "GIT_AUTHOR_DATE": "2020-01-01T00:00:00Z"}
            subprocess.run(["git", "-C", str(repo), "commit", "-q", "-m", "one"], check=True, env={**os.environ, **old})
            self.assertEqual(perf.full_commit(repo, "HEAD"), git(self, repo, "rev-parse", "HEAD"))
            with self.assertRaises(perf.PerfError):
                perf.full_commit(repo, "no-such-ref")
            export = Path(directory) / "export"
            perf.export_tree("HEAD", export, repo=repo)
            self.assertEqual(int((export / "a.txt").stat().st_mtime), 1577836800, "a kept export reads the commit time")
            perf.export_tree("HEAD", export, repo=repo, fresh_mtimes=True)
            self.assertGreater((export / "a.txt").stat().st_mtime, 1577836800 + 86400 * 365, "a fresh export reads now")

    def test_the_base_rebuilds_unless_its_dir_was_last_built_from_it(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "base-aligned"
            self.assertTrue(perf.base_needs_fresh_mtimes(target, "c1", ["bench"]), "no record: rebuild")
            perf.record_build(target, "c1", ["bench"], fresh=True)
            self.assertFalse(perf.base_needs_fresh_mtimes(target, "c1", ["bench"]))
            self.assertTrue(perf.base_needs_fresh_mtimes(target, "c2", ["bench"]), "another base")
            self.assertTrue(perf.base_needs_fresh_mtimes(target, "c1", ["bench", "game"]), "a package not built from it")
            perf.record_build(target, "c1", ["game"], fresh=False)
            self.assertFalse(perf.base_needs_fresh_mtimes(target, "c1", ["bench", "game"]), "kept builds add up")
            perf.record_build(target, "c2", ["game"], fresh=True)
            self.assertTrue(perf.base_needs_fresh_mtimes(target, "c2", ["bench"]), "a fresh export forgets the old builds")
            self.assertFalse(perf.base_needs_fresh_mtimes(target, "c2", ["game"]))
            (target / perf.BUILT_RECORD).write_text("not json")
            self.assertTrue(perf.base_needs_fresh_mtimes(target, "c2", ["game"]), "an unreadable record: rebuild")

    def test_the_default_base_is_the_last_release_not_a_rehearsal(self):
        git = Provenance.git
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            git(self, repo, "init", "-q")
            git(self, repo, "config", "user.email", "t@example.com")
            git(self, repo, "config", "user.name", "t")
            for message, tags in [
                ("one", ["v0.0.0-test.20261028.gaaaaaaa"]),
                ("two", ["v0.9.0"]),
                ("three", ["v0.10.0"]),
                ("four", ["v0.0.0-test.20261029.gbbbbbbb", "v0.11.0-rc.1"]),
            ]:
                (repo / "a.txt").write_text(f"{message}\n")
                git(self, repo, "add", "a.txt")
                git(self, repo, "commit", "-q", "-m", message)
                for tag in tags:
                    git(self, repo, "tag", tag)
                if message == "one":
                    with self.assertRaises(perf.PerfError, msg="a rehearsal tag alone is no base"):
                        perf.last_tag(repo)
            self.assertEqual(perf.last_tag(repo), "v0.10.0", "newer rehearsal and prerelease tags are skipped; 10 > 9")


class CounterPins(unittest.TestCase):
    def test_pins_match_and_mismatch(self):
        series = {"draw_calls": [76, 76, 76], "upload_bytes": [10, 30, 20], "text_renders": [1, 1, 1], "sprite_batches": [60, 60, 60]}
        pins = perf.counter_pins(series)
        self.assertEqual(pins["draw_calls"], {"each": 76})
        self.assertEqual(pins["upload_bytes"], {"sum": 60})
        self.assertEqual(perf.counter_mismatches(pins, series), [])
        moved = {**series, "draw_calls": [76, 77, 76], "upload_bytes": [10, 30, 21]}
        problems = perf.counter_mismatches(pins, moved)
        self.assertIn("draw_calls: 1 of 3 frames differ from 76; first: window frame 2 reads 77", problems)
        self.assertIn("upload_bytes: the window sums 61, pinned 60", problems)
        self.assertEqual(perf.counter_mismatches({}, {"draw_calls": [1]}), ["draw_calls: no pin"])

    def test_the_series_reads_each_window_frames_counters_line(self):
        text = "\n".join(line for number in range(1, 6) for line in (frame_line(10.0), APP + f"counters: draw_calls={number} upload_bytes=0 text_renders=0 sprite_batches=2"))
        series = perf.counter_series(text, 2, 3)
        self.assertEqual(series["draw_calls"], [3.0, 4.0, 5.0])
        self.assertEqual(series["sprite_batches"], [2.0, 2.0, 2.0])


class Deadline(unittest.TestCase):
    def run_python(self, code, deadline_s):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "out.log"
            result = perf.run_child([sys.executable, "-c", code], dict(os.environ), tmp, log, deadline_s=deadline_s)
            return {**result, "log_bytes": log.stat().st_size}

    def test_a_child_past_its_deadline_is_killed_and_its_log_cut(self):
        flood = "import sys, time; sys.stdout.write('x' * (3 << 20)); sys.stdout.flush(); time.sleep(30)"
        result = self.run_python(flood, 1.0)
        self.assertTrue(result["timed_out"])
        self.assertNotEqual(result["exit_code"], 0)
        self.assertLess(result["wall_s"], 5)
        self.assertEqual(result["log_bytes"], perf.TIMED_OUT_LOG_BYTES)

    def test_a_child_inside_its_deadline_exits_on_its_own(self):
        result = self.run_python("pass", 20)
        self.assertFalse(result["timed_out"])
        self.assertEqual(result["exit_code"], 0)

    def test_the_deadline_leaves_the_slowest_row_its_margin(self):
        # e01-pit measures 30 s for 1,110 frames.
        self.assertGreater(perf.run_deadline(810 + 300), 2.5 * 30)

    def test_the_sim_rows_runs_take_under_half_their_deadline(self):
        # Seconds a frame on 0.122: a sim-skip frame 19.5 s; runs of 420
        # frames 17.3 s (sim), 18.2 s (sim-front), 17.6 s (sim-sweep) and 50 s
        # (sim-fast), of 33 frames 24 s (sim-catchup) and 20 s (sim-save).
        rows = {entry["name"]: entry for entry in perf.load_registry()["rows"]}
        slow = (("sim", 17.3 / 420), ("sim-front", 18.2 / 420), ("sim-sweep", 17.6 / 420), ("sim-fast", 50 / 420),
                ("sim-skip", 19.5), ("sim-catchup", 24 / 33), ("sim-save", 20 / 33))  # fmt: skip
        for name, seconds in slow:
            with self.subTest(row=name):
                frames = rows[name]["warmup"] + rows[name]["frames"]
                self.assertGreater(perf.row_deadline(rows[name], frames), 2 * seconds * frames)


if __name__ == "__main__":
    unittest.main()
