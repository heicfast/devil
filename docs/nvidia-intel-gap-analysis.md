# Architecture & Integration Gap Analysis — NVIDIA SDK and Intel CPU (Sessions 1–2)

This is the Phase 0 audit of the layer's NVIDIA and Intel surfaces: what is
already integrated, what each official SDK requires that is missing, and the
session-by-session plan that closes the gaps. Baseline: commit `5ef72de`
(main) for Session 1; Session 2 absorbed upstream v0.7.2 and merged this
branch (see `docs/architecture-gap-analysis.md` §5).

Scope of the platform is unchanged: Intel CPUs (x86-64) and NVIDIA RTX
GPUs, Windows 11; everything AMD/Intel-Arc is out (and was already removed
by the platform scope reduction).

## 1. Official SDK versions this work targets (verified, 2026-12)

| SDK | Version | Where it comes from |
| --- | --- | --- |
| NVIDIA DLSS (SR/RR/FG models) | 310.9.16 — the "DLSS 5" SDK generation (DLSS 4.5's second-gen transformer models and 6x Dynamic MFG preceded it; see NVIDIA's DLSS SDK release notes) | `scripts/get-runtimes.ps1` pins `nvngx_dlss.dll` / `nvngx_dlssg.dll` from the official `NVIDIA/DLSS` GitHub repo, SHA-256 verified |
| NVIDIA Streamline | 2.14.16 (latest official release) | pinned ZIP from `NVIDIA-RTX/Streamline` releases, SHA-256 verified per file |
| MFG-Unlocker (DLSS-G on 20/30/40-series) | 1.7.3 (dashdogy/MFG-Unlocker) | pinned ZIP, SHA-256 verified; opt-in, user-controlled |
| NVIDIA Reflex | NVAPI (nvapi64.dll, `nvapi_QueryInterface` ids) + Streamline `sl.reflex` | the driver's own; no redistributable involved |
| NVIDIA NVAPI | QueryInterface ids hardcoded (low-latency 0xAC1CA9E0 etc., DRS ids in nvprofile.rs) | driver-provided, loaded at runtime |
| Intel oneAPI | 2026.2 (toolkit); oneTBB/oneMKL not yet linked — Session 3 evaluates | Intel's official installer/redistribution, EULA documented |

The "DLSS 5" request maps to the latest official DLSS SDK generation:
**310.9.16**, which is what the downloader already pins. No undocumented or
leaked APIs are used; every NGX call goes through the documented
`NVSDK_NGX_D3D12_*` exports, and Streamline through its documented
`sl_*` C API (structures checked against 2.14.16 headers at
`crates/larp-gpu/src/streamline.rs:33`).

## 2. What is already integrated (no re-implementation needed)

The audit found the NVIDIA surface far more complete than the brief
implied. Everything below is live, feature-gated, logged, and unit-tested
in `crates/larp-gpu`:

- **DLSS Super Resolution** (`dlss.rs`, 2.3k lines): the title's FidelityFX
  upscaler import is hooked and answered by NGX DLSS — context create,
  jitter/phase queries, dispatch with full input set (colour, depth,
  motion vectors, exposure, reactive/alpha masks, HDR flag, auto-exposure),
  quality presets DLAA..Ultra Performance, transformer **preset selection
  (`LARP_DLSS_PRESET`, default K)**, dynamic render scale
  (`ask_scale`/`ask_upscaler`), and per-frame diagnostics. NGX is loaded by
  pointer from the driver core `_nvngx.dll` — nothing NVIDIA-owned ships
  in the repo (EULA-compliant).
- **DLSS Ray Reconstruction** (`rr.rs` + `rr/convert.rs`, 740+ lines):
  NGX feature 13 with a G-buffer converter (linear diffuse albedo,
  EnvBRDFApprox2 specular, octahedral normal decode, gloss→roughness),
  guide-age tracking, transparent fallback to SR, bias-mask policy module
  (`dlss/bias_mask.rs`) and telemetry (used/fell-back/switch counters).
- **DLSS Frame Generation / MFG** (`dlssfg.rs` + `streamline.rs`, 3k lines):
  Streamline manual hooking, factory proxy for the swapchain, per-frame
  camera constants, HUD-less colour tagging, depth/MV copies by title list,
  2x–4x (`MOST_GENERATED = 3`), `eWarnOutOfVRAM` (39) handled as success
  (the stuck-FG watchdog fix), resource retention while off, give-up
  watchdog. MFG-Unlocker path for RTX 20/30/40 exists in the downloader and
  runtime plan.
- **Reflex** (`reflex.rs`, 533 lines): NVAPI low-latency with correct
  marker topology — simulation markers around the title's in-game tick,
  frame numbers carried update→render→submit→present through the three
  hand-off points, sleep at input read, Off/On/Boost modes from the
  settings menu, live status. Proton/dxvk-nvapi path also handled.
- **Frame Warp (Reflex 2 latewarp)** (`framewarp.rs`, 1.9k lines): NGX
  latewarp with edge-mirrored margins and a bidirectional distortion field
  (Streamline kBufferTypeBidirectionalDistortionField), experimental.
- **NVAPI driver profile** (`nvprofile.rs`): DRS session, application
  profile, the shader-heap setting (0x001ABC0F / bit 0x40000000) applied
  idempotently at start and via `vodka nvprofile` (exit-code contract with
  the installer's `configure.cmd`, incl. the admin-rights retry).
- **Aftermath** (`aftermath.rs`, feature-gated): GPU crash dumps decoded
  to JSON, shader line tables, Nsight-compatible.
- **HDR** (`hdr.rs`), sharpening (`sharpen.rs`), mip-bias for the upscale
  ratio, and Streamline's PCL frame markers.
- **Launcher UX** (`launcher/`): NVIDIA vendor gating with reasons
  (e.g. "DLSS needs an RTX card."), runtime plan (which of
  D3D12/DLSS/DLSSRR/DLSSINT8/Streamline/MFG/SDL3 a config needs), pinned
  SHA-256 downloads with license files, Repair, log-folder opening and
  clipboard log copy (a full diagnostics-export bundle is still a gap,
  §3.4).

## 3. Gaps found (the actual work)

### 3.1 Intel CPU — detection and scheduling (Session 1, this PR)

**Gap**: the runtime sized every worker pool from
`std::thread::available_parallelism()` (the OS's logical count), with no
knowledge of Intel hybrid P/E topology, no per-generation dispatch, no
AVX-VNNI/AVX-512/AMX gating, and nothing CPU-shaped in the launcher or the
run log. On a 14650HX (8P+8E), a "logical/6" cap counts E-cores equally
with P-cores, and PSO compilation workers can land on E-cores under load.

**Closed here**:
- `larp-core` `cpu.rs`: one CPUID reader — vendor, brand, family/model →
  microarchitecture/generation (kernel `intel-family.h` table), AVX2 /
  AVX-VNNI / AVX-512 / AMX with XCR0 state, and the hybrid topology walk
  (leaf 7.0 `EDX[15]` Hybrid bit → leaf 0x1F Domain Type 1 `EAX[4:0]`
  thread shift, per-logical-processor x2APIC ID `EDX` → core name; leaf
  0x1A `EAX[31:24]` core kind 0x40 Core / 0x20 Atom), single pass, mask
  pinned and restored.
- `larp-core` `affinity.rs`: the process's mask and per-processor pinning
  (kernel32 on Windows, sched_getaffinity on Linux), OS refusal answered
  as a skip, never a failure.
- `vodka cpu` CLI command; a `cpu` line in every run's startup log
  (`run.rs`); launcher `Hardware` extended with `cpuBrand`, `hybrid`
  (P/E counts), `avx2` (the x86-64-v3 baseline gate), facts-bar CPU text
  and a warn dot when AVX2 is missing.

**Deliberately not done (needs hardware measurement first)**: changing the
worker-cap arithmetic in `pipeline/make.rs` (`in_world_worker_cap`,
`in_world_requested_cap`), `translate.rs`/`prepare.rs` (`worker_threads`),
`list/thin.rs`, `mips.rs`, `host.rs`. The existing caps encode validated
behaviour (MiniXS #501 etc.); re-deriving them from topology without
before/after numbers from VTune/Advisor on real 12th–14th gen + Core Ultra
parts would be tuning by guesswork. Session 2 does the measurement and then
lands P-aware caps, one call site at a time, behind the same env overrides
(`LARP_IN_WORLD_PIPELINE_WORKERS` precedent).

### 3.2 Intel oneAPI libraries (Session 3, design in Session 2)

**Gap**: none of oneTBB/oneMKL/IPP/oneDNN is linked. The translation and
pipeline pools are hand-rolled `thread::spawn` pools; compression is
`zlib-rs` (already AVX2-dispatched), BC unpack has a hand-written AVX2
path; audio is `opus-pure` (no SIMD dispatch).

**Plan**: benchmark-first. oneTBB is the only candidate with a plausible
win (work-stealing across the shader-scan/pipeline-compile pools on
heterogeneous cores); oneMKL/IPP have no hot CPU workload that is not
already GPU-resident. The Intel compiler (`icx/icpx`) evaluation for the
`larp-loader`/`larp-gpu` hot modules runs against the MSVC-built baseline
with VTune numbers. EULA/redistribution notes go in
`docs/intel-toolchain.md` when a library is actually adopted — nothing is
added speculatively.

### 3.3 RT ON anomalies (PortWatchVI: RTX 3070 28→17, RTX 3060 12GB 23→20)

**Finding from the audit**: RT ON is the title's own ray-traced lighting
path through the layer's DXR translation (`crates/larp-shader`
`rayquery.rs`: inline ray queries with `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES`
triangle fast path; BLAS builds in `crates/larp-gpu` `bvh`/`rt`), plus
`run.rs`'s BVH-builder hooks and the RR denoiser. The 3070's 40% collapse
against its RT OFF baseline is consistent with VRAM exhaustion +
pipeline-count growth (8 GB, ~10 GB RT ON demand per PortWatchVI) hitting
the driver's spill path, not a per-draw regression; the 3060 12GB drop is
small enough to be CPU frame-time. Both need captures (Nsight/PIX +
`docs/gpu-replay.md`) on the actual SKUs — Session 4, with the card-budget
(`--card-budget`) and stream-budget knobs already in place to reproduce.

### 3.4 NVIDIA feature surface — verification and hardening (Session 4–5)

The features exist; the acceptance criteria (real-hardware validation
across RTX 20–50, latency/pacing measurement, visual validation) cannot
be met from this sandbox. Sessions 4–5 therefore run the official
validation paths on hardware: NGX debug/validation layers on, Streamline's
own `sl.check` diagnostics, RenderDoc/PIX captures against the
visual-regression procedure (`docs/visual-regression.md`), Reflex latency
percentiles via PCL markers, and MFG pacing traces. One concrete gap to
close first: the launcher's generation options for unsupported GPUs
already disable with reasons — extend the same to the `vodka cpu`/run-log
surface so a support report contains CPU + GPU + driver + SDK versions in
one place (partly done this session: the `cpu` log line).

## 4. Session roadmap

| Session | Content | Exit criteria |
| --- | --- | --- |
| 1 (prior PR) | CPUID reader, hybrid topology, affinity module, `vodka cpu`, run-log CPU line, launcher CPU facts + AVX2 gate, this gap analysis | larp-core tests+clippy green; tsc+node tests green; Windows CI green on the PR |
| 2 (done) | Upstream v0.7.2 core absorbed by cherry-pick (promoted bindings, CardConstPool, RT correctness set, **DLSS 5 Neural Rendering in-tree, off by default**); this branch merged; AVX-VNNI XCR0 gate fix; NR hint made DLSS-only | sandbox verification battery green (9 crates check+clippy, 33+87 tests, launcher 84/84, rustfmt parse); Windows CI is the arbiter for larp-gpu/hle/apps |
| 3 | VTune/Advisor measurement plan executed on 12th–14th gen + Core Ultra; P/E-aware caps landed per call site with env overrides; `docs/cpu-tuning.md` with the numbers | before/after numbers per call site; no regression on non-hybrid parts |
| 4 | oneAPI evaluation: oneTBB pool comparison; icx/icpx build of hot crates vs MSVC baseline; adopt only what measurably wins; document EULA/redistribution | measured decisions recorded; adopted libraries wired through the downloader, not committed |
| 5 | RT ON anomalies: reproduce 3070/3060 collapses with captures; fix (budget/spill or per-draw); RR visual validation on 40/50-series | PortWatchVI RT ON/OFF deltas closed on those SKUs; capture evidence |
| 6 | Full acceptance pass: NGX/Streamline validation layers, Reflex latency percentiles, MFG pacing, visual regression across RTX 20/30/40/50; launcher diagnostics export (CPU + GPU + driver + SDK versions in one report) | every feature "done" per the acceptance criteria, with logs and captures |

## 5. Verification done in this session

- `cargo test --locked -p larp-core --lib`: **31 passed, 0 failed** (6 new
  cpu/affinity tests), Linux x86-64, rustc 1.98.1.
- `cargo clippy --locked -p larp-core --lib -- -D warnings`: clean.
- Real-CPU probe on this host (Xeon, family 6 model 0xAD Granite Rapids):
  vendor/brand/features read correctly, AVX-512+AMX true, hybrid None,
  logical 2 — the model table was extended from the kernel header
  accordingly.
- Launcher: `tsc --noEmit` clean; `node --test` **82 passed, 0 failed**.
- Windows-side compile of the touched crates is deferred to the PR's CI
  (this sandbox has no MSVC target); the touched app-side file (`run.rs`)
  uses only `larp_core::cpu::cpu()` reads, and `main.rs` adds one clap
  variant + one function.

What is *not* claimed: any performance number on hybrid parts (nothing
was re-tuned in this session), and any change to DLSS/FG/Reflex behaviour
(their code paths are untouched).

## 6. Session 2 verification addendum

This branch merged into the fork's line as PR #1 (`ee6781b`), with the
AVX-VNNI XCR0 gate fix (`bf78702`) on top. Sandbox verification on top of the
merged tree (Linux, rustc 1.98.1): `cargo check --tests` and
`cargo clippy -D warnings` clean on larp-core, -shader, -formats, -pe,
-pipeline, -deflate, -opus, -ultrawide, -tracy; larp-core lib tests
**33/33** (the six cpu/affinity tests included); launcher `node --test`
**84/84**; the duplicated CPUID walk in the launcher's `hardware.rs`
remains known duplication (functionally correct, tested; folding it onto
`larp-core` is deferred to avoid destabilising hardware detection in the
same session as the v0.7.2 absorption).
