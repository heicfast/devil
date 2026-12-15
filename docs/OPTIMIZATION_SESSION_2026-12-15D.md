# Optimization Session Report — 2026-12-15 (Session 11, NVIDIA graphics lane)

*(This record was first written as OPTIMIZATION_SESSION_2026-12-15C.md; a
parallel lane's session-12 report took the same C filename, so the record
now lives here as ...15D.md. The ...15C file on main is that lane's.)*

**Fork:** heicfast/devil · **Landed:** `6aadd80` + `5047374` (rebased on `3b4e058`, pushed to main)
**Mandate:** optimization / memory / FPS / advanced NVIDIA graphics only — PR and
issue work belonged to the parallel agents (sessions 6–10).

## What this session did

Read the FPS/perf issue queue **with the attached logs** (context only, no issue
fixing), root-caused the DLSS 5 Neural Rendering collapse, and landed the fix as
two validated commits. A short environment repair and a duplicate-CI-fix were
also handled (details below).

### The evidence trail (vodka#2564, log attached to the issue)

- RTX 4060 Laptop (openNR compat route, RTX 20/30/40 direct ABI), DLSS Quality:
  the title renders **1280x720** and displays **1920x1080**.
- The feature was made at `model=1920x1080` — the whole **display** size, the
  pre-v0.7.4 default — and after the first evaluated frame: 513–1297 ms frames
  of which **174–688 ms was GPU time**, base FPS 0.8–1.9. The 13.7 s first-frame
  gap is model load + feature creation.
- The module's own design lays the model's change back **at the picture's own
  size, as a ratio of each channel's light** — so evaluating finer than the
  frame's render cannot add anything to the output. It only costs GPU time:
  2.25x the pixels in that session (3.56x at DLSS Performance on a 1080p display).

### 1. `bounded_work` — the render-bounded working size (6aadd80)

The model's working size is capped per side by the frame's rendered size (the
depth guides' region), keeping even sides and the 64-pixel minimum. Zero/absent
guide regions leave the size alone. The cap flows through the `Resolution`
settle machinery, **generalized from a f32 scale to the [u32;2] working size**,
so a dynamic-resolution title whose render moves frame to frame can never
remake the feature every frame: only a request that holds for the 250 ms settle
lands, and `made_for` remakes the feature once when it does.

Native-resolution users (render == display) see no change; a user's explicit
lower scale is never raised by finer guides; the VRAM lower-bound check
(`fits_budget`) only gets easier.

### 2. The `auto` scale tier (6aadd80)

`neural_rendering_scale` gains `auto` as the first choice and the new default:

- **auto** = 100% on the signed NGX core (RTX 50, fast enough there) and **50%
  on the openNR compat route** (RTX 20/30/40), resolved from a route memo set at
  runtime discovery — the route where the model at the whole size was measured
  at 174–688 ms a frame.
- Explicit choices (100%/75%/50%/25%) behave exactly as before.
- The F10 row reports the effective ratio with `render-bounded` when the cap
  holds, `auto` when the tier resolves, and `Pending` while a settle is in
  flight — all within the 74-column row.
- The launcher's segmented control follows (the `default` row becomes **Auto**
  with a separate explicit 100%), all **13 locale catalogs** carry the new
  tooltip, and `setting-save`/`localization` tests cover the round trip.

This is a *visible* default change (documented in the setting's about text, the
F10 row and the commit message), not a hidden clamp — the alternative on that
route was a sub-2 FPS feature.

### 3. The regression armor (5047374)

Per the test-everything brief, parameterized coverage for everything above:
7 output sizes × 4 scales × 6 render shapes for the bound (shrink-only, even
sides, spec-formula per side, honest reported ratio, memory check never
harder); the 1/64-grid ladder sweep of every ask; the settle state-machine
walk (stable bursts, oscillations, spikes); the F10 row across every
applied × capped × ask combination; both sides of the route memo (a
`cfg(test)` hook); the view-ring ring math; fresh-dispatch parameterization;
and a `SETTINGS_LOCK` so the statics the tests flip serialize with the
existing default test.

## Also this session (pre-batch)

- **Sandbox rebuilt after another recycle**: rustup 1.98.1 + windows-gnu
  target; Debian mingw-w64 debs extracted user-space; plain-named binutils
  shims (the extracted cross-gcc can't find the PE assembler without them);
  official Linux `dxc` wired via `DXC` so the workspace's shader build scripts
  now compile on this host too. All persisted under `/home/z/my-project/`
  (mingw/, dxc/) for future sessions.
- **The 3 CI regressions on `f89132c` were root-caused here** (framewarp's
  74-column row vs the v0.7.5 MissingDll hint; `exclusive_after_event`
  consuming the pending event on the query; the stale `texture_threads(16)`
  expectation vs 3ab56a9's ≤16T guardrail) — a parallel agent landed the same
  three fixes while this session was preparing its own; the duplicate was
  dropped rather than fought over.

## Left to its owners (with reasons)

- **#2883/#2761/#2603 streaming-pressure stickiness**: the pressure state
  machine is vodka#2669's subject (PR lane); Copies-pool retention is
  vodka#2817's.
- **#2486 prep_ms hitches**: Demand-mode priority inheritance landed in
  v0.7.4/5; further tuning needs live hardware, not this sandbox.
- **The mover churn cliff (#2532)**: the compaction mover already carries
  per-look caps and calm slices; more needs measured profiles.
- The xenia/xemu clones were audited for ports: their texture-cache models
  (Xenos-era 32-slot binding) don't transfer to this format's address-sharded
  late-read design; nothing safe to take this session.

## Validation

- Windows-target `cargo check --tests`: larp-gpu, larp-hle, larp-game, the
  whole workspace — green (mingw).
- The CI clippy gate (`--workspace --lib -- -D warnings`): green.
- Host tests: larp-game **71/71**, larp-formats **99/99**, larp-core **33/33**.
- Launcher `node --test`: **87/87** (setting-save includes the auto round-trip
  and the new choice indices; localization covers the new tooltip in all
  catalogs).
- Windows CI on the `8c2f20a` head (which carries every commit above): the
  workspace lib tests **2138 passed, 0 failed** — including all 25 NR tests
  and every parameterized addition — and the **Clippy gate success**. The
  run was cancelled by the next parallel push only after both gates
  completed. The release build was green on every head after the
  `Option<&Path>` call-site fix (`211a87f`, parallel lane).


## The Windows CI round (post-landing)

The first full Windows run on the batch (`8b8fc4c`) surfaced six failures
that every earlier push had cancelled away. Four were this session's own
test expectations (a `fresh_dispatch` case inverted, a missing word in a
row string, an area- where a per-side ratio belongs, a ring-arithmetic
off-by-sixteen) and two plus the release build were the parallel lanes'
(a manifest's "none" lost under the mmap catalog's empty-file contract,
a wide-variant test writing the wrong file name, an `Option<&Path>` call
site). All fixed in `5c40926` (mine) and the parallel lanes' own commits —
identical fixes that landed at the same time were dropped, twice, rather
than fought over. One more straggler — larp-hle's own copy of the
NR-default test — was caught by the `f85aff55` run and fixed by the
parallel lane as `67f5928`. The per-side `work_ratio` fix also corrects
the F10 row for non-uniform bounded sizes and removes a spurious
"Pending 50%" the area ratio would have shown.

## Next-session candidates (this lane)

- `fits_budget`'s lower bound could ask the driver for NGX's own budget needs
  at feature creation instead of the pixel formula.
- NR's `Tuning::DEFAULT` (preset/style/intensity) is exposed in creation only —
  a settings surface exists upstream (vodka) worth watching.
- The 330 ms loading-screen presents in #2564's pre-NR phase are frame-cap
  pacing (verified benign) — but the unaccounted ~300–600 ms/frame during the
  NR collapse deserves a `timing.rs`-driven answer once the cap lands (measure
  the model's GPU ms per frame at each tier on real hardware).
