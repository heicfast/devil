# Architecture and Gap Analysis (Session 1, 2026-12-14; Session 2 added below)

Scope of this fork, as set by the maintainer: **Windows 11, Intel CPU,
NVIDIA RTX 50** (`d689292`). AMD GPUs, FSR, XeSS, Wine/vkd3d-proton and
Linux are out of scope and are not worked on. The baseline metrics quoted
below are the PortWatchVI report for `skuza-oss/vodka` before the fork
narrowed its scope; they are the target ladder, not a description of this
tree.

> **Session 2 (2026-12-15) — see §7.** Upstream v0.7.2 core absorbed by
> cherry-pick (`60e4ffd`, `cac12de`, `eeb86ae`, `389813d`), the Intel
> CPU branch folded in, and `vodka gpu` added. §5's replay-rebase advice
> was superseded by the maintainer's cherry-pick directive; the picks
> landed on `session2/upstream-v0.7.2-core` with all conflicts resolved
> in the fork's scope.

## 1. What this fork is

A standalone private repository (`tensorkernel/vodka`, no GitHub fork
relationship) sharing history with `skuza-oss/vodka` at merge-base
`0585b40` (v0.7.1). The fork carries 25 commits of scope reduction on top;
upstream is 71 commits ahead (v0.7.2 line), of which 66 are launcher/i18n/
Linux work this fork does not want. Four upstream commits matter to it
(§4).

## 2. Architecture (as audited)

**Execution model.** No CPU recompilation: the Xbox Series x64 title
executable runs natively on Windows; `larp-loader` maps it, `iced-x86`
locates title code by pattern, and `apps/larp` places detours
(`frame_upscaler_pick_mode`, the FidelityFX loader imports, the BVH
builder imports, keyboard/mouse hooks). `larp-hle` answers the console's
module imports (Xbox-era D3D12x, audio, XMA/Opus decode via `larp-opus`,
deflate via `larp-deflate`/zlib-rs). `larp-game` holds title-version
offsets tables and settings; `larp-ultrawide` is the built-in
VI-Ultrawide.

**Shader translation (`larp-shader`).** A title shader is a DXBC
container whose DXIL part carries Xbox additions: an `XDAT` table into
zlib-packed `FSSM` blobs holding the program's real code — native GFX10
(RDNA2) machine code with root layout and wave size. The translator
parses the container, patches known-bad code by hash, substitutes
listed inline BVH walks with synthetic ray-query instructions, decodes
GFX10 into SSA IR, structurises control flow, tracks descriptors to the
root signature, and lowers to hand-written LLVM 3.7 bitcode wrapped as a
PC SM 6.6 DXIL container — no external compiler, no dxil.dll signing
(digest computed in-process). Console wave64 programs whose cross-lane
code stays in 32-lane halves become two host waves of 32 with explicit
exchange forms; anything still needing 64 lanes is refused rather than
miscompiled. On RTX 50 (`WaveLaneCountMax` 32) the wave32 forms are the
only ones taken. Hand-written HLSL replacements for individual programs
(`shaders/replace`, 109 shaders + `.views`/`.interface` sidecars, DXC
at build time) swap code over the translation's binding contract.

**Host GPU (`larp-gpu`).** Native D3D12, Agility SDK 1.620.2, feature
level 12.0, **SM 6.6 + enhanced barriers + descriptor-indexing root
flags required** (hard checks at device creation). D3D12MA-based
allocation, per-pipeline cached blobs in `<cache>/pipelines/blobs`
(256-bucket disk index, `D3D12_CACHED_PIPELINE_STATE`, writer threads
behind a byte gate), a warm-pipeline manifest keyed by blake3 over exe +
translation settings + replacements + sampler places + `d3d12.dll`/
`D3D12Core.dll` bytes + the `LARP_*` environment. DXR 1.1 for ray
tracing with the title's own BVH builder detoured; `PREFER_FAST_TRACE`
promoted on the TLAS only (BLAS promotion inflates them ~1.47x on
NVIDIA, issue #66); `ALLOW_COMPACTION` stripped from updates (NVIDIA Xid
109 hangs). DLSS Super Resolution talks to **NGX directly**
(`_nvngx.dll` via the driver's registry keys), frame generation through
**Streamline 2.14.16** manual hooking with MFG-Unlocker or the INT8
package, Reflex 2 latewarp, DLSS Ray Reconstruction via NGX feature 13.
NVIDIA specifics: `nvprofile` DRS shader-heap setting, DXCache
`drivercache` trimmer, `set_host_nvidia` float forms/`USER_ZERO` (both
hashed into the cache keys), the Blackwell tiled-shadow `-Od` sidecar
(`needs_shadow_od`: 0x10de + RTX 50xx name + UMD build 616-620, never
falls back to `-O3`).

**Verification.** `windows-build.yml` (push to main + PRs): release
build of `vodka.exe`, workspace `--lib` tests, clippy `-D warnings`.
`check.yml` (PRs): packaging fixtures, launcher pnpm tests, `cargo test
-p larp`. `game-test.yml`: on GitHub-hosted runners validates the
error path against an original-Xbox XISO (must fail cleanly, fast, no
hang); the same workflow is the FPS/record harness on a self-hosted
`gpu-windows` runner (i7-14650HX + RTX 5050). Offline replay docs:
`docs/cpu-replay.md`, `gpu-replay.md` (DLSS RCAS pass only),
`frame-warp.md`, `visual-regression.md`.

## 3. State at session start, and what this session changed

At session start `main` (647bbae..b4263ca) was **red**: the Windows CI
added in `747bcdd` had never been green — build `-D warnings` fallout,
then 8 failing lib tests, iterated commit by commit while this audit
ran. This session adds four commits on top of `b4263ca`:

1. **`9b81eca`** — the 22 clippy lints that would fail the gate the
   moment the build went green (9 are a clippy 1.98 false positive:
   `redundant_guards` suggesting float-literal patterns, allowed with a
   note on that one match; the rest fixed properly), plus the dead
   `FORCED_WAVE32` cell, the dead `Shader::coherent_views` field and
   the stale AMD-era docs in `larp-shader`; `larp-formats`'s AVM2 `not`
   keeps the opcode's name with an allow.
2. **`d81a803`** — correctness: `LARP_KILLS_GO_ON` was unkeyed since
   `hash_amd_settings()` went; a run asking for a different pixel-kill
   form could be served stale-cache translations with different kill
   semantics. Now keyed in both the shader cache and the warm manifest.
3. **`a29b723`** — the last vkd3d-proton remains (dead `vkd3d_host()`
   stub + branch, empty `prepare_host()` and its call chain) and scope
   honesty: a non-NVIDIA adapter that passes the capability checks now
   gets one explicit warning that it is outside the fork's scope.
4. **`72260c8`** — user-facing text and scripts stop promising FSR/XeSS;
   the offline `get-runtimes.ps1` test's default-plan assertion is
   fixed (it would fail on the reduced catalog).

Verified locally (this Linux sandbox): `cargo check` + `cargo clippy
-D warnings` clean on every crate it can compile (larp-shader,
-formats, -core, -pe, -pipeline, -deflate, -opus, -ultrawide, -tracy),
rustfmt parse validation on every Windows-only file edited. The full
gate (build, workspace lib tests, clippy, `cargo test -p larp`) runs on
the Windows CI; larp-shader's lib tests link `LoadLibraryW` and cannot
run on Linux.

## 4. Gap analysis against the baseline metrics

| Baseline (PortWatchVI) | Where this tree stands | Code-level gap |
| --- | --- | --- |
| 96% reach Playable, 2% stop "In the world"; 0.12 crashes/h | Unknown on the fork's scope; the fork has never had a green build to measure with | No green CI, no harness runs yet. Fix pipeline first (done this session), then run `game-test.yml` on the RTX 5050 runner |
| RT ON 30 fps; RTX 3070 28→17 fps anomaly | RT is stable-tuned for NVIDIA already (fast-trace TLAS-only, Xid-109 compaction strip, refit fallback) | Out of scope: RTX 3070 is Ada/Ampere hardware the fork does not target. For RTX 50 the lever is upstream `60e4ffd`: immutable-BLAS generation lifetime, fence-gated TLAS publication, complete UAV barriers, updatable-RT compaction guard |
| 8-10 GB VRAM / 11-12 GB RAM | Size-segregated heaps, `LiveSlab`, DXCache trimmer, commit-headroom gates | Upstream `60e4ffd`'s `CardConstPool` pooled ~600 MB of Bind VRAM; `eeb86ae` hardens its replacement loading. Highest-leverage absorption |
| Fidelity 76%; RT lighting 62%, reflections/shadows 68%, textures 69% | 109 replacement shaders + the full translator; VSH5 cache upstream | Upstream `60e4ffd` adds 4 promoted-binding compute replacements with `.cbvs/.srvs/.tsrvs/.tuavs` sidecars + VSH5 shader cache + DLSS 5 Neural Rendering for RTX 50 (off by default, NVIDIA-signed local DLL). Directly aimed at the fidelity ladder |
| DLSS quality | NGX SR + Streamline FG + Reflex 2 + RR already in | Upstream NR gating is the remaining piece |
| Cross-vendor | Out of scope by maintainer decision | The adapter warning (this session) makes silent out-of-scope runs visible |

## 5. Roadmap (session-by-session)

**Session 1 (this one): make the platform trustworthy.** Green-build
prerequisites: clippy gate satisfied on all locally-checkable crates,
the kills-go-on cache-key bug fixed, vkd3d remains gone, user-facing
text honest, out-of-scope adapters announced. Push and confirm
`windows-build` green end to end; if the workspace clippy still fails
on a Windows-only crate (larp-gpu/hle/loader/game, `apps/larp`), fix
those lints next — they are invisible from this sandbox.

**Session 2: absorb upstream v0.7.2.** Replay this fork's 25 commits
onto `public/main` (upstream never touched the deleted AMD/XeSS/Linux
files, so the deletions replay cleanly) rather than cherry-picking
`60e4ffd` against the rewritten tree (~15 hand-merged files). Take
`60e4ffd` (promoted bindings + pooled Bind VRAM + RT fixes + DLSS 5 NR
for RTX 50), `cac12de` (adaptive mip limits, opt-in), `eeb86ae`
(incomplete-replacement rejection). Required companions: extend the
sidecar match in `apps/larp/build.rs` and the release allow-regex in
`scripts/build-release.ps1` to `cbvs|srvs|tsrvs|tuavs`; port the
launcher NR gating with FSR/XeSS prose stripped. Skip permanently:
`fafdbba` and the 66-commit launcher-ux/i18n/Linux line; take any
single launcher feature later from the merge-line tip, never from
individual i18n commits.

**Session 3: measure.** Turn `game-test.yml` onto the self-hosted
`gpu-windows` runner (i7-14650HX + RTX 5050) with a real Series title
on the `game-copy` release: first-frame/world-entry times, crash
count, VRAM/RAM peaks, fps histogram — the numbers the PortWatchVI
ladder is made of, on this fork's own scope. Extend `gpu-replay.md`
beyond the RCAS pass if the harness shows GPU-side regressions.

**Session 4+: fidelity ladder.** In fidelity-gap order (RT lighting 62%
→ shadows/reflections 68% → textures 69%): evaluate NR-on vs NR-off
with `visual-regression.md`'s 3-run procedure on the RTX 5050; audit
the 62-69% features' replacement shaders against Series X captures;
only then tune RT build flags per-scene. Every change lands through
the now-green CI with a benchmark before/after in the commit message.

## 6. Decision points for the maintainer

- **rustfmt**: the tree is ~7,200 hunks away from its own
  `rustfmt.toml` (upstream equally). Either adopt it once in a
  dedicated whole-tree commit at a milestone (blame-polluting but
  one-time), or drop the config. CI has no fmt gate either way; this
  session matched surrounding style rather than reformat.
- **Enforce or announce the vendor scope**: currently a non-NVIDIA
  adapter that passes SM 6.6 + enhanced barriers runs with NVIDIA
  features off (this session adds the warning). A hard reject at
  `select_device` is a one-line change if "supported" should mean
  "enforced".
- **Upstream strategy**: replay-rebase (recommended, §5 Session 2) vs
  cherry-pick. Decide before more fork-side work lands on `main` —
  every fork commit makes the replay trivially cleaner, so the earlier
  the better.

## 7. Session 2 record (2026-12-15): upstream v0.7.2 core absorbed, Intel CPU folded in, `vodka gpu`

Branch: `session2/upstream-v0.7.2-core`, six commits on `main`
(`9af4865`). The maintainer directed cherry-picking (not the §5
replay-rebase); that is what landed.

**Picked from upstream (with the conflicts resolved in the fork's
scope; each resolution is documented in the pick's commit message):**

1. `60e4ffd` — promoted direct root-signature bindings
   (`LARP_PROMOTE_BINDINGS=0` kill switch), `CardConstPool` (~600 MB
   Bind VRAM), VSH5 shader cache, upstream's RT lifetime/barrier fixes,
   and experimental **DLSS 5 Neural Rendering** for RTX 50 (RTX 50
   adapter + signed `nvngx_dlssnr.dll` gating, launcher + F10 rows,
   NR inputs wired through `dlssfg`'s input pool). Resolution kept our
   single DLSS generator path (no `xefg`/`fsrfg`), re-specialized the
   Wine-conditional RT machinery to the native false path
   (`RtHost`/`keep_whole`/`order_position_copies` out,
   `copy_plan` without the keep-whole arm, the `C_COMPACT_WHOLE`
   counter slot kept for stable telemetry indices), kept
   `CLASS_CONE_MUL` (upstream's non-AMD default) while dropping the
   RX 9000/AMD-lighting tables, took the `quad_mask` field (the merged
   code reads it) and left `coherent_views` dead, and extended
   `SWITCHES`/`RUNTIME_ONLY` only with keys whose features exist here.
2. `cac12de` — opt-in synchronized adaptive mip-limit scaling
   (`LARP_ADAPTIVE_MIP_LIMITS=1`, off by default). Clean.
3. `eeb86ae` — promoted sidecar preservation across releases and
   incomplete-replacement rejection; `linux/package.py` stays deleted,
   and the CHANGELOG entry is fork-scoped (the launcher-redesign/i18n/
   Linux sections of upstream's 0.7.2 notes do not describe this tree).
4. `389813d` — CI anti-malware guard hardening. Clean.

**Skipped, permanently:** `fafdbba` and the launcher-ux/i18n/Linux
line (~68 commits), `9aee551` (QA2 i18n), `d488567` (release prep —
this fork's versioning is its own). The launcher NR gating came with
`60e4ffd` itself (RTX 50 regex, upscaler-required, stale-pref
switchable off); its upscaler hint says DLSS only.

**Intel CPU branch folded in** (`712d16b`, PR #1): the CPUID reader,
hybrid P/E topology walk, affinity module, `vodka cpu`, the run-log
`cpu` line, launcher CPU facts and the AVX2 gate. Its PR's red CI was
only the two pre-existing larp-shader test regressions that `9af4865`
had already fixed on `main` (verified in the job logs: the release
build itself finished, 26.86 MB). `docs/nvidia-intel-gap-analysis.md`
is its Phase 0 audit; its roadmap (measurement-first P/E caps,
oneAPI only if it measurably wins) stands.

**New:** `vodka gpu` (`larp-gpu` `support.rs`) — the DXGI adapters in
the runtime's own order with each one's user-mode driver build, the
NVIDIA scope line, and the DLSS/Streamline/MFG runtime files with the
versions their own version resources carry. With `vodka cpu` this
closes the one-place support report; what needs a game run (NGX's own
version lines, the device checks) stays in the run log, as the
`support.rs` doc comment says.

**Verification from this Linux sandbox:** `cargo clippy -- -D
warnings` clean and 119 lib tests green on every compilable crate
(core 33, pe 1, formats 85, pipeline 2, deflate 7 + opus; larp-shader
clippy-clean, its lib tests need Windows); the launcher: `tsc
--noEmit` clean, 84/84 node tests; `support.rs` compiled verbatim for
`x86_64-pc-windows-msvc` (windows 0.62 signatures verified against the
target); every Windows-only file parse-validated with rustfmt; and a
tree-wide sweep found no reference to a removed module (`xefg`,
`fsrfg`, `host_is_amd`, `on_wine`, `amd_branches`, RX 9000) outside
historical prose. The full Windows gate (release build, workspace lib
tests, clippy, `cargo test -p larp`, packaging fixtures) runs when the
branch is pushed.

**Not done here, and why:** P/E-aware worker caps, oneTBB/icx
evaluation and the RTX 3070/3060 RT-ON anomaly work all need
measurements on real hardware first (the VTune/Advisor plan in
`docs/nvidia-intel-gap-analysis.md` §4); landing them blind would be
tuning by guesswork, which this project's rules forbid. The next
session should run the measurement plan, then land the caps one call
site at a time behind env overrides.
