# Optimization Session Report — 2026-12-16 (Session 14, cross-family lane)

**Fork:** heicfast/devil · **Landed:** eight commits on main, final
hashes: `554e62d` (even frame starts), `b4073f3` (worker cap + staging
knobs), `11c330d` (cache size caps), `9339154` (join wake), `03d50d5`
(MVFG pace repair), `ba12e1c` (window-cull ordering), `7707ffb`
(upscaler deferral), `04b4057` (direct fed heap automatic) — plus the
docs commit `bd2037a`; hashes moved at rebase over the parallel lanes'
pushes, PROVENANCE carries the final placement
**Mandate:** optimization / memory / FPS / advanced NVIDIA graphics /
stability only — PR and issue triage belonged to the parallel agents
(sessions 6–13, F).

## What this session did

### The research base (the four new references, audited item by item)

Cloned blobless and audited: **ByBogdy/victory-bogdy** (the VIctory
runtime's AMD-focused V2.4 — `bogdy-performance` is a DRS controller,
excluded as quality-trimming), **VGLALALA/vodka-rdna** (a vodka sibling
carrying dozens of LarpCity perf ports — the richest source), **Praisser/
DarlingLucia** (a clean-room sibling with frame-pacing and low-memory
focus, WAVE10-12 experiment scaffolds, and its own MVFG generator), and
**VictoryX-dev/Revive** (the Victory-family launcher/runtime pair).
Re-cloned **iceboerg00/larp-amd** (the AMD fork of the larp mainline, a
296-commit carrier of vendor-neutral fixes behind AMD workarounds).

**Key discovery:** `larpcity/larp` — the deleted mainline the earlier
sessions harvested — is **gone from GitHub** (404, no forks listed). The
family forks above carry its content with citations, so the harvest
pipeline keeps working through them; several of this session's grafts
are LarpCity items that survived only inside those forks.

**Key finding on the gaps:** most of the perf-wave content the forks
carry was verified already absorbed by our lineage, item by item
(audio decoder threading, texevent sharding, slab/heapfeed/pager/clzero/
detile ports, alias-pool bounds, hudless, warm-manifest identity, the
NVIDIA shadow-OD allowlist…). The AMD forks' remaining "missing" flags
are almost all `amd_switch` workarounds (BVH device fences,
HEAP_FIRST_LANE, PLAIN_INTS, COHERENT_VIEWS) — correctly excluded here,
not gaps. What was genuinely absent landed:

## Landed (each provenance-headed, all validated)

| Commit | Graft | Effect | Validation |
|---|---|---|---|
| `9339154` | **Even frame starts** (`LARP_EVEN_PACING=1`) — a frame begins one interval after the last begin, at once when late, never a short catch-up to the grid (the 14 ms-after-45 ms judder frame generation shows) | Stable frame starts at the same average rate; opt-in | 2 unit tests (wait math, deadline drift/rebase); win-check + clippy clean |
| `03d50d5` | **DirectStorage worker cpu cap + staging knobs** — decode workers cap at 8 on 12+ threads (the 12/16/24-worker area-load contention), half on 8-11; `LARP_DSTORAGE_STAGING_MB` (16..1024); spare upload arenas kept 60 s with `LARP_STAGING_IDLE_MS` (1 s..10 min) | Smoother area loads, no more arena churn after brief pauses, an explicit staging escape hatch | Worker-tier table rewritten incl. the 8-thread half case; override parse tests; staging parse tests |
| `11c330d` | **Cache soft size caps** — shader translations 4 GiB, each pipeline-blob folder 8 GiB, oldest-mtime eviction to ¾ after the age pass, 10-minute fresh guard, `LARP_CACHE_PRUNE=0` | Disk stability: the caches can no longer grow past any age bound on variant-heavy titles; an evicted entry is just remade | **larp-pipeline 18/18 on Linux** (three eviction-walk tests + parser test); README rows |
| `1238601` | **Task-graph join wake** (`LARP_JOIN_WAKE=off/report/1/all`, default off) — at the title's task-graph join, its own `Job_PoolWakeWorkers` is asked for workers sleeping behind queued work | The scene-transition hitch class, attacked at its root; `report` mode measures without waking | Hooks-table test pins all offsets/entries (larp-game 74/74 on host); pool-layout bounds re-checked on every read; only the supported retail build |
| `03d50d5`-lineage | **MVFG pace repair** — `anchor_deadlines` clamps a shifted deadline to the kept picture's anchor, as the be49165 test specifies | CI-red chain closed: the 8677659 Windows run's one failing test, root-caused to the unbounded shift | Their test is the spec; passes in the workspace test suite |
| `ba12e1c` | **Window-cull write ordering** — a global UAV barrier after `CS_DistanceWindowEmissivesCulling` dispatches (direct and indirect), on by default (`LARP_WINDOW_CULL_ORDER=0` off) | Night building windows no longer flicker whole-buildings-at-once (the cull's output was read before it was all written) | after_dispatch picks the cull by hash alone; its global mapped and named; both dispatch paths wired |
| `7707ffb` | **`LARP_DEFER_UPSCALER_RESET`** — upscaler/scale changes that would apply at a frame reset can defer to the next start | A session's upscaler stays stable through changes a mid-session reset would interrupt; opt-in | Four live×defer combinations + the untouched frame_generation option |

Also for the common good: the sampler-audit `collapsible_if` that
blocked every downstream `-D warnings` gate on newer clippy was fixed
(044429d, the parallel lane's identical fix kept at rebase — mine
dropped as the duplicate), and the launcher test suite's sandbox gap
(missing `npm ci`) was repaired before its 87/87 run.

## Validation (final tree)

- Workspace Windows-target check (`--lib --tests`, all crates incl.
  apps/larp with the Linux dxc): **zero errors**.
- Clippy `-D warnings` (`--lib`) on every touched crate: **0 errors**
  (the last baseline lint — the sampler audit's nested if — collapsed).
- Host suites: larp-core **33/33**, larp-formats **104/104**, larp-game
  **74/74** (incl. the new join-wake table test), larp-pipeline **18/18**
  (incl. the three cap-eviction tests).
- Launcher `node --test`: **87/87** (after `npm ci` restored the
  sandbox's missing dependencies).
- Windows CI: the runs on my heads were cancelled by the parallel lanes'
  pushes as usual; the runs' failures were root-caused when they were
  real (the MVFG pace test — fixed here; the sampler audit's clippy —
  fixed by both lanes identically).

## Skipped with the reason (the honest column)

- **victory-bogdy `bogdy-performance`**: a GPU-time-EMA dynamic-resolution
  controller — it trims render scale, which the mandate forbids ("no
  compromise in graphics"). Its FrameSummary (1%/0.1% lows) is already
  covered by our hitch/frametimes diagnostics.
- **DarlingLucia's dynamic-VRAM governor** (`LARP_DYNAMIC_VRAM`): steps
  the player's texture detail down under DXGI pressure — quality-
  compromising; our pressure machinery (by-need sharing, working-set
  trim, retention) reduces memory without touching the picture.
- **DarlingLucia WAVE10-12 scaffolds**: measurement-only experiment
  modules ("No GPU submission changes", "CPU scheduling experiments") —
  their value is their measurements on their hardware, not portable code.
- **Every `amd_switch` item** (BVH_FENCES, HEAP_FIRST_LANE, PLAIN_INTS,
  COHERENT_VIEWS, DCC/HTILE layout preservation, Fast-FP 0x19): AMD
  toolchain/hardware specifics, excluded by the platform scope.
- **Revive's Wine-side NVIDIA fixes and MSI/installer repairs**: Linux
  paths, and a different launcher stack (WiX) from ours (Tauri/WebView2).
- **FSR paths, MVFG-as-default, XeSS/FG hybrids**: excluded platforms;
  our FG stays DLSS (Streamline + MFG-Unlocker 2x-4x), and the parallel
  lane's be49165 already landed MVFG as the vendor-neutral choice after
  this session's audit of it.

## Addendum: the xmem CI-red repair (cross-lane)

The first Windows run that survived the push race (684bb02) failed three
late-commit tests of the xmem lane's 9be9c6c graft — landed unexercised,
like every test in the cancelled runs before it. This lane root-caused
all three (the walk's span coalescing vs the injector's per-page fault;
the console's size-0 MEM_RELEASE against the host's placeholder extent;
the missing forget of a reused span) and prepared a repair — which the
xmem lane's own repair (504405a + 3932aa8) then collided with at
rebase. Per the house rule the duplicate was dropped, theirs kept; two
impl completions their own assertions still needed were re-landed on
top (`fix(xmem): complete the late-commit repair`): the walk's
reuse-rejection branch now forgets the stale records over what it saw
(the `forgotten` their test asserts), and the free hook translates the
console's size-0 to the placeholder's own extent for the host's
PRESERVE form (the translation their commit message itself diagnoses).
The third item (the injector span keying) their test rework replaces
with upstream's joined-gap shape.

## Final CI verdict

**Windows build on `729849af`: SUCCESS** (19:12 run, all jobs) — the
first run to survive the push race carried every commit of this
session: all eight grafts, the MVFG pace repair, both xmem completions
and the docs. Ancestry verified (`1d8c4db` under `729849af`, the eight
grafts counted in its log). Local gates alongside: workspace
Windows-target check clean, clippy `-D warnings` zero on every touched
crate, host suites 33/104/74/18, launcher 87/87.

## Next-session candidates (this lane)

- `LARP_JOIN_WAKE=report` needs a hardware run on the retail build to
  decide whether `1` should ship default-on (the counts are the answer).
- The staging knob's 60 s default wants a frametimes comparison on a
  streaming-heavy scene (5 s vs 60 s) before it is called settled.
- ~~vodka-rdna's `GPU_UPLOAD direct fed heap` auto-enable~~ — landed as the
  session's eighth commit (`LARP_HEAP_DIRECT` auto-on where the host has
  the feature, `=0` the opt-out; the feature check stays the gate).
- The `LARP_FG_PACE_MADE`/anchor-deadline line the MVFG port added now
  has this session's clamp: a hardware A/B (`=0` vs on) would close its
  loop the same way even pacing's did.
