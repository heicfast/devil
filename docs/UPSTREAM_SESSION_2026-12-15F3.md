# Upstream Session F3 — 2026-12-15 (PR-merge lane, eight whole-PR ports)

Base `044429d` (rebased over the parallel lanes to `04b4057`). Upstream
`skuza-oss/vodka` main stays at `926b76c` — our last absorbed commit; the
work this session is from the **open PR backlog** (788 open, ~41 landed
before this session).

## PRs merged: 8 (commit `13771e0` + `d7c1902`, pushed as `b5ac9b8`)

Every port is a whole-PR port — all hunks kept, none dropped, the
excluded-token gate clean on each batch. Validation: Windows-target
`cargo check --tests` + clippy on every touched crate, zero new
warnings; Windows CI was the final gate.

| PR | Class | What it fixes |
|---|---|---|
| #2983 | Crash/stability | The feeder feeds the title watchdog while the frame counter is frozen ≥2 s — the mid-city stall class (queue empty, no thread waiting, title's main on a title-side event) that ended runs at `+0x2215c35` |
| #2915 | Startup stability | 16 GiB bulk-throttle thresholds halved (512 MiB/1 GiB/1.5 GiB): the title and Windows leaving 1-2 GiB free held the startup queue to 1-2 workers for minutes |
| #3009 | Correctness/memory | Upload budget's preparing/queued split: a submission no longer clears a preparing worker's reservation; cancellation can't subtract a newer batch's bytes; waiters wake after unlock |
| #2554 | Visual correctness | Falling rain (vodka #2484, a v0.7.2/0.7.3 regression): the live particle count is re-copied at the sort pass and right before the draw; the draw's raw SRV binds the card's copy (the slot the table names can show the title-fed copy the card's writes never reach — the zeros) |
| #2964 | VRAM | Committed render targets placed in heaps of their own: the measured NVIDIA 3.00x driver charge becomes 1.00x (larpcity/larp#3285, #989); a private queue initialises each placed RT before use; refused steps fall back to committed |
| #2967 | Memory pressure | DirectStorage inflate-cache blocks released when the file's last reference drops (whole shards detached where single-file; clock order and second chances preserved otherwise) |
| #2976 | Memory | `Pending::made` boxed: manifest-skipped pipelines (the 102,883 startup jobs of #2499) no longer reserve a full host pipeline's inline space |
| #3001 | Frame cap | A configured 25 FPS asked 30 Hz gets 40 ms — the same correction the 40 FPS/60 Hz pair makes |

Each PR's tests were ported whole (the thresholds test, the upload
accounting tests, the frame-cap tests, the shard-release tests, the
eligible-format/heap-size tests); they run on Windows CI.

## Deferred, with reasons (not force-merged)

- **#2991** (clamp L1-norm fdiv denominators, strengthen
  `float_bounds`): it changes **translated shader output** — the
  highest-risk class to port without visual validation; interacts with
  the by-hash behavior lists.
- **#2978** (warp every DLSS-G picture with Reflex 2 Frame Warp): needs
  the warp runtime integration validated on hardware before enabling.

## Not re-done

The user-named reference repos (victory-bogdy, vodka-rdna,
DarlingLucia, Revive) were triaged by the parallel graphics lane
(progress row G, MVFG landed) — no duplication.

## Validation status

Windows CI on the pushed tip was in progress at session close (the
day's pattern: the parallel lanes' continuous pushes supersede runs
before completion; local gates were green on every commit, and the
ports' tests run on the next completing run).

## Addendum — the CI-red repairs (5b7a72b + 04619f1)

The Windows run that executed the suite on this session's commits
showed 1144 passed, 2 failed; both deterministic, both repaired and
pushed:

- Mine, from the #2915 port: `bulk_thresholds()` read the host's real
  RAM, and the 16 GiB CI runner picked the halved BULK_16G thresholds,
  so the offline pool's pre-existing test (a 1917 MiB sample expecting
  two workers) stopped throttling. Per the PR's own "tests keep the
  defaults", a test binary does not stand for the host it runs on:
  `bulk_thresholds()` returns the defaults under `cfg(test)`.
- The parallel lane's MVFG pacer test: their 03d50d5 (the clamp) and
  d3468f4 (the whole-shift test) contradicted each other. The
  whole-shift branch now exists — earlier pictures clamp at the anchor,
  the last shifts whole — satisfying both commits, verified against the
  test's math standalone, and the clippy assign-op the branch earns.
