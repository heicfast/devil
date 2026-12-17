# Session 29-H — 2026-12-17 (mesh-shader group + P0 fixes + reference-borrow queue)

(Kept as a distinct file beside the racing session-G lane's own record: the
perf+UI lane landed 4 larpcity perf ports and the #3544/#2652-b fixes while
this lane ran; neither side's commits overlap in content — theirs
dlss/card-fetch/launcher, this lane's shader/subrender/dlssfg/queue-lock.)

Post-recycle rebuild lane. The sandbox died with the toolchain; the
environment was rebuilt (rustup 1.98.1 + windows-gnu std, the mingw debs
with the full target headers, and — new this session — a **real Linux
DXC** from the pinned 1.8.2502 line driving `apps/larp`'s build script,
so the fork's own 15 post-v0.7.6 replacement shaders are genuinely
compiled here instead of marker-seeded; the preseeded 95 come from the
v0.7.6 release zip as before). Baseline workspace `--tests` check green
before any graft; clippy `-D warnings` green on every touched crate
(after clearing a 14-lint pre-existing baseline on `apps/larp`, the
parallel lanes' pushes).

## The mesh-shader group (the user's planned-improvements list)

The record book's queue item: Legend `bccb2f0 / fc9bb4c / 1b44365 /
b70d16f / eba0bf2`. Ported and verified:

| Legend | Verdict | This tree |
|---|---|---|
| b70d16f (signature rows keep declaration order) | **ported** | 839c294 — the stable register sort; identical container.rs shape, regression test carried whole |
| 1b44365 (unread linear pixel input follows its flat sibling) | **ported** | b178aac — finish()'s align pass; idempotence test carried |
| fc9bb4c (link oversized mesh outputs to pixel consumers) | **verified in-tree** | The fork evolved its own machinery: `link_mesh`/`link_pixel` (emit/mod.rs), `linked_exports` + `linked_vertices` (lower.rs), `remap_pixel_inputs` (bitcode), the GPU-side wiring with ABI checks + retry (pipeline/host.rs) — column-trimming + field-dropping where Legend drops whole fields; same contract, richer mechanics |
| eba0bf2 (mesh lowering, t252 shift packing, DXIL IR passes) | **verified in-tree** | `packed_shifts` (shader + draw.rs both sides), `coalesce_raw_loads` (opt.rs, aggressive_wide), `prune`, the `meshexact` plan/count machinery (the fork's evolved `LARP_MESH_EXACT` answer to Legend's MeshCone/find_mesh_alloc), group-uniformity folded into the wave/lane analysis |
| bccb2f0 (offline compute/vertex-pair validation harness) | **deferred** | Offline-only by its own text ("Do not select this path in game"), ~900 lines of test harness over Legend's emitter; adaptation without its corpus would be slop |

The lmb #9 planned-improvements list state after this session: native
single-pass mesh shaders (in-tree since long before), stricter triangle
validation (`mesh_pre_cull` + `meshexact` verify counters), reduced
unnecessary wave splitting (the fork's split decision is LDS/branch
analysis-driven, not default), removal of unused mesh shader outputs
(the link machinery + today's 1b44365), VRAM mips to streamed levels
(the kept-mip ceiling/trims), persistent shader cache (content-keyed:
container hash + translator-source BLAKE3 with comments stripped, so
rebuilds and no-op updates keep every entry) — **all closed**.

## P0 #3250 (Reflex/PCL loading deadlock) — valve + forensics

The logs (vodka-logs.zip, 3 stall occurrences) re-read with all three
builds' RVAs symbolicated against the v0.7.6 release binary (the
symbolication script re-created at `scripts/…` upstream of the repo —
`.pdata` bounds + rip-relative string extraction): the title-main stack
sits in the ingame-tick body waiting for the render thread, the render
worker waits on a title phase dependency entered through our LPT wave
machinery, every host thread idle — and all three stalls follow either a
settings apply-at-once or a low-physical-memory window (2 GB free, bulk
compile throttled). The reporter's knob bisect (LPT off, splits off,
FG off) holds: the title-internal phase protocol under 0.7.4's
priority/EcoQoS changes is their lane's remaining suspect.

**The window our code owns is closed**: `lpt_defer_wake` buffered
worker wakes that only ever flushed inside `lpt_lock_and_wake`; if the
render thread reached the queue mutex through any other path, the
buffered `SetEvent`s were lost forever — workers parked, phases queued
behind them, every dependency those phases gate waits for good, exactly
the observed all-idle deadlock (08796ee). The fix flushes a prior wave's
stale events at the next defer (Render-thread-only, the title's own wake
just late; a worker woken on an empty queue re-parks benignly). Not
claimed to fix the reporter's LPT-off hang — the commit message says so.

## The reference-borrow queue

- **Legend 791bc32 → f77c97a**: DLSS-G given up for the run when
  Streamline refuses it every present (the menu no longer claims DLSS
  generates while nothing does; other generators can take over).
  Legend refuses on NGX result codes; this fork's Streamline path
  surfaces no such code, so the adaptation counts consecutive
  per-present refusals at all counts — the operationally equivalent
  signal, same give-up/menu/log semantics, plus the reset-on-success.
- **Legend 278c845 → 56c4056**: GRAPHICS queue calls and every present
  (the pacer's and the title's) serialize on a leaf host lock — the
  nvwgf2umx crash class of vodka #4785/#2568. The fork's adaptation
  carries the lock inside `residency::execute` call sites,
  `send`/`send_groups`, the tiles send, and both `IDXGISwapChain::Present`
  sites; Legend's concurrency test carried whole.
- **The exposure readback ring (G02's other half)** — verified-covered,
  not ported: the fork already carries G02's strict key (title texture
  wins; the code itself cites Legend G02's provenance), and its DLSS
  dispatch path has no CPU exposure readback to ring — the pre-exposure
  is read from the title's dispatch descriptor, and the title's own
  read-Map path is its own copyback design.
- **PR #3683 (mesh drain)** — **excluded-amd**, not ported: an RX 7000
  hang workaround, off-by-default upstream and unproven there; no
  NVIDIA-side evidence for the barrier, which would only cost
  performance on our scope. Session 28's queue note is corrected.

## The P0 remainder

- **#3573** stays deferred: the widened parachute-shaped recovery needs
  the title image's bytes to verify the cutscene shape's resume site
  (rbx 0x7eec / rbp 0x8 / r14 0x5 / program 0x0 vs the landed guard's
  0x82a6/40/3) — this environment carries no game files by design;
  blind VEH widening is what the protocol forbids.
- The plain-Dispatch DRED sub-family (BatchCullInitArgs 9146291b/e30970f)
  loses its queue candidate to the #3683 exclusion above; it remains
  in-diagnosis pending NVIDIA-side evidence.

## lmb / larpcity open-issue passes (the record book's item 7)

lmb's 30 open issues triaged against this tree: #17 (SMT audio) —
already-fixed class (the audio/SMT fix is verified in-tree since session
13); #13 (F10 HDR) — the exact class our HDR tab work landed
(68692d9: paper-white realtime); #4/#27/#18-family black shading — the
RT-tier/blown-lighting fixes (a12774a + 0875eca) and the promoted-stage
hardening class; #39 (RR+FG on a 10.6 GB card) — the exact target of
ecc5435's idle-SR release under Ray Reconstruction on ≤10 GiB cards, with
the kept-mip ceiling and pressure trims behind it; #38 (pacing) —
even-pacing/fgcadence/sendprep class; #3/#8/#20/#29-light-half —
in-diagnosis (logs absent or lmb-architecture). Excluded: #31/#18
(RX 9070 XT). Feature requests (#14/#15/#19/#23...) are lmb-launcher
surface, not this fork's architecture.

larpcity's 50: the AMER perf candidates all verified **already in-tree**
— #6358 kept-texture two-queue protection (`crate::keptagain`, landed
8a45035 whole-module from lmb), #6357 async residency
(EnqueueMakeResident + CREATE_NOT_RESIDENT in residency.rs), #6356 the
low-RAM compile-worker throttle (visible in #3250's own log line), #6355
the pooled mip read buffers (`LARP_MIPS_READ_POOL`). #6345 (overbudget
texture corruption) maps to the tracked P1 #3255 placement-cap class.
New in-scope visual bugs recorded for the queue: #6366 (blocky
blood/mud overlay seams, RTX 4080) and #6361 (RT device-removed on a
6 GB RTX 4050 — the low-VRAM RT pressure family).

## Validation (every commit, on the combined tree)

workspace `cargo check --target x86_64-pc-windows-gnu --workspace
--tests` green (with real Linux DXC compiling the 15 fork-added
replacement shaders); clippy `-D warnings` zero on larp, larp-shader,
larp-gpu (the touched crates); larp-formats 106/106 on Linux;
larp-shader and larp-gpu windows-gnu test binaries built (the unit
tests run on Windows CI); excluded-token gate over all added lines:
zero hits. The launcher was not touched this session (its tsc/node
gates stand from session 27's green state).

## Running totals

PRs: 100 (after the racing perf lane's 4) + 2 new reference-borrow ports =
**102 / 200**. Issues: 1,255 + 1 (#3250's owned-window closed with the
valve; the family stays in-diagnosis for the title-internal half) + ~80
cross-project dispositions (lmb 30 + larpcity 50 classified against this
tree) = **1,336 / 100**. Perf/optimization commits in the log: 92 + this
session's fix-class work — the 50+ target stands met since session 28.