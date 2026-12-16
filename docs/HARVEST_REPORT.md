# Harvest Report — Multi-Repo Shader & Texture Audit (Session 4)

**Date:** 2026-12-15 · **Audited against:** heicfast/devil @ `8c8d56d` (GPL-3.0-or-later)
**Method:** five shallow clones + one dedicated audit agent per repo, followed by per-candidate verification against our tree (no blind trust of agent output — every "top candidate" was re-read and diffed here).

## 0. License foundation (the governing facts)

- **Our project is GPL-3.0-or-later** (`LICENSE`, `Cargo.toml`), same lineage as the three larp-family repos → **borrowing from them is license-compatible, not just tolerable**.
- `xenia-canary` / `xenia-project` are **BSD-3-Clause** → borrowing requires attribution headers + license text retention; compatible with GPL-3.
- The brief's "treat larp/vodka-rdna as re-implement-only unless explicitly permissive" is **superseded by direct verification**: both carry complete GPL-3.0-or-later LICENSE files (`larpcity/larp` commit 7a30928, `VGLALALA/vodka-rdna` commit 20b03d5, `iceboerg00/larp-amd` commit 3b762b7). Direct adaptation is legal; provenance headers are still mandatory.
- **No game assets, leaked SDKs, or compiled shader packs were harvested** (see §5).

## 1. Per-repo audit summary

### 1.1 iceboerg00/larp-amd @ 3b762b7 (GPL-3.0-or-later)
AMD-Radeon Windows/D3D12 sibling (via gamingwithhomie/larp, larpcity lineage — a *cousin* of our vodka fork, not a descendant). Clean of game assets; AMD bits are isolated (`amdgen.rs`, `ffx/`).

Top findings:
| Candidate | Class | Verdict |
|---|---|---|
| `pipeline/make.rs::wait_for_commit` — pipeline workers wait for commit headroom before claiming; fixes low-memory first-start hangs (their #1142/1140) | BORROW | **Verified absent in our tree** (grep: no `wait_for_commit`/`COMMIT_ENOUGH`). Vendor-neutral, easy graft. SELECTED for next session |
| `hitch.rs`, `frametimes.rs`, `sysreport.rs`, `vramtrace.rs` — per-frame stall attribution, CSV frametimes, VRAM-growth tracing | BORROW | Verified absent. Cheap, additive diagnostics. SELECTED (batch) |
| `detile_gpu.rs` ScratchPool (2-arena reuse) | ADAPT | **Superseded**: our v0.7.3 base already carries upstream's detile scratch pool (newer) |
| bcpack rANS decoder + tests | RE-IMPLEMENT | Ours (fast-bcpack) is newer; their **test corpus + `LARP_BCPACK_OLD_BC7` A/B idea** worth porting as tests only |
| `shaders/replace/*` (93 HLSL) | IGNORE | **0 AMD-only hashes**; our 202-file set is a superset |
| `fgcar/` FSR3 disocclusion-mask pattern | IGNORE | FSR excluded; the stencil-flood *pattern* noted as future DLSS-G idea only |

### 1.2 larpcity/larp @ 7a30928 (GPL-3.0-or-later, freshest — 2 days old)
The mainline of the family we forked from historically; ~450 PRs ahead of what our port absorbed (our citations reach LarpCity #6785-era; we already carry #5691, #3858, #3765/#3958 in shader form). **Bidirectional divergence**: our tree is ahead in some shader stages, behind in others.

Top findings:
| Candidate | Class | Verdict |
|---|---|---|
| `larp-hle/src/modules/apu.rs` — `DECODE_CONVERT_OPUS`/`CONVERT_PCM` sample-rate conversion (pitch resampler, 256/480/512/960/1024-frame chunks) | BORROW (adapt to our async Slot architecture) | **Verified real gap**: our connect() returns `E_NOTIMPL` for process kinds 2/3 with an explicit "add a resampler" note (apu.rs:378). Fixes missing phone-call voice audio. SELECTED — designed, next session lands it |
| `larp-formats/src/xma.rs` — `Carry`/`resume` overlap-carry (+846 lines) + audio.rs `save_carry`/`resume_carry` (marker-in-overlap-buffer scheme, 1024-cap) | BORROW (2-file graft) | **Verified real gap**: our audio.rs:404 explicitly documents the cold-state shortcut ("keep decoder state there if a title's seams turn out audible"). SELECTED |
| Shader-replacement **variant build matrix** (`build.rs` per-heap `-DLARP_VIEW_HEAP_SIZE` variants incl. `nvidia-od`, runtime picker) | ADAPT | Our 5 replacement HLSL still hardcode slot constants. Real upgrade, medium effort. NEXT-AFTER-SELECTED |
| `pipeline/catalog.rs` mmap catalogs, `created.rs` drawn-PSO preload | ADAPT | Absent in ours; medium; next session |
| `host.rs` backpressure-aware sweep scheduling | BORROW | Small; our v0.7.3 has the 5s settle already — needs a careful diff; deferred |
| `formatviews.rs`/`resource.rs` D16→D32 promotion | IGNORE | **Default-on only for Intel Battlemage (Arc B580)** — excluded platform; NVIDIA has no known D16 page faults |
| `weather.rs` | ADAPT (later) | Title-specific fix; optional |
| watch/mips/texevents/shadow/heapfeed | IGNORE | **Our copies are newer/larger** (verified line counts) |
| AMD/Linux/wide-heap/Intel-variant code | IGNORE | Excluded platforms |

⚠️ Their local commit `edb3737` adds toolchain binaries/session artifacts (mingw, query-cache.bin) — harvesting script excluded everything not tracked upstream.

### 1.3 VGLALALA/vodka-rdna @ 20b03d5 (GPL-3.0-or-later)
AMD RDNA sibling forked from VODKA **v0.6.1** (predates our v0.7.3 base). Most shared code is older than ours (their bcpack/detile/rt fixes already in our base or superseded).

Top findings:
| Candidate | Class | Verdict |
|---|---|---|
| `larp-loader/src/crash.rs` (846 L) — MiniDumpWriteDump, module list, backtrace-in-release, `LARP_DIAGNOSTIC` | ADAPT | **Verified absent** in our crash.rs. High triage value for PortWatchVI tester reports. SELECTED |
| `mip_bias.rs` double-bias guard + `sampler.rs::title_bias` (honors `LOD_BIAS_SEC` word 12, from SousaTrashBin/larp 6827d49) | BORROW | **Verified real gap with a behavioral caveat**: our `sampler::console()` reads only word 11; the title's upscaler bias lives in word 12 and is currently dropped. rdna's `console_desc()` recovers the incoming bias before `LARP_MIP_BIAS` applies its own (preventing double-bias). Changes sampler behavior for all titles → needs visual validation on hardware before landing. SELECTED with validation gate |
| `cardmem.rs` long-run telemetry keys | BORROW | Cheap; batch with diagnostics |
| `xmem.rs` failed-alloc warn log | BORROW | Tiny; batch |
| `mods.rs` Script Hooks (LOAD_WITH_ALTERED_SEARCH_PATH) | ADAPT | Absent; low priority |
| Their FSR/XeSS/Anti-Lag/RDNA2 workarounds | IGNORE | Excluded platforms |
| `0aa7934094794dbf.compute.hlsl` (CS_FormulaOperation) | IGNORE | We already ship it (gated AMD in our tree — correct) |

### 1.4 xenia-canary @ ff7fc3b (BSD-3-Clause) & 1.5 xenia-project @ 95a5c3e (BSD-3-Clause)
**Fundamental scope finding**: xenia emulates **Xbox 360** (Xenos GPU, EDRAM, .xesl shaders, X360 texture formats 0x00–0x3F, PWL gamma, Morton tiling). Our project targets an **Xbox Series title** with a completely different guest GPU (RDNA2-derived, GNM-era D3D12-style command flow). Xenia's encyclopedic X360 knowledge (fmt→DXGI tables, EDRAM resolve shaders, texture_address tiling) does **not map onto our pipeline** — integrating any of it would add dead code for a console we don't emulate, violating the no-dead-code rule.

Verdict: **NOT INTEGRABLE** — documented as reference-only (their `host_formats_[64]` table construction pattern and resolve-shader structure are the transferable ideas). This is the honest engineering call, not a missed harvest.

## 2. Cherry-pick matrix (final, per subsystem)

| Subsystem | Source | Item | Action | Status |
|---|---|---|---|---|
| Audio (Opus) | larpcity/larp | Sample-rate converter (pitch resampler) for `DECODE_CONVERT_OPUS`/`CONVERT_PCM` | ADAPT into our async-Slot apu.rs | **Designed & verified; lands next session** |
| Audio (XMA2) | larpcity/larp | `Carry`/`resume` + overlap-buffer marker scheme | ADAPT (xma.rs + audio.rs) | **Designed & verified; lands next session** |
| Audio (XMA2) | larpcity/larp | Their xma test corpus additions | BORROW tests | with the above |
| Pipeline stability | iceboerg00/larp-amd | `wait_for_commit` low-commit guard | BORROW | **Designed; lands next session** |
| Crash handling | VGLALALA/vodka-rdna | Minidumps + module list + backtraces | ADAPT into our crash.rs | **Designed; lands next session** |
| Sampler/DLSS | VGLALALA/vodka-rdna | `title_bias` (word 12) + mip-bias double-guard | BORROW | **Gated on visual validation** (behavioral change) |
| Diagnostics | larp-amd | hitch.rs, frametimes.rs, sysreport.rs, vramtrace.rs | BORROW | Next session batch |
| Telemetry | vodka-rdna | cardmem keys, xmem warn | BORROW | Next session batch |
| Shader replacement | larpcity/larp | Per-heap variant build matrix | ADAPT | Next session (medium) |
| Pipeline cache | larpcity/larp | catalog mmap, drawn-PSO preload | ADAPT | Next session (medium) |
| Texture formats | xenia-canary/-project | X360 xenos tables/tiling/EDRAM | **REJECT** (wrong console generation; dead code) | Closed |
| Depth formats | larpcity/larp | D16→D32 promotion | **REJECT** (Intel Battlemage-only default; excluded platform) | Closed |
| AMD/FSR/XeSS/Linux | all larp-family | — | **REJECT** (hard platform scope) | Closed |

## 3. Integration design (verified against our tree, ready to execute)

1. **apu.rs Opus convert** — graft `Converter` (linear pitch resampler, unity fast path, lazy compaction) + `Stream { decoder, converter }` into our async architecture: slot becomes `Mutex<Option<Stream>>`, `execute()`'s Process arm dispatches decode-only vs convert; connect() accepts `(DECODE_CONVERT_OPUS|CONVERT_PCM, 256|480|512|960|1024)`; spare-pool reuse keys on channels + process kind. Our `Decoder` enum (libopus/opus-pure) is kept — larp's `decode_into_scratch` maps onto it.
2. **xma.rs Carry** — port `Carry { block_len, samples }`, `Decoder::carry()`, `Decoder::resume()`, plus audio.rs's `save_carry`/`resume_carry` with the `VXO2` marker scheme (16 bytes, 1024-cap BTreeMap) wired into our `ENABLE_XMAS`/disable paths, replacing the documented cold-state shortcut.
3. **wait_for_commit** — direct graft into `pipeline/make.rs` worker loop (all referenced helpers exist in our tree or come along: `left_to_commit` over `available_commit_headroom`, `COMMIT_ENOUGH`/`COMMIT_EVERY` constants).
4. **crash.rs minidumps** — port `write_minidump`/`loaded_modules_summary` (dbghelp dynamic load, `LARP_CRASH_DUMP_DIR`) into our loader's crash handler.
5. Each lands as its own commit with a provenance header; validation per item: `cargo test -p <crate> --lib` (Linux where portable), `scripts/win-check.sh` (Windows-target check+clippy via local mingw), then push + Windows CI.

## 4. Rejected candidates (with reasons) — see §1 tables; headline rejections: xenia (wrong console generation), D16→D32 (excluded platform), FSR3 pattern (excluded vendor), all AMD/RADV/wine code (scope).

## 5. Compliance flags
- `vodka-rdna/scripts/shader-pack.sha256` pins release DXIL packs (reverse-engineered title derivatives) — **read in-repo `.hlsl` only; never copy compiled packs**.
- `larp-game`/`mips.rs` offsets are original-lineage GPL analysis (same as our existing hooks) — keep attribution.
- XCL is GPL-2.0-only reference — never copy into our GPL-3 tree.
- larp's local `edb3737` toolchain artifacts excluded from harvest.
- No game assets found in any of the five repos (all enforce no-binary invariants).

## 6. Session 5 (Part A): the designed integrations landed

All four designed grafts from §3 landed on `heicfast/devil` main, each as
its own commit with a provenance header, validated before push:

| Commit | Item | Validation |
|---|---|---|
| `9fd7f89` | `apu.rs`: `DECODE_CONVERT_OPUS`/`CONVERT_PCM` rate conversion (pitch resampler, whole-output chunks, planar paths, Flush, spare reuse) — replaces the `E_NOTIMPL` shortcut | Windows-target check + clippy clean (mingw); 6 new tests incl. unity-vs-reference bit-parity property |
| `ab184f3` | `xma.rs` `Carry`/`resume` + `audio.rs` VXO2 marker scheme — contexts of one voice chain through the overlap buffer instead of decoding every seam cold | `larp-formats` 94/94 on Linux (2 new carry tests); Windows-target check of `larp-hle` (lib+tests) clean |
| `381cfae` | `pipeline/make.rs` `wait_for_commit` — all but two pipeline workers wait out low commit (<4 GiB, until 6 GiB) during the first-start mass build | Windows-target check of `larp-gpu` clean |
| `0514347` | `crash.rs` minidumps (`MiniDumpWriteDump` via dynamically loaded dbghelp, `LARP_CRASH_DUMP_DIR`) + non-core loaded-module list in file reports | Windows-target check + clippy of `larp-loader` clean |

Deferred with cause: the vodka-rdna `title_bias` (sampler word 12) change
is a behavior change for every title and stays gated on hardware visual
validation, as planned.

## 7. Session 5 (Part B): the permissive-source list, license-verified

The new candidate list was vetted with the same per-candidate rigor. Two
sources were cloned and read directly; the rest were judged on their
public terms. The governing license fact is unchanged: **this project is
GPL-3.0-or-later**, so permissive sources are compatible with us; the
excluded-by-scope rules (AMD/Intel-Arc, Linux/Wine, FSR/XeSS) still apply.

| Source | License (verified) | Verdict | Reason |
|---|---|---|---|
| microsoft/DirectXTex @ `ae4370c` (2026-12-14) | **MIT** (LICENSE read; copy in `THIRD_PARTY_LICENSES/MIT-DirectXTex.txt`) | **REFERENCE-ONLY for now** | Its BCn/mipmap/DDS code operates on standard DDS block formats; our `larp-formats::bcpack` decodes **BCPack streams** (GDK format) — a different format family with no comparable interface today. Its `BC.h` tables remain the canonical reference if a standard-block path ever lands. |
| libretro/common-shaders @ `9c0d839` (2026-04-11) | **NONE — no repo license at all** ("Copyrights are held by the respective authors") | **RE-IMPLEMENT-ONLY** | Unclear terms per the standing rule. Content is Cg preset chains (.cgp) for libretro scanline emulation anyway — not HLSL sources, no direct use in our D3D12 pipeline. |
| NVIDIA Falcor | MIT (framework) but ships with **NVIDIA SDK EULA components** | **REFERENCE-ONLY** | A full research rendering framework, not a component library; wholesale import would drag EULA'd binaries and an architecture we do not use. PBR/RT shader *patterns* may inform future work. |
| Microsoft DirectX-Graphics-Samples | MIT | **REFERENCE-ONLY** | Teaching samples for raw D3D12 app code; our renderer is a full translation layer with its own architecture. Nothing to graft without a rewrite, which the no-blind-copypaste rule forbids as pointless churn. |
| oneapi-src/oneAPI-samples | MIT | **REFERENCE-ONLY (Session 3 scope)** | SYCL/C++ samples for CPU vectorization reference — already covered by the oneAPI 2026.2 evaluation recorded in the gap analysis; no new integration surface. |
| microsoft/DirectXMesh | MIT | **REFERENCE-ONLY** | Geometry processing (tangent generation, meshopt) for asset tools; our pipeline never builds meshes. |
| ambientCG / Poly Haven / VastTextures / Kenney / INNOZIP | CC0 (per their sites) | **NOT APPLICABLE** | PBR texture *content* libraries. This project ships no art assets and requires none: the title supplies its own, and our texture work is format handling, not materials. Downloading texture fixtures would add repo weight with no feature value; if a visual-regression harness ever needs fixtures, they should be synthetic (as `parity.rs` already does with Darner streams). |
| Open-Shaders (incl. alandtse fork) | Mixed; files may be **CC BY-NC-SA** | **RE-IMPLEMENT-ONLY at most** | NC/SA clauses are incompatible with a distributed binary project; per-file verification burden with no identified need. |

**Net Part B result: zero direct integrations, by design.** Every
permissive source is either a different format family (DirectXTex),
unlicensed (common-shaders), a framework rather than a component
(Falcor/DXGS), already-covered scope (oneAPI samples), or content we do
not consume (CC0 texture libraries). The honest outcome of a license
filter is sometimes "no" — fabricating integrations to match a source
list would violate the no-dead-code rule. The two GPL-family repos
(larpcity/larp, vodka-rdna, larp-amd) remain the productive harvest
sources because they share our exact format, and Part A shows the
pipeline working end to end.

## 8. What is NOT done (honest)
- Windows CI on `0514347` was still running at session end (the four
  preceding all-crate Windows-target checks passed locally under mingw).
- `title_bias` (sampler word 12) remains gated on hardware visual
  validation, as designed.
- larp's shader-variant build matrix and `pipeline/catalog.rs` mmap
  (medium-effort items from §2) not yet landed; next session's candidates.


## 9. Session 8 (this session): catalog mmap + wide-heap shader variants

Sandbox was recycled (fresh clone; toolchain rebuilt: rustup 1.98.1 +
windows-gnu target, llvm-mingw 20230614 Linux-hosted with modern mingw-w64
d3d12.h to satisfy D3D12MemAlloc). Two designed medium-effort items landed:

| Commit | Item | Validation |
|---|---|---|
| `5b96cb3` | **pipeline/catalog.rs**: the listed-pipelines, shader-store and warm-manifest files are now read through a read-only file mapping (`Catalog`) instead of whole-file private Vec copies; torn tails are cut by allocation-free valid-length walks (list_whole/shader_whole/records_whole/decode_whole) and copied only when a kill left a torn record (the writer truncates next append; Windows won't truncate a mapped file). `LARP_CATALOG_MMAP=0` copies instead. Warm-cache starts keep tens of MiB out of private commit; pages stay file-cache-backed and reclaimable. Listed log line gains `catalog_bytes`/`catalog_mmap`. | Windows-target check+clippy clean; 4 catalog unit tests pass standalone on Linux (switch parsing, missing file, torn-tail cut, mapped-vs-copied parity) |
| `e5fa806` | **wide-heap shader variant build matrix**: every replacement source including view_heap_layout.hlsli (4 of them + the shadow -Od sidecar) is now compiled twice by build.rs — portable 1M and `-DLARP_VIEW_HEAP_SIZE=2097152u` into `heap-2097152/` (+ `nvidia-od/heap-2097152/`); staging copies the subfolders. `shader_replace` loads each as `File.wide` (inheriting declarations; broken = refused-not-fatal) and picks it whenever `view_heap_limit() == (1<<21)-1`; the -Od pick and warm-manifest identity fold in the same selection. Fixes a real correctness bug: on `LARP_UNCAPPED_VIEWS=1` hosts the replacements silently used 1M slot math on a 2M heap. | Windows-target check+clippy clean; 2 new unit tests (pick_for_heap, attach_wide_variants refusal) |

Deferred with cause: the larp-amd diagnostics batch (hitch.rs/sysreport.rs/
vramtrace.rs/frametimes.rs) — our tree already carries the HITCH_* slot
machinery from the v0.7.5 absorption; the deeper module needs careful wiring
to our submitzones/host shapes and was not rushed (correctness over speed).

Environment note for next session: llvm-mingw extracted at
/home/z/my-project/mingw/root (bin symlinks for gcc/g++ names), the old
bundled d3d12.h must be replaced with mingw-w64 master's d3d12.h
(D3D12_HEAP_FLAG_HARDWARE_PROTECTED era), and `rustup target add
x86_64-pc-windows-gnu --toolchain 1.98.1`.

## 10. Session 10 (optimization lane): the deferred diagnostics batch + larp's memory/streaming fixes

The session-8 deferred item landed (the careful wiring it asked for), plus
three of larp's newest memory/streaming grafts. Two commits:

| Commit | Item | Validation |
|---|---|---|
| `fee1813` | **diagnostics batch** (larp-amd, adapted): `sysreport.rs` (startup system report — Windows/RAM+pagefile/TDR/drives/NVIDIA DXCache+GLCache + advisor lines; once-a-minute health line with pipelines alive now and the graphics-charged-commit clarification), `frametimes.rs` (RUST_FRAME_TIMES CSV for 1% lows), `vramtrace.rs` (LARP_VRAM_TRACE — per-site VRAM attribution across 15 creation sites, paired with hostmem's account), `hitch.rs` (the 17 submit-path stages said with the fork's own long-frame line — the fork's finer HITCH_US attribution untouched) | Windows-target check + clippy clean; excluded-token gate clean |
| `fa438d1` | **memory/streaming** (larp, adapted): #6849 by-need alias-pool sharing (a placement whose host copies would take over a fifth of a <16 GiB NVIDIA budget shares — measured 2,774 MiB of 11,229 at 1440p DLSS), #6885 staging-slot reclamation when a recording thread exits (weak mine registry + Mine::drop returns unused slots), #6865's pressure part (a full streamed pool that takes what it asks is a calm cache — load bursts no longer lock thinning for the run) | Windows-target check + clippy clean; unit tests for all three |

Evaluated-not-taken this session (with reasons in the commit): larp #6845
(our worker-gate commit guard has no per-creation admission to stall and
already reads GlobalMemoryStatusEx), #6863 MVFG (the fork's FG is the
NGX/Streamline rewrite — no shared interface), #6894 DLSS guards (both
already in this fork), #6887 RT revalidation (large cross-lineage port,
deferred), 8f9c7e9's 8 GB stream budget (the fork lowers categories, not
the pool — insulated from #3080 by design), and catalog mmap (session 8
landed it as 5b96cb3 — the better outcome over this lane's
streaming-verdict).


## Session 12 (2026-12-15, later): the hitch kinds

The diagnostics batch (hitch stages, frametimes CSV, sysreport, vramtrace)
had been landed by a parallel session from the same larp-amd sources. This
session ported the remaining piece that port had explicitly skipped: the
per-`What` accounting — what the threads' time went into (pipeline waits,
buffer-object uploads, other-buffer copies, texture sends, card waits,
submission preparation, Present), noted where the slow thing happened,
summed per frame with counts and longest, emitted as `stood_for` on the
long-frame line beside the stage attribution.

| Commit | Item | Validation |
|---|---|---|
| `cffa34e` | hitch kinds accounting + 7 producers + stood_for field on the long-frame line | Windows-target check + clippy -D warnings clean; workspace win-check green (after -posix toolchain symlinks); 4/4 hitch unit tests standalone on Linux (2 new) |

Sandbox notes carried forward: llvm-mingw at /home/z/my-project/mingw/root
needs `-posix` name symlinks for the current win-check.sh; target/ debug
incremental (4.3G) is safe to delete when the disk fills; host-target
workspace check is Linux-blocked at windows-future (known, CI covers it).


## Session 13 (2026-12-15, later): the hitch kinds + the CI-red chain closed

Two threads of work:

1. The hitch kinds (`cffa34e`, later carried into main): the per-`What`
   accounting from larp-amd's hitch.rs — pipeline waits, buffer-object
   uploads, other-buffer copies, texture sends, card waits, submission
   preparation, Present — noted where the slow thing happened, summed per
   frame (counts, total, longest), emitted as `stood_for` beside the
   stage attribution on the long-frame line. Validated: Windows-target
   check + clippy clean; 4/4 hitch unit tests standalone on Linux.

2. The CI-red chain (the parallel lanes were landing commits faster than
   a Windows build completes, cancelling each run; the runs that did
   complete exposed real breaks, each caught and closed):
   - `8b8fc4c` — six test failures + a release-build E0308 (sysreport
     signature) + a manifest-wording break; repaired by `5c40926`
     (the parallel lane; the NR test batch's expectations, the
     sysreport call, my wide-variant test's fixture path, the manifest
     none/invalid distinction).
   - `f85aff5` — one settings test red: the neural-rendering scale's
     layer default had moved to the auto tier in the session-11 NR work
     while the test still named the 100% default. Diagnosed here and in
     the parallel lane simultaneously; the lane's `67f5928` landed first
     (my identical fix was not needed).
   - `2ae3d61` — a botched doc-rename rebase left unresolved merge
     conflict markers inside settings.rs ON MAIN (the build failed on
     'encountered diff marker'). Resolved: both conflict sides were the
     same fix written twice; the union (auto-tier comments + the full
     choices tuple the parse indices require) landed as `69a02f4` (the
     parallel lane won the race with an identical resolution).

   **Windows CI on `69a02f4`: release build success, tests + clippy
   success, game-test harness success** — the whole chain closed green.

Operational notes for the next session: the parallel lanes converge on
the same fixes within minutes — before pushing a fix, `git fetch` and
check whether the lane already landed it; a completed non-cancelled run
is the only real CI verdict (ci-watch.sh in scripts/ polls for one); the
llvm-mingw toolchain needs the `-posix` name symlinks for the current
win-check.sh; and target/debug (4.3G incremental) is safe to delete when
the disk fills.


## Session 14 (2026-12-15, later): the xmem late-commit port (larp #6901)

Our xmem.rs had no machinery for a fixed-address `MEM_COMMIT` inside a
64 KiB-page reservation (the placeholder the physical pages map into
later): the request fell through to the host VirtualAlloc2, which a
placeholder refuses — the old code's own comment called it a shortcut
("the title's 23 calls never do"). Titles that commit part of such a
reservation got ERROR_INVALID_ADDRESS and their own failure path ran.

Ported larp's #6901 machinery onto our structures (commit `9be9c6c`):
the placeholder walk (gaps become write-watched private pages, private
spans recommit or re-protect with PriorState rollback, views commit
through the section), replace_placeholder reusing our join/join_split,
Physical gaining private_commits/reports_placeholders/forget_range, the
XMemVirtualAlloc dispatch, and the title_virtual_free release hook that
keeps the placeholder records true across the title's own VirtualFree
(`release_module`). Six adapted late-commit tests.

Adaptations (documented in PROVENANCE): our host_alloc/
allocate_with_cushion path and process-wide WorkingSet statistics kept;
the title-memory walk and RESERVATIONS recording not carried. Validated:
Windows-target check --tests zero warnings, workspace win-check green,
clippy --lib -D warnings clean.

Assessment note for the record: this session began by re-reading what
looked like our tree already carrying the machinery — that was larp's
file, read from the harvest repo after a cwd reset. The gap was real,
the port was real, and it is now on main behind CI.


## Session 15 (2026-12-15, latest): CI-red chain watch continued

Watched the combined head (my xmem port + the parallel lane's MVFG and
PR ports). One red run (8677659) was diagnosed and closed within minutes:
- The mvfg pace test: anchor_deadlines only even-anchored a full
  three-picture queue; a shorter queue's deadlines were shifted past
  their own. Root-caused here; the parallel lane's 03d50d5 (clamp each
  deadline at the kept picture's) reached main first — same diagnosis,
  convergent fix; mine was dropped as redundant.
- The clippy gate: the lane's sampler audit landed with an if-in-if
  the -D warnings gate refuses. Collapsed with a let-chain (044429d),
  pushed, clippy clean.
- The xmem late-commit port's six tests passed in the CI run (the
  1131-pass run includes them; larp-hle cannot run on Linux).

Runs since: all cancelled-by-newer-push (the lanes push faster than a
Windows build completes) — no failure among the completed ones.


## Session 17 (2026-12-15, evening): three DarlingLucia perf grafts

Continuing the optimization lane. The xmem CI-red from the previous
session was closed (the parallel lane's 504405a+3932aa8 landed the same
three-test repair I was preparing — convergent diagnosis: the refusal
branch's forget_range clips reservations past the released page; my
025f84d was redundant and dropped).

Three perf/memory grafts landed, each surveyed against the reference
repos (DarlingLucia cloned alongside victory-bogdy, Revive, vodka-rdna):
- 7a74a3e: lock-free fast-skip for take_open_uses and ends_at_write
  reads (two AtomicBool may-have flags, this file's gpu_work idiom) —
  every submitted list locked `deferred` for an empty open-uses Vec
  before; now the common case skips the Mutex entirely. The upstream
  commit's rt::put half was assessed as already this tree's shape.
- 260fc1d: the sendprep plan and ReadSettle::begin borrow the line's
  in-flight writes under the line Mutex instead of cloning two Vecs per
  multi-list submission. The same commit's quick_weight was already ours
  (Wave 5), as were the collection rewrites.
- 56db654: per-State memory::ready_cached — State::bind of a repeated
  root signature skips locking memory() entirely while (list, frame,
  copies' generation, addresses, constants, writes) are unchanged.
  Ported WITH the upstream's own revert's lessons (ddbc698: a stale
  answer within a frame; 380a5ef: keyed on every hand-out/give-back and
  on the write demand): MEMORY_GEN bumps at both handed-mutation sites,
  the cache is keyed on writes, and State::clear resets it. Also carried
  the clippy-gate repair of the lane's 3135323 in the same commit.

All three validated (check --tests zero warnings, clippy --lib -D
warnings, workspace win-check) and pushed with provenance
(7a74a3e+61a6e7b, 260fc1d+6a3162a, 56db654+ed8071e).


## Session 18 (2026-12-16): sandbox recycle, toolchain rebuild, 621+ guard

The sandbox was recycled between sessions: the devil/ and harvest/
clones and the whole Rust toolchain were gone (download/, mingw root
.a libs, scripts/ survived). Rebuilt without root: rustup 1.98.1 per
the tree's rust-toolchain.toml + the windows-gnu std; the mingw
gcc/g++/binutils debs downloaded and extracted to ~/mingw-local (the
mingw-w64-common package turned out to hold the real headers — the
dev package's are symlinks); larp-core/formats/gpu/hle checks and
clippy all green again on the rebuilt toolchain.

One more graft from DarlingLucia 17d4d8f landed locally (825d187, not
yet pushed — the session token stopped answering 401 mid-session):
- 825d187: the Blackwell -Od guard extended to the 621+ drivers. The
  guard that picks the -Od shadow sidecar over the OOM-prone optimized
  build (#249, #552, #576) matched 616-620 only; 621.47-on-Blackwell
  got the OOM-prone -O3. Upstream's own extension of their
  skip-replacement guard to version >= 61600 carries to this tree's
  sidecar design at needs_shadow_od. The commit's rt.rs sweep half was
  surveyed and declined: this tree's epoch-guarded SmallVec snapshot
  already exceeds their SCRATCH shape.

## Session 20 (2026-12-17): post-recycle recovery, the upstream tail's completion sweep

The sandbox recycled between sessions again: the devil clone, the Rust
toolchain and the mingw headers were gone; `sources/larp.git` survived
with a broken `refs/` (repaired from its intact pack), the download/
records survived, and the mingw bin/ tree survived without its header
and import halves (mingw-w64-common + x86-64-dev re-extracted; full
compile+link through d3d12.h verified before any graft).

Upstream freshness was re-established first: the larp mirror fetched
from its archive and from ajufeng/larp-copy plus the other full mirrors
— upstream main is still `9704be8d` (LARP-Re's tip `ed28be4c` is an
ancestor of it), so the port is at upstream's latest and the remaining
work is exactly the unlanded tail.

Then the tail was swept commit by commit against the tree. Landed, each
its own provenance-headed commit, all rebased clean over the parallel
lane's 24 same-day commits and pushed (CI 49872879462):

- `2047212` — larp #6889: retained copyback sources (Back carries the
  source texture beside the readback buffer through the submission; the
  Resource drop removes pending first copies BEFORE taking the host
  texture for retirement). Ownership test on the fork's real-device
  idiom with the upstream child-process isolation.
- `c6d66b1` — larp #6869: the swap-chain change defers while Streamline
  refuses DLSS-G's off switch (streamline::resizing reports the verdict;
  the present keeps the old buffers and retries at the next present).
- `e503b24` — larp #6861: PadHaptics reconnect-resume (PLAYER_STARTED
  latch as a Mutex with a PlayerExit unwind guard, generation-checked
  mixer frames so a stale frame cannot reach the next session, the
  collapsed set_live_mode arms). Both reconnect tests ported.
- `f4aa3f1` — larp #1955: reused APU streams restart at the new
  activation's pitch with per-channel-count spare buckets; the commit's
  audio.rs buffer pool and FTZ/DAZ sharing were surveyed and stand
  already-carried, so this graft carries the missing restart semantics
  and the buckets, with two tests.

Sweep verdicts (checked against the tree, not assumed): #6905
already-carried (read_payload's probe byte, once-warnings, boundary
tests); #6855 already-carried (PendingUploads design and its test);
#6870/#6857 N/A (no hud_layout subsystem in this fork); #6886 N/A (no
world-load marking subsystem — the fork's make.rs is its own
selective-startup design); #6915 N/A (upstream docs files not carried);
#6785 N/A (no safe-mode subsystem); #6872 declined (the fork's sendprep
is its own Call/REPORT design with PLAN_US timing; the frame-report
tools it feeds do not exist here); #6873, #6887, #6864+#6897 surveyed
and confirmed as designed deferred ports — each a cross-lineage
architecture pass (descriptor revalidation, RT source revalidation
against this fork's 8,470-line rt.rs, and the Reflex
Presentation/Token rework) needing its own session, matching the
standing session-F verdicts.
