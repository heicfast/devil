# Architecture and Gap Analysis (Sessions 1–2, 2026-12-14)

Scope of this fork, as set by the maintainer: **Windows 11, Intel CPU,
NVIDIA RTX 50** (`d689292`). AMD GPUs, FSR, XeSS, Wine/vkd3d-proton and
Linux are out of scope and are not worked on. The baseline metrics quoted
below are the PortWatchVI report for `skuza-oss/vodka` before the fork
narrowed its scope; they are the target ladder, not a description of this
tree.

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

### Session 1 close-out: the gate goes green (2026-12-14, late)

The afternoon was an iterate-to-green loop against the Windows CI
(neither side of the pair can compile larp-gpu/larp-hle off Windows,
so the CI was the only compiler for them): the loader's two
collapsible ifs, the two test regressions the first green-build
attempt surfaced (the Add-by-zero fold arm a clippy edit of mine
dropped — found by bisecting against b4263ca with a Linux
stub-linked larp-shader test run; the heap_load_kind table that
matched neither the kept arm nor the removed one), the NR pinned-
model test's fixture under GitHub's 8.3-short-name TEMP, the 79
larp-gpu/larp-game clippy reports (62 fixed per-site — one
deliberately not per clippy's own suggestion: the texevents Entry
rewrite keeps FREED_RENEWED for occupied entries only — and 8
categories workspace-allowed with every site listed in Cargo.toml as
the burn-down), the merge of the maintainer's parallel clippy pass
and its five residuals, the Span refactor's test caller, the stale
`clippy::rc_arc` allows (a lint 1.98 removed), and larp-hle's five
reports (the last crate `--lib` reaches; apps/larp is bin-only).

**`da6acd4`: the first fully green Windows build of this fork** —
release build, all workspace lib tests, clippy gate. The game-test
harness then ran for the first time (every earlier run was skipped
behind a failed build) and failed on its own lookup: the workflow's
`permissions:` granted `contents: read` only, and listing
windows-build runs / downloading the artifact is the Actions API —
`actions: read` added (`539d92f`). What remains for the harness is
the run itself: the XISO error-path validation on the GitHub runner,
then the `gpu-windows` self-hosted runner (i7-14650HX + RTX 5050)
for real-title measurement — Session 3 of the roadmap.

## 4. Gap analysis against the baseline metrics

| Baseline (PortWatchVI) | Where this tree stands | Code-level gap |
| --- | --- | --- |
| 96% reach Playable, 2% stop "In the world"; 0.12 crashes/h | Unknown on the fork's scope; the fork has never had a green build to measure with | No green CI, no harness runs yet. Fix pipeline first (done this session), then run `game-test.yml` on the RTX 5050 runner |
| RT ON 30 fps; RTX 3070 28→17 fps anomaly | RT is stable-tuned for NVIDIA already (fast-trace TLAS-only, Xid-109 compaction strip, refit fallback) **plus the v0.7.2 RT correctness set** (immutable-BLAS generation lifetime, fence-gated TLAS publication, complete UAV barriers, updatable-RT compaction guard — absorbed in `321ee90`) | Out of scope: RTX 3070 is Ada/Ampere hardware the fork does not target. Remaining: measure the absorbed set on the RTX 5050 runner |
| 8-10 GB VRAM / 11-12 GB RAM | Size-segregated heaps, `LiveSlab`, DXCache trimmer, commit-headroom gates **+ pooled `CardConstPool` (~600 MiB Bind VRAM) + the pager pressure ladder (absorbed); `eeb86ae`'s incomplete-replacement rejection (absorbed)** | Measure on hardware; nothing known-open |
| Fidelity 76%; RT lighting 62%, reflections/shadows 68%, textures 69% | 113 replacement shaders (109 + 4 promoted-binding compute with `.cbvs/.srvs/.tsrvs/.tuavs` sidecars) + the full translator + VSH5 shader cache **+ DLSS 5 Neural Rendering for RTX 50 in-tree (off by default, NVIDIA-signed local DLL, launcher/F10 gated)** | NR-on vs NR-off evaluation on real hardware (Session 4+) |
| DLSS quality | NGX SR + Streamline FG + Reflex 2 + RR + NR all in-tree | Verification only: SDK validation layers, latency/pacing measurement, visual regression — none can run from this sandbox |
| Cross-vendor | Out of scope by maintainer decision | The adapter warning makes silent out-of-scope runs visible |

## 5. Roadmap (session-by-session)

**Session 1 (prior): make the platform trustworthy.** Green-build
prerequisites: clippy gate satisfied on all locally-checkable crates,
the kills-go-on cache-key bug fixed, vkd3d remains gone, user-facing
text honest, out-of-scope adapters announced. Push and confirm
`windows-build` green end to end; if the workspace clippy still fails
on a Windows-only crate (larp-gpu/hle/loader/game, `apps/larp`), fix
those lints next — they are invisible from this sandbox.

**Session 2: absorb upstream v0.7.2 (this session).** The maintainer
chose cherry-picking onto the fork (over the replay-rebase of §5) and
directed the Intel CPU branch merged. Five upstream commits are in, each
adapted to the fork's scope:

1. **`321ee90`** ← upstream `60e4ffd` (the v0.7.2 core): promoted
   direct root-signature bindings (`LARP_PROMOTE_BINDINGS=0` kill switch)
   with the four promoted compute replacements + `cbvs/srvs/tsrvs/tuavs`
   sidecars, VSH5 shader cache, guarded/CLASS_CONE_MUL/profiles in
   larp-shader, the pooled `CardConstPool` (~600 MiB Bind VRAM) and the
   memory/pager pressure ladder, the RT correctness set (immutable
   generation lifetime, fence-gated TLAS publication, complete UAV
   barriers, updatable-RT compaction guard), and **experimental DLSS 5
   Neural Rendering** (off by default; RTX 50 + NVIDIA-signed local
   `nvngx_dlssnr.dll`; the full dlssfg input plumbing and present-path
   retire). Scope-stripped: `linux/*` hunks, the XeSS FG inputs
   (`XefgInputs`/`take_for_xefg`/`LARP_XESS_FG`), the FSR generator body
   (the present path stays Streamline-only), and every AMD-era pass
   symbol (amd_branches, AmdBranches, host_is_amd, rdna2, RX 9000,
   AMD lighting defaults, FACE_RIG gate, coherent_views,
   LARP_BVH_FENCES/COHERENT_VIEWS/HEAP_FIRST_LANE/PLAIN_INTS identity
   keys). New-code clippy fallout (13 lints) fixed in tree.
2. **`b9e44a0`** ← `cac12de`: opt-in adaptive mip-limit scaling (clean).
3. **`12fd96d`** ← `d488567`: v0.7.2 release versioning (clean).
4. **`1795221`** ← `eeb86ae`: incomplete promoted replacements are
   rejected (register check before selection/manifest hashing); the
   launcher's `release_shader_name` + updater allow-list carry the four
   sidecar extensions (the fork's `pcsetup.rs` gained the ported test;
   upstream's split-module and linux hunks dropped).
5. **`4710f09`** ← `389813d`: CI anti-malware guard hardening (clean).

Then the Intel CPU branch **`712d16b`** — merged on the remote as PR #1
(`ee6781b`, with the CI's loader-clippy fix `5d3108e`) while this session
ran, so the session's own cherry-pick of it was dropped as a duplicate in
the rebase: CPUID reader + hybrid P/E topology + affinity module +
`vodka cpu` + launcher CPU facts (see
`docs/nvidia-intel-gap-analysis.md`). Plus two small fixes of this
session: the NR upscaler hint is DLSS-only (`fd58745`), and AVX-VNNI is
gated on the OS's AVX state like AVX2 (`bf78702`).

Verified in this sandbox (Linux, rustc 1.98.1): `cargo check --tests` +
`cargo clippy -D warnings` clean on larp-core, -shader, -formats, -pe,
-pipeline, -deflate, -opus, -ultrawide, -tracy; larp-core 33/33 tests,
larp-formats 87 tests, all linkable suites pass; launcher `tsc`-clean,
`node --test` **84/84**; rustfmt parse validation on every Windows-only
file edited. Not runnable here: larp-gpu/larp-hle/apps/larp compile and
the full `cargo test -p larp` gate — those are the Windows CI's job; the
next push is the first with the v0.7.2 core in it, so expect that gate to
be the real reviewer of the hand-merged files (dlssfg.rs, rt.rs,
shader_replace.rs, manifest.rs above all).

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
- **Upstream strategy**: decided — the maintainer chose cherry-picking
  onto the fork (Session 2 did exactly that; the hand-merge cost of
  `60e4ffd` against the rewritten tree is now paid). Future upstream
  core commits cherry-pick the same way; the launcher-ux/i18n/Linux line
  is still skipped permanently, and single launcher features, if wanted,
  come from the merge-line tip, never from individual i18n commits.
