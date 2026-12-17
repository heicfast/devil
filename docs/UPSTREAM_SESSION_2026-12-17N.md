# Upstream session 30 — 2026-12-17N (graphics/visual-first lane, post-recycle rebuild)

Directive for this lane: visual and graphics issues first — stutters, low
FPS, textures. Fork base at start: 6ba0c43 (session 28's pushed head);
26-44 peer commits landed by the racing lanes (sessions 29/29-H/L/M and
the digest lane) during this session — reconciled twice at push per the
race protocol.

## The newest-hour sweep (09 items PR / 15 issues classified)

The last ~3 hours of vodka: PRs #3751 (PS5 profile, out-of-scope
hardware), #3748 (VRAM, ELIGIBLE), #3744 (SAPI narration, general,
queue), #3741 (texture retirement, ELIGIBLE), #3738/#3731/#3730 (PS5
profile / personal backup waves, out of scope), #3734 (test-only Linux
path repair, queue), #3728 (launcher trim recheck, queue), #3747's
family (DLSS FG corruption, the hour's top visual issue). Issues:
#3754 (map-open 5 FPS), #3753/#3752 (CPU 100%, no logs, needs-logs),
#3750 (extreme stutter, log attached), #3749 (shader-pack false diff,
log attached), #3747 (DLSS FG black blocks / checkerboard chrome +
mirror reflections), #3746 (VRAM creep), #3745 (feature request),
#3743 (stutter + audio), #3742/#3740 (device-removed crashes — the
already-tracked removal-header families).

## Landed this session (5 commits, all pushed to main)

| Commit | What | Evidence and validation |
|---|---|---|
| d9191da | **The ping-pong exchange banks stand down in own-loop programs** — vodka #2185/#3747, the reflections family | Root cause: the Wave64-on-Wave32 bank rotation's XOR parity is a plain register threaded through phis, sound only while both host halves (and the lanes within them) step it the same number of times; in CS_IrradianceCache_Shade (0xa53a7977fe762268, lds_meetings=[3,1]) the banked exchange sites sit in the all-lane test blocks of the walks over the ORs' bits — own loops — so the halves desync parity and every later exchange trades with a stale bank: garbage irradiance (duplicated/streaky reflections, checkerboard chrome — 4 reporters across 0.7.2→0.7.7) and the walks spinning on garbage (luomojim's controlled bisection: 0.34–0.46 ms/dispatch on 0.7.1 vs 12.67–22.23 ms with 27–67 ms peaks on stock 0.7.3; `LARP_PINGPONG_EXCHANGE=0` the reporters' A/B that returned both). Fix: `exchange_parity_safe` (own_loop_blocks, the LarpCity #6131 predicate) gates all three bank rotations (exchange, batched lane-read, gone); own-loop programs (and indirect-exit programs, analysis None) take the plain two-dword exchange with its trailing barriers — the exact configuration the A/B validated. Two mechanism tests (straight-line alternation + the loop-header phi showing per-round parity, the desync made visible); Op gains PartialEq (the compiler's suggestion). |
| 4b6b226 | **Lazy depth-UAV twins** — vodka PR #3748's resource half, adapted | The colour twin of a depth+UAV texture is made on the first unordered-access view (ensure_twin), not eagerly with the host copy. Adaptation fix over upstream's PR: Resource::drop retires the lazily made twin too — upstream's merged PR leaves it to the drop, which frees the twin immediately while a list not yet run may still name it through a view (the GPU-page-fault class). The PR's heap half is superseded: the racing lane's c796fa6 (vodka 7132b81) landed the geometry-tile heaps of their own, the 32 MiB small-card heaps and the system-heap floor — their side stands; my heaps hunks dropped at the rebase (the commit keeps the resource half + the supersession note). |
| ab576b2 | **The exposure readback ring** — DLSS root cause #5's read half, Legend 3e8ae91 (G02) adapted | The last unfixed root cause of the lmb #9 class ("DLSS upscales but does not reconstruct"): the title reads its exposure targets through read Maps answered with a readback buffer, and a read never waits for a copy — what the reader saw was whatever a racing copy had landed by then. The ring (after RicerBoy/DropItLikeItsHot 3cce948 and Legend G02): eligible small float Maps arm a Tracker; `LARP_EXPOSURE_READ_SYNC=wait/hold` arms 8 aligned GPU slots behind a CPU footprint, each copy rotating its submission's slot, the submission's final fence marking it (Back::signal from the submission site), each read refreshing the CPU footprint from the newest completed slot — always a whole, finished write. Observe (default / log switch alone): the original layout, pointer and behavior, zero change. Four tests from the design; the diagnostics report gains the ring's cumulative line. The other four root-cause halves landed in sessions 22/23. |
| 41a376f | **The Frame Warp Off trim retries at the presenting fence's reap** — PR #3741's second call site | 66fbb1e's port of PR #3741 took the host.rs present-path call site but left out the PR's second one: after the DLSS presenting's retiring lists drain, the busy margin slots may just have become idle — the trim retries there, a fence earlier than the next present. Lock order unchanged (the present path already reaches the engine's mutex). |
| 9e9dacc | **The shader-pack digest derives from the built pack, with a regenerable pin** — vodka #3749/#3755 | Root cause (independently confirmed against the reporter's own evidence): SHADER_PACK_SHA256 was a hand-pinned constant whose regeneration tool ("bundled_shader_fingerprint") never existed in the repository — releases shipped after the pack changed kept the old pin, so byte-identical clean installs read "files differ". The racing digest lane's 165fb64 made the digest build-time-derived but hashed shaders/replace — the .hlsl source tree, where no .dxil exists — so every shader hashed an empty stand-in (emits 08deb74d…; the real pack is bb4cce99…, verified independently over target/shader-replace, 183 files), and it used the shipped list where the check fingerprints the release list. The repair: the release-list filter, the built pack's bytes (target/shader-replace, per-file with the guarded variant's real binary standing in), a pin file (launcher/src-tauri/shader-pack-pin) whenever the pack is not built, and the regeneration tool (src/bin/bundled_shader_fingerprint) printing the digest, the build-time constant and the paste instruction. The emitted constant over this tree now equals the independently computed pack fingerprint. |

## Issue dispositions this session (7, evidence-backed)

- **#3747 — fixed-here** (d9191da): the DLSS-FG-tied black blocks /
  checkerboard chrome and mirror ghosting, clean on 0.7.1, present
  0.7.3→0.7.7 — the ping-pong parity desync above. The issue's own A/B
  (FG off = clean) and #2185's thread (FG off still broken on 0.7.2) are
  both explained: FG only widens the surface the wrong irradiance shows on;
  the walk's own lanes carry the artifacts without it.
- **#2185 — fixed-here** (same commit): the 21-item queue's "needs visual
  retest before a flip" item — now root-caused at the mechanism level with
  four reporters' A/Bs; no default flip needed (the banks stand down only
  where unsound).
- **#3749 — fixed-here** (9e9dacc): the launcher's false "files differ"
  on a byte-identical pack.
- **#3755 — fixed-here in effect** (9e9dacc): upstream's duplicate report
  of the same false positive; the repair also corrects the digest lane's
  wrong-value derivation (empty-stand-in hashes), which would have kept
  the false positive.
- **#3754 — not-a-code-bug** (with evidence, from the reporter's own
  launcher.zip): during the 5-FPS map-open every frame hitches ~210 ms
  with every layer band under 2 ms (present 0.6 ms, GPU 0, draws 713) —
  the interval is consumed outside the layer; the reporter runs the
  ViceHook/Kerosene/vi_radio ASI chain, and the confirming user resolved
  it by fully removing VISE ("disabling mods via the launcher isn't
  enough" — the extender installs outside the launcher's mod switching;
  a documentation note, not a layer defect).
- **#3750 — in-diagnosis with named data**: the attached log (from the
  reporter's reverted old build) shows flat ~23 fps, GPU 0.7 ms, all
  bands small, Streamline resetting its frame timer every present with
  periodic present_ms spikes of 79–164 ms — the FG pacing / present-queue
  family (the deferred #3691 387-line pacing redesign), plus
  ram_mb=17629 / pc_commit_free 9.4 GB pressure and pipelines=19037.
  Needs the 0.7.7-build log and the on-hardware A/B before any fix;
  no blind fix.
- **#3746 — fixed-by-merge (class), retest needed on hardware**: the
  gradual VRAM creep with playtime is the #3627 family; this fork
  carries the mitigation wave (#3688 mip trim, #3686 sparse retention,
  #3687 slab scaling, #3680 detile arena, #3569 NR retry) plus this
  session's retirement work (#3741's trims + #3748's lazy twins). The
  reporter is on upstream 0.7.6, which predates the wave.

## Race reconciliation (the protocol, applied twice)

- Legend 1b44365/b70d16f: the 29-H lane's b178aac/839c294 landed first;
  my ports were byte-identical in substance (verified before dropping)
  — theirs stands, mine dropped.
- PR #3741: 66fbb1e stands (the four files); my unique delta (the
  reap-retry call site) landed on top as 41a376f.
- PR #3748: c796fa6 (vodka 7132b81) landed the full heap half; my
  resource half (the lazy twins + the retire fix) stands, the heaps
  hunks dropped with the supersession documented.
- The digest fix: 165fb64's mechanism kept, its wrong value corrected
  (9e9dacc) — verified numerically (08deb74d ≠ bb4cce99).

Also repaired this session: the G-doc's baked-in merge markers (two
session records left in one file by a lane's rebase), and the sandbox
credential-store format (the store line must be
`https://user:token@host`, not `host=token` — the third recycle wiped
the fixed one; the recipe is in the record book).

## Validation summary

Full workspace `cargo check --target x86_64-pc-windows-gnu --tests`
with DXC (real shader compilation): 0 errors at every step (baseline,
after each port, final). `clippy --lib -D warnings`: 0 on every touched
crate; the `--tests` lints on heaps.rs are the recorded pre-existing
baseline (assertions_on_constants), no new lines. Launcher:
`--bin bundled_shader_fingerprint` 0 errors/0 warnings; the launcher
bin's `frontendDist` requirement is the pre-existing launcher-lane
flow (the web frontend is built before the Rust check in their gate).
Host test execution unavailable in this sandbox (the FreeLibrary link
limitation, documented since session 21); the win-target CI runs the
suite. Exclusion token gate: clean on every commit.

## Continuation queue for the next lanes

1. **#3750** — the FG pacing family: the #3691 387-line redesign is the
   queued fix; needs the 0.7.7-build log and an on-hardware
   LARP_SEND_AS_PREPARED=0 A/B first.
2. **The G-doc's session-29 record says PR #3734 (the Linux-path profile
   test repair) and #3728 (Frame Warp trim recheck) remain unported** —
   both launcher-side, small, with the FSR/XeSS terminology audit needed
   on #3728.
3. **#3744** (SAPI 5 narration) — the newest window's general item,
   unported.
4. The record book's queue (lmb #6366/#6361, #3573's bytes, the P1
   list) stands as written by the lanes.
5. The exposure ring's wait/hold modes want one on-hardware A/B
   (LARP_EXPOSURE_READ_SYNC=wait) against the observe baseline before
   they are recommended as defaults — the A/B protocol the record book
   already uses for visual knobs.
