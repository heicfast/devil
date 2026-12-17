#!/usr/bin/env python3
"""frame_report.py — the frametimes analysis side frametimes.rs's header
promised: 1%/0.1% lows, nearest-rank percentiles, and hitch/stall counts by
fgcadence's own definitions, so reports name the same frames the runtime
refuses to generate to.

Input: the CSV `RUST_FRAME_TIMES` writes — `seconds,ms`, one row per
presented title frame (the header is optional; blank lines and malformed
rows are skipped and counted, never guessed about).

Metrics (the no-guess discipline, after VictoryX-dev/Revive #149 6372f99,
GPL-3.0-or-later, same lineage — adapted from its run-log schema to this
fork's seconds,ms rows; session 16B's lost 3ec1d08+c9f7700, recovered):
- fps: frames / total time — the frame-weighted rate, not the mean of
  per-frame rates.
- 1% / 0.1% lows: the average fps over the worst 1% / 0.1% of frames —
  k / (the bucket's summed seconds), where k = ceil(p*N). A bucket under
  ten frames is n/a: an average over fewer frames would be a guess.
- median / d95 / max: nearest-rank percentiles of the frame times.
- hitches: frames at least 2x the previous frame plus 40 ms — fgcadence's
  definition; stalls: 250 ms and up.

Usage:
  python3 scripts/frame_report.py run.csv
  python3 scripts/frame_report.py --compare before.csv after.csv
  python3 -m unittest scripts.frame_report   # the 12 cases
"""
from __future__ import annotations

import argparse
import math
import sys
import unittest
from dataclasses import dataclass, field

BUCKET_FLOOR = 10  # a percentile bucket under this many frames is n/a
STALL_MS = 250.0
HITCH_STEP_MS = 40.0
HITCH_STEP_FACTOR = 2.0


def read_frames(path: str) -> tuple[list[float], int]:
    """The frame times in ms in file order, and how many rows were skipped."""
    frames: list[float] = []
    skipped = 0
    with open(path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            row = line.strip()
            if not row or row.startswith("seconds"):
                continue
            # `seconds,ms`: the milliseconds are the analysis input.
            parts = row.split(",")
            if len(parts) < 2:
                skipped += 1
                continue
            try:
                ms = float(parts[1])
            except ValueError:
                skipped += 1
                continue
            if math.isfinite(ms) and ms > 0.0:
                frames.append(ms)
            else:
                skipped += 1
    return frames, skipped


@dataclass
class Report:
    frames: int = 0
    skipped: int = 0
    fps: float | None = None
    low1: float | None = None
    low01: float | None = None
    median: float | None = None
    d95: float | None = None
    max: float | None = None
    hitches: int = 0
    stalls: int = 0
    mean_ms: float | None = None

    def as_rows(self) -> list[tuple[str, str]]:
        def h(value: float | None, digits: int = 2) -> str:
            return "n/a" if value is None else f"{value:.{digits}f}"

        return [
            ("frames", str(self.frames) + (f" (+{self.skipped} rows skipped)" if self.skipped else "")),
            ("fps", h(self.fps)),
            ("mean frame ms", h(self.mean_ms)),
            ("1% lows (fps)", h(self.low1)),
            ("0.1% lows (fps)", h(self.low01)),
            ("median ms", h(self.median)),
            ("d95 ms", h(self.d95)),
            ("max ms", h(self.max)),
            ("hitches (>= 2x last + 40 ms)", str(self.hitches)),
            ("stalls (>= 250 ms)", str(self.stalls)),
        ]


def _nearest_rank(sorted_ms: list[float], percent: float) -> float:
    """The nearest-rank percentile: ceil(p/100 * N)-th of the sorted values."""
    rank = max(1, math.ceil(percent / 100.0 * len(sorted_ms)))
    return sorted_ms[rank - 1]


def _lows(sorted_ms: list[float], share: float) -> float | None:
    """The average fps over the worst `share` of frames, or None below the
    ten-frame bucket floor (an average over fewer frames would be a guess)."""
    bucket = math.ceil(share * len(sorted_ms))
    if bucket < BUCKET_FLOOR:
        return None
    worst = sorted_ms[-bucket:]
    return bucket / (sum(worst) / 1000.0)


def report(frames: list[float], skipped: int = 0) -> Report:
    if not frames:
        return Report(skipped=skipped)
    total_seconds = sum(frames) / 1000.0
    sorted_ms = sorted(frames)
    hitches = 0
    for previous, current in zip(frames, frames[1:]):
        if current >= HITCH_STEP_FACTOR * previous + HITCH_STEP_MS:
            hitches += 1
    return Report(
        frames=len(frames),
        skipped=skipped,
        fps=len(frames) / total_seconds,
        low1=_lows(sorted_ms, 0.01),
        low01=_lows(sorted_ms, 0.001),
        median=_nearest_rank(sorted_ms, 50.0),
        d95=_nearest_rank(sorted_ms, 95.0),
        max=sorted_ms[-1],
        hitches=hitches,
        stalls=sum(1 for ms in frames if ms >= STALL_MS),
        mean_ms=total_seconds * 1000.0 / len(frames),
    )


def render(report_one: Report) -> str:
    rows = report_one.as_rows()
    width = max(len(name) for name, _ in rows)
    return "\n".join(f"{name.ljust(width)}  {value}" for name, value in rows)


def render_compare(before: Report, after: Report) -> str:
    left = dict(before.as_rows())
    right = dict(after.as_rows())
    order = [name for name, _ in before.as_rows()]
    width = max(len(name) for name in order)
    lines = [
        f"| {'metric'.ljust(width)} | before | after |",
        f"| {'-' * width} | --- | --- |",
    ]
    for name in order:
        b, a = left[name], right[name]
        # A delta only where both sides name a number: n/a is never a guess.
        delta = ""
        try:
            difference = float(a) - float(b)
            if math.isfinite(difference):
                delta = f" ({difference:+.2f})"
        except ValueError:
            pass
        lines.append(f"| {name.ljust(width)} | {b} | {a}{delta} |")
    return "\n".join(lines)


@dataclass
class _Case:
    frames: list[float] = field(default_factory=list)


class FrameReportTests(unittest.TestCase):
    """The twelve: parsing, the no-guess floors, fgcadence's frames."""

    def parse(self, text: str) -> tuple[list[float], int]:
        import tempfile, pathlib
        with tempfile.NamedTemporaryFile("w", suffix=".csv", delete=False) as f:
            f.write(text)
            name = f.name
        try:
            return read_frames(name)
        finally:
            pathlib.Path(name).unlink()

    def test_01_header_and_blank_lines_parse(self):
        frames, skipped = self.parse("seconds,ms\n\n0.0,16.7\n1.0,16.7\n")
        self.assertEqual(frames, [16.7, 16.7])
        self.assertEqual(skipped, 0)

    def test_02_header_is_optional(self):
        frames, _ = self.parse("0.0,16.7\n")
        self.assertEqual(frames, [16.7])

    def test_03_malformed_rows_are_skipped_and_counted(self):
        frames, skipped = self.parse("seconds,ms\n0.0,16.7\nnoise\n1.0,oops\n2.0,33.3\n")
        self.assertEqual(frames, [16.7, 33.3])
        self.assertEqual(skipped, 2)

    def test_04_nonpositive_and_nan_rows_are_skipped(self):
        frames, skipped = self.parse("0.0,0\n1.0,inf\n2.0,-5\n3.0,16.7\n")
        self.assertEqual(frames, [16.7])
        self.assertEqual(skipped, 3)

    def test_05_fps_is_frame_weighted(self):
        # 60 frames of 16.7 ms and one 60 ms drop: 61 frames over 61*16.7+43.3 ms.
        frames = [16.7] * 60 + [60.0]
        self.assertAlmostEqual(report(frames).fps, 61 / (60 * 16.7 + 60.0) * 1000.0, places=6)

    def test_06_lows_average_over_the_worst_bucket(self):
        # 1000 frames at 16.7 ms, 10 at 100 ms: the 1% bucket is exactly the ten.
        frames = [16.7] * 990 + [100.0] * 10
        self.assertAlmostEqual(report(frames).low1, 10 / (1000.0 / 1000.0), places=6)

    def test_07_low_bucket_under_ten_frames_is_na(self):
        r = report([16.7] * 500)  # 1% of 500 is 5 frames: under the floor.
        self.assertIsNone(r.low1)
        self.assertIsNone(r.low01)

    def test_08_nearest_rank_percentiles(self):
        r = report([float(i) for i in range(1, 101)])
        # Median of 1..100 (nearest rank): the 50th; d95: the 95th.
        self.assertEqual(r.median, 50.0)
        self.assertEqual(r.d95, 95.0)
        self.assertEqual(r.max, 100.0)

    def test_09_hitch_needs_double_plus_forty(self):
        # 16 -> 72 is a hitch (2*16+40 = 72); 16 -> 71 is not; the first frame
        # has no predecessor and can never be one.
        r = report([16.0, 71.0, 16.0, 72.0, 16.0, 73.0])
        self.assertEqual(r.hitches, 2)

    def test_10_stall_is_250_ms_and_up(self):
        r = report([16.7, 249.9, 16.7, 250.0, 300.0])
        self.assertEqual(r.stalls, 2)

    def test_11_empty_report_names_nothing(self):
        r = report([])
        self.assertIsNone(r.fps)
        self.assertEqual(r.as_rows()[0][1], "0")

    def test_12_compare_only_deltas_numbers(self):
        before = report([16.7] * 990 + [100.0] * 10)
        after = report([16.7] * 990 + [50.0] * 10)
        table = render_compare(before, after)
        self.assertIn("| before | after |", table)
        self.assertNotIn("n/a (+", table)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("log", nargs="?", help="the RUST_FRAME_TIMES csv")
    parser.add_argument("--compare", nargs=2, metavar=("BEFORE", "AFTER"))
    args = parser.parse_args(argv)
    if args.compare:
        left, right = args.compare
        before = report(*read_frames(left))
        after = report(*read_frames(right))
        print(render_compare(before, after))
        return 0
    if not args.log:
        parser.print_usage(sys.stderr)
        return 2
    print(render(report(*read_frames(args.log))))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
