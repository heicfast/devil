# PROVENANCE — Third-Party Derived Work

Every file adapted from another repository carries an in-file provenance
header of this form:

```
// Adapted from <repo> @ <commit> (<license>), <short what-changed>.
// Upstream: https://github.com/<org>/<repo>
```

## Audited upstreams (Session 4, 2026-12-15)

| Upstream | Commit pinned | License | Use |
|---|---|---|---|
| github.com/iceboerg00/larp-amd | `3b762b79156dc5cef91aef785ef18b902bef998b` (2026-12-13) | GPL-3.0-or-later | Same lineage as this project; planned: `pipeline/make.rs::wait_for_commit`, `hitch.rs`, `frametimes.rs`, `sysreport.rs`, `vramtrace.rs`, bcpack test corpus |
| github.com/larpcity/larp | `7a30928fcf80f3859397f3859732f37f228fcd21` (2026-12-15) | GPL-3.0-or-later | Same lineage; planned: `apu.rs` Opus rate-convert (`Converter`), `xma.rs` `Carry`/`resume` + `audio.rs` carry marker scheme, shader variant build matrix, `pipeline/catalog.rs` |
| github.com/VGLALALA/vodka-rdna | `20b03d55a2f4e34706585714f9836d8be279c4a4` (2026-12-14) | GPL-3.0-or-later | VODKA v0.6.1 sibling; planned: `larp-loader/src/crash.rs` minidumps/module list, `sampler.rs::title_bias` (from SousaTrashBin/larp 6827d49) + `mip_bias.rs` guard, `cardmem.rs` telemetry keys, `xmem.rs` warn log |
| github.com/xenia-canary/xenia-canary | `ff7fc3b382b48da56b06a448fcbfdfa4f0dfc7af` (2026-12-13) | BSD-3-Clause | **Reference only — not integrated** (Xbox 360 / Xenos; wrong console generation for this project) |
| github.com/xenia-project/xenia | `95a5c3ee250f80c3b9d139658649d9ffb6db3eec` (2026-02-18) | BSD-3-Clause | **Reference only — not integrated** (same reason) |
| github.com/microsoft/DirectXTex | `ae4370c788f4cd52b347eba30912ab255cfc90ec` (2026-12-14) | MIT | **Reference only — not integrated** (its code works on standard DDS block formats; our `bcpack` decodes BCPack streams — different format family, no comparable interface). `BC.h` is the canonical reference should a standard-block path ever land. License kept: `THIRD_PARTY_LICENSES/MIT-DirectXTex.txt` |
| github.com/libretro/common-shaders | `9c0d839a19651dffc9898da7673574a20fb39415` (2026-04-11) | **none — no repository license** | **Re-implement-only** ("Copyrights are held by the respective authors"); nothing copied, nothing will be |

## Integrated files (Session 5, commits on main)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `9fd7f89` | `crates/larp-hle/src/modules/apu.rs` | larpcity/larp @ `7a30928f` | GPL-3.0-or-later | Rate-conversion processing kinds: `Converter` (linear pitch resampler, unity fast path, lazy compaction), `Stream::convert` whole-output logic, connect-time chunk validation, `RESET_DECODER` option; reworked onto this port's asynchronous Slot/worker architecture and `Decoder` enum |
| `ab184f3` | `crates/larp-formats/src/xma.rs`, `crates/larp-hle/src/modules/audio.rs` | larpcity/larp @ `7a30928f` | GPL-3.0-or-later | `Carry` + `Decoder::carry`/`resume`; `save_carry`/`resume_carry` with the VXO2 marker scheme; `HeapSlice` rebuilt on this port's heap; wired into `enable()` and the out-of-input path |
| `381cfae` | `crates/larp-gpu/src/pipeline/make.rs` | iceboerg00/larp-amd @ `3b762b7` (spelling vodka's `5120b1b`) | GPL-3.0-or-later | `wait_for_commit` low-commit guard: workers past the first two wait under 4 GiB commit headroom until 6 GiB, checked every 16th pipeline |
| `0514347` | `crates/larp-loader/src/crash.rs` | VGLALALA/vodka-rdna @ `20b03d5` | GPL-3.0-or-later | `write_minidump` (dbghelp `MiniDumpWriteDump`, dynamically loaded) + `loaded_modules_summary` (non-core module list) into file reports |

If any BSD-3 material (xenia) is ever adapted, its file header must retain:
`Copyright (c) 2015, Ben Vanik. All rights reserved.` plus the full
3-clause notice from `THIRD_PARTY_LICENSES/BSD-3-Clause-xenia.txt`.

## Rules applied
- No game assets, compiled shader packs (DXIL/CSO), or reverse-engineered
  title binaries were taken from any source — in-tree GPL `.hlsl` text only.
- XCL (GPL-2.0-only) is reference-only; never copy into this GPL-3 tree.
- All three larp-family repos verified to carry complete GPL-3.0-or-later
  LICENSE files before classification; direct adaptation is license-compliant.
- AMD/RADV, Linux/Wine/Proton, FSR/XeSS and Intel-Battlemage-specific code is
  excluded by the project's hard platform scope (see docs/HARVEST_REPORT.md §2).

## Status
- [x] Upstream commits pinned (above)
- [x] License texts collected in `THIRD_PARTY_LICENSES/`
- [x] Integration commits landed on main: `9fd7f89` (apu rate conversion),
      `ab184f3` (xma carry), `381cfae` (wait_for_commit), `0514347`
      (crash minidumps) — provenance recorded above and in each commit
- [ ] `title_bias` (sampler word 12, vodka-rdna via SousaTrashBin/larp
      `6827d49`) + `mip_bias.rs` guard: designed, gated on hardware visual
      validation
- [ ] Next candidates from §2 of the harvest report: shader-variant build
      matrix, `pipeline/catalog.rs` mmap, diagnostics batch
      (`hitch.rs`, `frametimes.rs`, `sysreport.rs`, `vramtrace.rs`,
      cardmem keys, xmem warn log)

## Session 6 — 2026-12-15: upstream PR merges (skuza-oss/vodka, GPL-3.0)

Fork commits -> upstream source. All upstream code is GPL-3.0 from
skuza-oss/vodka, the same license family as this fork; no new third-party
files were introduced, so THIRD_PARTY_LICENSES/ is unchanged this session.

| Fork commit | Source | Mode |
|---|---|---|
| 6c8f55f | vodka#1020 (c4e5b96, Blurzz) | cherry-pick -x, tests conflict both-sides |
| e8af013 | vodka#1324 (c3cd9e6, borxR) | tests-only split; fix already in v0.7.3 base |
| 16f97dd | vodka#1065 (e241eac Arkenoz + eeddf29) | re-implemented onto depth-based analysis |
| e6f2000 | vodka#895 (c3a5ff5) | split: wording + locales; fork horn impl kept |
| 46dd8b6 | vodka#1248 (d653f80, startRED; larp#2335) | cherry-pick -x |
| 44115e5, 8dee0f6 | vodka#1321 (b218d22, borxR) | cherry-pick + Attempt adaptation + test-boundary fixup |
| 6dbc85b, 53a1ce0 | vodka#1124 (dab57af, 9981dba) | cherry-pick ×2; on_wine() early-out dropped |
| abc7fc7 | vodka#1291 (85b2e01, marquezinii; larp#5664) | cherry-pick -x; tests imports merged |
| (session log) | vodka#368 (7ccd530, rinsrevenge) | cherry-pick -x, clean |
| (session log) | vodka#427 (8793196, Kal0s-design) | cherry-pick -x, clean |

Skipped with evidence: vodka#856 (baseline's archive-retry is stricter),
vodka#1110 (baseline supersedes all three commits), vodka#1059 (Proton-
conditioned), vodka#2600/2608/2613 (v0.7.4/v0.7.5 infrastructure deps).

## Session 7 — 2026-12-15: v0.7.4/v0.7.5 core absorption (absorb-v075)

| Fork commit | Source | Notes |
|---|---|---|
| 4a4e398 | (session-6 fix) | VOP3 encoding corrected; larp-shader 263/263 |
| 7b86480 | vodka a99e7d9 (dlss part) | unavailable() reduced to single-DLSS MISSING table |
| bd7f66c | vodka 24c529a | zero-rebuild core, launcher-ux/linux dropped |
| b021b7f | vodka 4d323f0 | mixer timer + descriptor spin |
| cf48178 | vodka 7e11294 | scoped card-copy barriers |
| 2cd58c0 | vodka e8e1a6c | Rain Fix; VKD3D_CONFIG excluded |
| bb06bf3 | vodka 2ee84de | rain VAD region cache |
| 48ad5e2 | vodka 2525270 | heapfeed/subrender guard |
| b414fb5 | vodka 17b0a51 | padded SRV/CBV copy barriers |
| 941036b | (settlement) | Wait::Copy* renames; Mirrored::Held (larp-amd#209) excluded |
| 5ff48e4 | vodka 8ee72db | mnk #1380 |
| 9b96fed | vodka 58888e2 | Frame Warp predictor; FSR dispatch dropped |
| 99d0ae0 | vodka 30e05ef | hardening; xefg (XeSS FG) refs excluded, dead fns removed |

All upstream sources GPL-3.0 (same family). Excluded: AMD hunks
(Mirrored::Held, AMD-adapter test, FSR dispatch), Intel-Arc/XeSS
(crate::xefg, VKD3D_CONFIG), launcher-ux/linux line (43 commits).

## Session 8 — 2026-12-15: vodka 926b76c absorption + launcher repair

| Fork commit | Source | Notes |
|---|---|---|
| (this session) | vodka 926b76c | 1-click Reflex 2 Frame Warp runtime installer (`dlss-latewarp` package, SHA-256-pinned, `skuza-oss/vodka-runtimes` host) + `DLSSLATEWARP` in get-runtimes.ps1 + F10/docs guidance strings + all 13 locale catalogs + v0.7.5 version/CHANGELOG bump |

Adaptations vs upstream 926b76c:
- Dropped: the launcher runtime *recommendation* wiring (`Selection.frameWarp`
  + `runtimePlan` + `render.ts`). This fork keeps `frame_warp` an unmanaged
  `[picture]` experiment (settings.rs contract), so the wiring would be dead
  code; the package still installs 1-click under Get Runtimes.
- Dropped: upstream's `tests_contract.rs` catalog test (from the launcher-ux
  line); replaced with an inline `latewarp_catalog_entry_installs_into_the_dlss_folder`
  test on this fork's inline tests module.
- docs/CHANGELOG entries adapted to the fork's naming and 0.7.3→0.7.5 jump.

Repairs of pre-existing launcher damage this session (all latent since the
58888e2/e8e1a6c-era merges; the launcher test suite had never been run in the
sandbox and was silently broken):
- Literal 58888e2 cherry-pick conflict markers removed from 12 locale files.
- `localization.test.mjs`: syntax error (missing `)`), dangling upstream
  helpers (`launcherScript`, `statements`, `keyboardFixture`) replaced with
  the fork's inline fixture pattern; the 'on-foot layout' test restored from
  its pre-58848e4 shape; the upstream-shaped Frame Warp row test rewritten to
  this fork's unmanaged frame_warp contract.
- `setting-save.test.mjs`: contradictory neural_rendering_scale assertion
  (3- vs 4-value) fixed by restoring the missing 25% segmented option
  (backend settings.rs offers 100/75/50/25); four managed-UI Frame Warp tests
  (upstream's launcher-ux behavior this fork deliberately does not carry)
  replaced with an unmanaged-contract test.
- `tests/settings-sections.test.mjs` deleted: it tests upstream's
  `src/pages/settings/*` structure this fork does not carry (came in
  wholesale with the Rain Fix cherry-pick 2cd58c0).
- Duplicate `Horn` catalog key removed from 12 locales (kept the
  #1380-era sorted entry; 鸣笛/鳴笛 in zh-CN/zh-TW).
- Fork-specific `Car LS` pad label translated into all 13 catalogs.
- `friendlyDescriptions.frame_warp` restored to the full upstream text
  (FSR/XeSS sentence); the short variant mismatched the catalogs and the
  engine's actual FSR/XeSS-FG warp-pause behavior (framewarp.rs).

## Session 8 (cont.) — vodka PR cherry-picks

| Fork commit | Source | Notes |
|---|---|---|
| a8e4d22 / e750077 (rebased) | vodka#1247 (d3a3e53, startRED) | sessionwatch.rs memory line; RUNTIME_ONLY conflict both-sides |
| 85ca2fd / e750077 (rebased) | vodka#1246 (521a5c02, startRED) | sun-shadow rounded point samples; fork's classifier_flags uint_buffer kept; test table count fixed |

Both GPL-3.0 (same family). Excluded-token gate clean (one descriptive
RDNA2 comment in #1246's table file, not functional code). Host-test gap:
the dxil.dll validator's LoadLibrary symbols keep larp-shaper's Linux host
test link broken (test-side uses now cfg(windows); the audit harness still
references it) — Windows-target lib+tests are the gate and are green.

## Optimization research session (Session 9, 2026-12-15)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `f54932a` | `crates/larp-gpu/src/frame/sleep.rs`, `frame.rs` | hrydgard/ppsspp @ `06efa71f29d1cc02da0dd1fabe781a8a627fe2e4` | GPL-2.0-or-later (GPL-3 tree: mechanism-only re-implementation, no code copied — hand-written Rust from the published mechanism) | `sleep_precise` high-resolution waitable-timer frame pacing: per-thread `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` timer, slices under the scheduler quantum, 1 ms spin tail; replaces `thread::sleep`+1.5 ms spin. ppsspp is GPL-2.0-or-later; per the no-GPL2-copy rule the mechanism was re-implemented in original Rust, not copied |

Research corpus cloned under `/home/z/research/` (13 repos: xenia, xenia-canary, xemu, cxbx-reloaded, dolphin, pcsx2, rpcs3, ppsspp, mupen64plus-core, pcsx-redux, darner, xenia-manager, vodka-upstream). Gap analysis verdict: fence epochs/allocator pooling/staging arenas/VRAM budget/mips trim/deferred retire already exist in this fork; the highest-value genuine gaps found and landed: precision frame pacing (f54932a). Deferred candidates (documented, not yet landed): xenia-canary readback-buffer age eviction tiers (command_processor.h:215), pcsx2 host-texture recycle pool (GSDevice.cpp:686), xenia arena retention policy (arena.cc:39).

## Session 8 (2026-12-15, later)

- `crates/larp-gpu/src/pipeline/catalog.rs` — adapted from larpcity/larp
  (GPL-3.0-or-later, same license). Torn-record copy semantics, mmap switch
  (`LARP_CATALOG_MMAP`) and test set kept; unused-by-this-tree accessors
  dropped.
- `pipeline/created.rs`, `pipeline/manifest.rs`, `pipeline/make.rs` —
  integration points written for this tree's shapes (our created.rs keeps
  streaming batch hashing; manifest decode_whole wraps our `decode`).
- `shader_replace.rs` wide variants + `apps/larp/build.rs` variant matrix —
  design adapted from larpcity/larp's build matrix and picker; this tree's
  File/staging/identity shapes kept; the -Od wide fallback path is new here.
- Deferred: larp-amd hitch.rs/sysreport.rs/vramtrace.rs/frametimes.rs (our
  HITCH_* slots already cover the v0.7.5-era surface; full module needs
  careful submitzones wiring).

## Session 9 — 2026-12-15: memory/disk + stability PR batch (parallel lane)

Ran in parallel with the other lane's session 8 (which landed the v0.7.5
absorption, #1247 and #1246). This session's Part A (3ab56a9, 926b76c,
CI-gate fix, launcher repair) duplicated that work and was dropped in the
rebase; the rows below are the PR landings that survived.

All upstream code is GPL-3.0 from skuza-oss/vodka (same license family as
this fork). No new third-party files were introduced; the launcher's
`same-file` dependency was already in the lockfile (notify transitive) and
is now declared as upstream declares it.

| Fork commit | Source | Mode |
|---|---|---|
| b5d8b6b | vodka#1273 (f9be3ca, HungLe17) | cherry-pick -x (PR based on the fork merge-base) |
| 91712f2 | vodka#2607 (a59204d) | cherry-pick -x; README resolved both-sides |
| 2ade9aa, d57fbbf, 08b53a2 | vodka#833 (4272bf9, 718bc78, 2634bbf) | cherry-pick ×3; TLS callback bounds fix + 22 tests |
| 5f556bb | vodka#1251 (19d9369) | cherry-pick + both-sides resolution; `stores_any` field added to the fork's test helpers |
| 533fa21, a7a78fc | vodka#1294 (16bbe47, 960f3d9) | cherry-pick ×2; `free_tests` dropped (old Free/BLOCK API superseded by the fork's BTreeMap free list) |
| 4887cee, 928525c | vodka#1146 (5e47513, 8100a2a) | cherry-pick ×2; dead `on_wine()` removed again; env lists combined |
| 7d2d1a5 | vodka#1250 (795beee) | cherry-pick + resolution; `ffx`/`fsr`/`xess`/`xefg`/`fsrfg` modules excluded from lib.rs; AMD-free wiring |
| d303c49 | vodka#1270 (02b6ddb) | cherry-pick + resolution; `left_out_on_amd` AMD GLASS-prepass filter dropped; `Variant` adaptation |

Skipped with evidence: a96eef4 (managed-envs rework dep), 9aee551
(Linux-runner QA2 UX), #1294's `free_tests` (superseded free-list API).

## Session 10 — 2026-12-15: optimization lane (this session)

The optimization/graphics lane of the session (PRs and issues were the
parallel lanes'). Two commits on top of 2c9163c; the sandbox had been
recycled again (fresh toolchain: rustup 1.98.1 + windows-gnu target +
Debian mingw-w64 debs extracted user-space with gcc/g++ shim names,
mingw-w64-common for the real d3d12.h).

| Fork commit | Source | Mode |
|---|---|---|
| fee1813 | iceboerg00/larp-amd `sysreport.rs`/`frametimes.rs`/`vramtrace.rs`/`hitch.rs` (GPL-3.0-or-later) | adapted: the diagnostics batch session 8 deferred — AMD DxcCache → NVIDIA DXCache/GLCache; Ffx site → NGX feature creation; the larp-amd per-What hitch accounting dropped (the fork's HITCH_US set is finer and stays), only the 17-stage submit tracking taken, wired to submitzones::to/submission/Drop and said as the `submissions` field of the fork's own long-frame line; alive_host() counters added to pipeline/host.rs; health() carried by the fork's frame line beside the fork's session watch |
| fa438d1 | larpcity/larp #6849 (790e494), #6885 (1867825), #6865's pressure part (3bd1b4b) — all GPL-3.0-or-later | adapted per item (see the commit message for the per-item detail and the evaluated-not-taken list: #6845's commit guard, #6863's MVFG, #6894's guards (already here), #6887's RT revalidation, catalog mmap (landed by session 8 as 5b96cb3 instead)) |

Validation: Windows-target check + clippy -D warnings clean on larp-gpu
(lib and tests; the 20 pre-existing mingw-target test-lint errors in
untouched files remain, as on the base); Linux: core 33/33, formats
99/99, game 71/71 (larp-shader's Linux-host test link breaks on this
fresh sandbox at the clean base too — raw-dylib stubs; Windows CI is its
arbiter). Excluded-token gate: clean.

## Session 11 — 2026-12-15: NVIDIA graphics lane (DLSS 5 NR)

The advanced-NVIDIA-graphics lane (PRs/issues and general perf were the
parallel lanes'). Original design — not an upstream or larp graft — rooted
in vodka#2564's attached log (RTX 4060 Laptop, openNR: after the first
evaluated frame, 513-1297 ms frames with 174-688 ms of GPU, the model made
at 1920x1080 from a 1280x720 render, depth guides [1280,720]).

| Fork commit | What | Source / basis |
|---|---|---|
| 6aadd80 | `bounded_work`: the NR model's working size never goes finer than the frame's rendered size (the depth guides' region); the cap rides the Resolution debounce generalized to the [u32;2] working size, so dynamic-resolution titles cannot remake the feature per frame. Plus the `auto` scale tier (default): 100% on the signed NGX core, 50% on the openNR compat route, resolved from a route memo set at discovery; launcher segmented control + 13 locale catalogs follow | Original; #2564's measured evidence (model=1920x1080, render=1280x720, 174-688 ms GPU/frame; 2.25x the pixels for no output change); ratio-lay design of nr.rs §"the model's change is laid on as a ratio" |
| 5047374 | Parameterized regression armor: 7 sizes x 4 scales x 6 render shapes for the bound; the 1/64-grid ladder sweep; the settle state-machine walk; the F10 74-column row x every state; the view-ring ring math; fresh-dispatch parameterization; statics-serializing SETTINGS_LOCK | Original tests for 6aadd80 |

Not done in this lane (left to their owners, with the reasoning):
- The streaming-pressure stickiness of #2883/#2761/#2603 — vodka#2669
  (card-only 3/4 unwind) covers the pressure state machine and is in the
  PR lane's queue; the Copies-pool retention is vodka#2817's.
- The #2564 population's residual per-model cost below the cap (an
  openNR-compat-runtime property) is now a user-visible choice (auto
  halves it by default on that route) rather than a hidden clamp.

Validation: Windows-target check --tests on larp-gpu/larp-hle/larp-game
and the workspace; the CI clippy gate (workspace --lib, -D warnings)
green; host tests larp-game 71/71, larp-formats 99/99, larp-core 33/33;
launcher node:test 87/87 including the auto-tier round-trip. The NR unit
tests run on Windows CI (the crate is Windows-only).


## Session 12 (2026-12-15, later)

- `crates/larp-gpu/src/hitch.rs` — the per-`What` accounting (enum, note/
  since, take_spent, kinds_text, 2 tests) from iceboerg00/larp-amd
  (GPL-3.0-or-later), folded onto this tree's stage-only port from the
  same upstream. Producers (pipeline/make.rs, shadow.rs, host.rs
  texture_send/PREP/GPU_WAIT/PRESENT sites) written for this tree's shapes.

## Session D (2026-12-15, optimization lane: catalog Cow borrow, mip-bias re-appliance)

| Fork commit | What | Source / basis |
|---|---|---|
| 237dc52 | The catalog work (fee1813) taken to its conclusion: the two catalogs become process-lifetime statics and a replayed shader container is handed to the shared table as a `Cow` borrow of the mapping (page-cache-backed, evictable) instead of a private heap copy — `StoredShader::Mapped`, `Shader::container: Cow<'static, [u8]>`, `scan_containers` over borrowed slices; `Mapped` is Send/Sync; `catalog_stats` accumulate per catalog; `LARP_CATALOG_MMAP` is runtime-only (toggling it must not invalidate warm manifests); `cardmem` summary `placed_textures` (never-reset leak figure); `xmem` failed-allocation warns | Original re-land of this lane's earlier session (lost with the sandbox recycle) onto the landed catalog base; vodka-rdna's cardmem long-run keys and xmem warn designs |
| abb68f6 | `LARP_MIP_BIAS=auto` now applies: sampler slots are remembered at `descriptor::record` while an `auto` mode is set (bounded), and made again when `set_scale` names a different offset — the upscaler's first dispatch (the title makes its samplers before it, so every one kept `0.0` for the run) and each render-scale change. `remake` re-reads each record, so freed/reused slots are untouched. README row | vodka#256 (the `+0.000` log, `auto` changing nothing at Quality); the distant-blur half of #2682/#2677. larp's `mip_bias.rs` carries the same gap in its Timing note |

Not done in this lane (left with the reasoning):
- The pop-in half of #2677/#2682, and #1869/#2762 (late streaming): the
  reporter's evidence rules out capacity and upload throughput; the
  candidates are the request chain's latency (mips read→detile→completion
  copy→next-drain slot remake) and the kept-mips retention collapse they
  saw (kept_mb 1014 → 0-18 with no_room 604, moved 9960 — the pressure
  thinning interacting with retention). Both need a live title; a
  source-level diff of our mips chain against larpcity/larp's is the
  next session's first move. `LARP_ADAPTIVE_MIP_LIMITS=1` (already in
  the tree, off by default) is the experiment the reporter did not try.

Validation: Windows-target check --tests and clippy on larp-gpu/larp-hle
(zero errors, zero new warnings; the 37 baseline warnings are untouched
files); workspace check to the apps/larp dxc step (the known
sandbox-only gap). The larp-gpu tests (catalog, mip-bias, created) run on
Windows CI.

## Session 10 addendum — the CI-caught fix and the local dxc gap closed

`3eddd11` (rebased to `211a87f`): `sysreport::system`'s cache dir wrapped
in `Some` — the Windows release build caught an E0308 the sandbox could
not: apps/larp's build script stops at its missing dxc before the crate's
own type errors are seen. The gap is now closed for this environment:
microsoft/DirectXShaderCompiler's Linux `dxc` (v1.10.2611) named in `DXC`
compiles the replacement shaders on a Linux host, and the app crate
type-checks clean on the Windows target with it (1 m 30 s). Tools at
`/home/z/my-project/tools/bin/dxc`.

## Optimization session (Session 12, 2026-12-15, this lane)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `ce7a715` | `crates/larp-gpu/src/cardmem.rs` | none — own design, informed by the classic Windows memory-manager standby-list model (the technique `K32EmptyWorkingSet` under RAM pressure; no code taken) | — (own) | `trim_working_set`: at free physical RAM under 2 GiB, and at most once per 30 s on the `pressure_tick` cadence, `K32EmptyWorkingSet` writes the working set to the standby list — freed buffers, retired arenas, and swept copies leave RAM without hard faults; live pages re-page as soft faults. Gating policy split out as the pure `trim_decision` with a table-driven unit test (interval hold, backwards clock, floor boundary at exactly 2 GiB, unknown RAM) |

Also in `ce7a715`: resolved the leftover `<<<<<<<`/`>>>>>>>` merge-marker block in `crates/larp-hle/src/settings.rs` (the neural-rendering scale test; both sides were the same auto-tier fix — a parallel lane landed the same resolution at `69a02f4` and this rebase carries theirs, mine being identical in substance).

## Session E — 2026-12-15: optimization research (analysis-only, no integrations)

Twelve same-family/peer emulator trees analyzed (blob-less clones; pins in
docs/OPTIMIZATION_RESEARCH_2026-12-15E.md §6): xenia, xenia-canary (BSD-3),
RPCS3, PCSX2 (GPL-3), shadPS4, Dolphin, Flycast, xemu, Vita3K, Cxbx (GPL-2
— mechanism-only), larp-amd `b6f8949`, vodka-rdna `20b03d5` (same lineage).
No code copied. License table for future copy work: xenia BSD-3
copy-with-attribution; RPCS3/PCSX2/larp-family GPL-3 copy-with-provenance;
the GPL-2 trees mechanism-only per the ppsspp precedent.

Findings: the fork already implements the published optimization catalog
(see the research doc's have/missing/blocked audit); the two blocked
candidates carry design sketches there (§3.1 RT decode holding, §3.2 ReBAR
upload heaps).
## Session E (2026-12-15, late — grafts + absorption audit lane)

The source landscape changed first: **github.com/larpcity/larp is gone**
(404 authenticated; deleted or private to another account). The frozen
clone under `sources/larp` (its last 65 commits, through #6906) is the
graft source for everything below; deepening that remote now fails.

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `087a1a8` (as `2be3796`) | `crates/larp-formats/src/xma.rs` | larpcity/larp #6906 (`d48a918`) | GPL-3.0-or-later | `decode_quant_step`: a saturated step's 5-bit extension run that the stream ends before terminating is `Error("quant step")`, not a made-up step; checked/saturating arithmetic at the step, channel modifiers and scale-factor exponent; table test upgraded to the error semantics (77-sentinel state check) + boundary case end to end through `packet()`/`read_frame()`/`decode()` with decoy bits past the frame end + the direct 2-channel `subframe` call; the source's valid-coefficient-stream third section not portable (this port's `coefficients` reads vec4 codes first) |
| `5227bbd` (as `c7b26e3`) | `apps/larp/src/subrender.rs`, `apps/larp/src/run.rs`, `crates/larp-game/src/subrender.rs` | larpcity/larp #6860 (`20145f4`) | GPL-3.0-or-later | `recording_threads` → `Result` propagated by `run.rs`; `MoveError::Protect` fatal (image partly patched); LIVE published only after every patch (`install`); `place_viewports` grows all allocations/sized frees before any copy hook; the two ported tests live in larp-game (`place_viewports`, generic `install`) where the CI lib-test gate actually runs them; this port's LPT path stays non-fatal |
| `323e1bb` (as `db2a6b3`) | `crates/larp-gpu/src/nvprofile.rs`, `apps/larp/src/main.rs` | larpcity/larp #6808 (`9f27927`) | GPL-3.0-or-later | `NvAPI_DRS_GetProfileInfo` (0x61CD6FD6) names the profile the executable is in; a profile of another program is refused (`Outcome::Existing`, exit code 4) without the new `--allow-existing-profile` flag; the start never opts in; the refusal names the profile and the way out; ownership + clap tests; the source's ByPath lookup refinement and advisor/recommend/F10 UX surfaces not ported (absent here) |

Verified-absorbed (no graft needed, with the evidence): `1867825`
(`Drop for Mine` + weak registry + adapted test), `ed28be4`
(`sanitize_pre_exposure` + the `maximum.min(output).max(render)` clamp),
`a447411` (borxR lineage `read_payload`), `82638cd` (per-`Kept` `in_air`
queues), `06d3fba` (`heap_view` /16 naming), `3bd1b4b` (KEPT_DROPPED
family), `58f4edc` (sharded texture-reader pools — this fork's stronger
equivalent), `4096bfc` (N/A: no MVFG generator; desc-equality validation).
`3297eaf` N/A without the `hud_layout` base feature.

Next-session candidates: `411f3c9` xmem late partial MEM_COMMIT (top
memory candidate; this fork's own comment admits the gap), `e6a9561` RT
revalidation, `940144f` staging arenas, `a6e488f` upload-arena recycling.

## Session 9 (PR wave) — 2026-12-15: nine vodka PR grafts, hot-path perf + correctness

All from skuza-oss/vodka (GPL-3.0-or-later), grafted with the
excluded-token gate (radeon/rdna/amdgpu/fsr/xess/wayland/mesa) run on
every applied diff before commit; Windows-target lib+tests+clippy
`-D warnings` and the portable Linux test suites gated each batch.

- `ae87eb8` — vodka #2872 (larp #1156): compute UAV barrier before the
  auto-exposure sums (`barriers.rs` EXPOSURE_WAIT, `host.rs` Intel vendor
  flag beside HOST_NVIDIA; the AMD/Radeon vendor lines stay stripped).
- `14175bd` — vodka #2954: RT free-run resume/prefix bound (`rt.rs`);
  the property test verified standalone on real execution before commit.
- `ff6b1fe` — vodka #2843: stale root-CBV clearing + heap metadata
  validation (`draw.rs`).
- `98949ce` — vodka #2947 (refs #2878): oversized-vs-truncated zlib
  diagnostic (`dstorage.rs`, `inflate_cache.rs`).
- `83aee62` — vodka #2858: pager release counter collapse
  (`pager.rs`), texevents 18/24 sizing series, upstream's shorter
  MissingDll wording (`framewarp.rs`).
- `69c30a4` — vodka #2918: FG input release after switch-off
  (`dlssfg.rs`); EXCLUDED: the `crate::xefg::presents()` term
  (XeSS, Intel Arc), upstream's FSR generator hunks, INPUT_EPOCH.
- `0c690f4` — vodka #2946 + #2932: identical graphics-state reuse at
  live pipeline creation (`pipeline.rs`, `pipeline/host.rs`);
  sampler-table lookup caching (`draw.rs` heap_index/sampler_slot,
  `descriptor.rs` test heap).
- `1ab514e` — vodka #2870 (partial): pieces::answer_rc thread-local MRU
  + SHADOWS_GEN (`pieces.rs`, `shadow.rs`, `descriptor/stage.rs`),
  BarrierBatchBuf (`host.rs`), BundleKey inline cache + own_table_cache
  list scoping (`draw.rs`), Meter logged_frames. DEFERRED: the 23
  Built/Seen/Asker/Bits inline-cache hunks (they sit on paths #2843
  and #2932 reshaped this session; recorded in UPSTREAM_PROGRESS).
- Skipped: #2951 (launcher fault-offset diagnostics; target files
  exist only in the owner's launcher line).

Issue triage (documented, not blind-fixed): #2971/#2972/#2955
device-removed and crash families need DRED/debug-layer data;
#2944's XDXR error is secondary to host device creation failing under
PGO (needs a Windows PGO repro); #2956's LLVM OOM is OBS's own stack
(this layer emits DXIL in-process, no LLVM); #2958's artifacts need a
hardware visual repro + diagnostics capture.

## Session 13 — 2026-12-16: seven vodka PR ports (PR & issue lane)

All from skuza-oss/vodka (GPL-3.0-or-later, same license family as this
fork), each ported with the exclusion gate and validated per the session
record (docs/UPSTREAM_SESSION_2026-12-16.md).

| PR | Commit(s) | File(s) here | Upstream source | License | What was adapted |
|---|---|---|---|---|---|
| #312 | `6fefbd5` | `shaders/replace/sun_leaf_alpha.hlsli` + 21 `.compute.hlsl`, `crates/larp-shader/src/emit/by_hash/whole.rs`, `crates/larp-game/src/settings.rs`, 3 new test files | vodka PR #312 (Helmeng's port of zeldapkmn/larp-RT `60d5d4a1`) | GPL-3.0-or-later | Rust-side LDS-cache hunks dropped as already-carried via the v0.7.0 absorption (marker-count verified); the fork's ballot fixes kept on the 4 shared sites; all 21 shader fixes, the 3 tile rules, bvh_quality ultra+ and the tests taken |
| #411 | `3038d9e` | `launcher/src-tauri/src/{config,process}.rs`, `launcher/src/{controls,types,main}.ts`, 13 locales, `launcher/tests/localization.test.mjs` | vodka PR #411 | GPL-3.0-or-later | Engine half already in baseline; launcher tri-state re-implemented with a serde migration for this fork's earlier bool field (upstream never had the bool); Japanese locale by this lane |
| #415 | `2c99abb` | `launcher/src-tauri/src/{pcsetup,Cargo.toml}.rs`, `launcher/src/backend-text.ts`, 13 locales | vodka PR #415 | GPL-3.0-or-later | The unsupported-GPU hint lists a GeForce RTX only (NVIDIA-only fork); zh translations' GPU-list tails cut to match |
| #426 | `302e321` | `launcher/src-tauri/src/pcsetup.rs`, `launcher/src/{main,types}.ts` | vodka PR #426 | GPL-3.0-or-later | Full Defender-exclusion state machine; -EncodedCommand hardening merged into the fork's declined-UAC 1223 semantics |
| #1347 | `ee9a9b5` | `launcher/src-tauri/src/updater/{updater.rs,signature.rs}`, `launcher/src-tauri/Cargo.toml`, `scripts/sign-release.mjs`, `scripts/tests/sign-release.test.mjs`, `scripts/build-release.ps1`, `SECURITY.md`, `.github/workflows/check.yml` | vodka PR #1347 | GPL-3.0-or-later | Verifier + signer verbatim (vector-agreement tests both sides); RELEASE_PUBLIC_KEY stays empty until the owner generates a key; the PR's forge-mirror CI hunks not carried (GitHub-only release flow) |
| #2610 | `d768190` | `launcher/src/main.ts`, 13 locales | vodka PR #2610 | GPL-3.0-or-later | Re-implemented onto this fork's facts-bar summary + package-row scroll; NR packages never enter the install queue |
| #2605 | `8d2ecbd`, `25434cd`, `aa0256c` | `crates/larp-shader/src/emit/{sampler,mod}.rs`, `crates/larp-gpu/src/pipeline{.rs,/manifest.rs}` | vodka PR #2605 (`551b867`, `f629729`, `c6cc776`) | GPL-3.0-or-later | Cherry-pick -x ×3; mod.rs conflict resolved onto the fork's flatten loop; the manifest test keeps the fork's LARP_STARTUP_PRETRANSLATE entry beside the new audit keys |

Fork-infrastructure (not PR count): `d0dc4d7` (launcher compile repairs +
path-independent win-check).


## Session 14 (2026-12-15, later)

- `crates/larp-hle/src/modules/xmem.rs` (+651) — the late partial
  `MEM_COMMIT` on 64 KiB placeholder ranges: commit_placeholders_with /
  commit_ranges_with / replace_placeholder / PriorState / PrivateSpan /
  write_watched / query_region / allocation_region / is_placeholder /
  region_bytes / commit_private / Physical::{private_commits,
  reports_placeholders, forget_range} / forget_allocations /
  title_virtual_free / release_module, from iceboerg00/larp @ 411f3c9
  (PR #6901, GPL-3.0-or-later, same license as this tree). Adapted onto
  this fork's shapes: host_alloc/allocate_with_cushion and the
  process-wide WorkingSet statistics kept; the title-memory walk and
  RESERVATIONS recording not carried. Six adapted late-commit tests.
  Commit: 9be9c6c.
## Session F (2026-12-15, issue lane: LARP_UNBOUNDED_TRACE)

| Fork commit | What | Source / basis |
|---|---|---|
| 986db94 | `LARP_UNBOUNDED_TRACE`: the lowering's computed-offset scalar reads collected per table entry (a non-mutating `slots_read` walk of what `note_slot` notes), carried as `HostShader::unbounded_scalar_reads` (cache round-trip: optional tail, pre-tail entries decode as none), logged by `translate()` with the by-hash program hash — the candidates a `BOUNDED_SCALAR_READS` fix would bound. README rows for the switch and the `LARP_PROMOTE_BINDINGS=0` escape hatch | Original; the black-squares cluster's evidence (vodka #2171's ON/OFF confirmation, #2148/#2173/#2220/#2167 "since 0.7.2" = the promoted-bindings release) and the tree's own mechanism docs (`BOUNDED_SCALAR_READS`: the whole-heap form keeps the view's start but not its end) |
| 52b56c9, 3f87d42, a0bb2f0 | The top-300 issue triage record, the #1870 git-merge verdict (verified: the fork's journal updater runs no git), the progress ledger's session F row | Issue API pulls; verdicts tied to landed commits verified in the tree |

## Session G — 2026-12-15: the new reference repos + MVFG, the layer's own multi-frame generation

Sources pinned this session: github.com/ByBogdy/victory-bogdy (5797df5,
GPL-3, victory family), github.com/Praisser/DarlingLucia (a969fd3,
GPL-3, same larp lineage), github.com/VictoryX-dev/Revive (1bc3772,
GPL-3, launcher-web only). License-filtered from DarlingLucia's tree:
fsr.rs/fsrfg.rs/ffx.rs/xefg.rs (AMD FSR / AMD FFX / Intel XeSS — excluded
paths, not taken); mvfg (vendor-neutral, taken); hudless capture not
needed (this title's interface is separate present planes).

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `be49165` | `crates/larp-gpu/src/mvfg.rs`, `mvfg.hlsl` | Praisser/DarlingLucia @ `a969fd3` | GPL-3.0-or-later (same lineage) | The eight-pass compute frame generator (port of the PS5-version title's own): clear/prep/keys/scatter/pyramid down-up/resolve, runtime D3DCompile cs_5_1, 96-table descriptor ring, per-context history. The interface pass dropped — our interface is present planes, blended by the presenting side |
| `be49165` | `crates/larp-gpu/src/dlssfg.rs` | Praisser/DarlingLucia @ `a969fd3` (mechanism), re-done onto this fork's Streamline-era architecture | GPL-3.0-or-later (mechanism carried; code re-shaped) | Generator::{Dlss,Mvfg} plumbing by index; the own generator's presenting side (backbuffer whole-copy/stretched draw, interface planes, overlay panel); the pacer thread (anchor to the first generated picture, supersede-only skipping, LARP_FG_PACE_MADE); own_pictures_for/own_mvfg_for; anchor-deadline/limit helpers + tests; status/prepare/report lines |
| `be49165` | `crates/larp-game/src/settings.rs`, `launcher/src/controls.ts`, `launcher/src/locales/*.ts` | own (setting surface for the ported generator) | — | Engine choice c("mvfg", 2.0) + neutral label; launcher third segmented choice; MVFG/Mvfg keys in all thirteen locale catalogs (identity — an acronym) |
| `be49165` + `8274982` | `crates/larp-gpu/src/slotfree.rs` | own passing repair, parallel-duplicated with f707f05 (theirs kept) | — | The table slots' diagnostics calls slotfree::waits(); f707f05's version is the one on main now |

Cold-skip, foldsends (coalesce), tdr, and hudless were audited first and
found already covered by this fork (shadow's cold_skip module,
LARP_COALESCE_SENDS, sysreport's TDR lines, Streamline's HUDLess path).

## Session 14 — 2026-12-16: optimization lane (cross-family harvest: the four new references)

Mandate unchanged (optimization / memory / FPS / NVIDIA / stability only;
PRs and issues are the parallel lanes'). The four user-named references
were cloned blobless and audited item by item against this tree:
`ByBogdy/victory-bogdy` (106 commits), `VGLALALA/vodka-rdna` (229),
`Praisser/DarlingLucia` (139), `VictoryX-dev/Revive` (100), plus
`iceboerg00/larp-amd` (296, re-clone). The `larpcity/larp` repository
itself is gone (GitHub 404, no forks listed); its content lives on
through the family forks above, which port it with citations.

| Fork commit | What | Source / basis |
|---|---|---|
| 9339154 | **Even frame starts** (`frame.rs`): `LARP_EVEN_PACING=1` — a frame begins one interval after the last one began, or at once when late, never sooner to catch up; the grid's short catch-up frames after a stall (presents 14 ms apart after 45 ms ones at a 33 ms cap) are the judder frame generation shows. Opt-in; `paced_wait`/`even_deadline` unit-tested | iceboerg00/larp-amd `frame.rs` (GPL-3.0-or-later, same family), first VGLALALA/vodka-rdna#7 by lalatarkas, citing LarpCity d61fde2856d0 / Zelbrad VIda-LARP 6426a77. The PR's FSR-2x GPU-anchor half is not carried (our FG paces through Streamline) |
| 03d50d5 | **DirectStorage worker cpu cap + staging knobs**: decode workers cap at 8 on 12+ logical threads (half on 8-11, floor 4) — the 12/16/24 RAM tiers contended during area loads; `LARP_DSTORAGE_STAGING_MB` (16..1024) sets an explicit staging budget; spare upload arenas retained 60 s (was 5) with `LARP_STAGING_IDLE_MS` (1 s..10 min) | VGLALALA/vodka-rdna#80 ff63505 by @ddxsuperman (LarpCity lineage), adapted to our RAM tiers and streaming_workers split; EcoQoS/relay-priority pieces dropped (AMD power modes) |
| 11c330d | **Cache soft size caps**: `LARP_SHADER_CACHE_MAX_GB` (4) / `LARP_PIPELINE_CACHE_MAX_GB` (8) bound the two caches by oldest-mtime eviction to three quarters, never touching an entry newer than 10 minutes, after the age pass; `LARP_CACHE_PRUNE=0` stops every removal. 18/18 in larp-pipeline on Linux | Praisser/DarlingLucia `cacheprune.rs` (GPL-3.0-or-later), onto our `age.rs` shard walk and handle-checked removal; their stale-driver folder sweep does not apply (our age pass already owns that class) |
| 9339154-lineage → `1238601` | **Task-graph join wake** (`LARP_JOIN_WAKE`, opt-in off/report/1/all): at `TaskGraph_WaitAndReset`, the title's own `Job_PoolWakeWorkers` is asked for workers sleeping behind queued work — the scene-transition hitch class. Keyed through our hooks table for build b99f876b (the same build the table already pins), with the pool maker's, queue test's and wake loop's entries verified before anything is placed; `current_thread_id()` added to larp-loader | VGLALALA/vodka-rdna `joinwake.rs`, first by MrEikka/jaxe & VictoryX-dev/Revive#106 (GPL-3.0-or-later); re-keyed to `larp_game::hooks` + `callhook::hook_entry` |
| 03d50d5 | **MVFG pace repair** (`anchor_deadlines`): the 2x/3x branch clamps a shifted deadline to the kept picture's — the queue's anchor — as the be49165 test specifies ('a shift that reaches the last deadline moves every deadline to it'); the Windows run on 8677659 caught the branch adding the shift without the bound | CI repair of the parallel lane's MVFG port; their test taken as the spec |
| ba12e1c | **Window-cull write ordering**: a global UAV barrier after `CS_DistanceWindowEmissivesCulling` (a1f6cdf8874960a9) dispatches — direct and indirect — orders its writes before the shaders and indirect arguments that read them; night building windows flickered on and off, whole buildings at once. On by default, `LARP_WINDOW_CULL_ORDER=0` removes it; named, counted at its own diagnostics site | iceboerg00/larp-amd b6f8949, carrying larpcity/larp#5243 by TheDragonClaw-dev (issue 3622); flag renamed from LARP_EXP_WINDOW_CULL_ORDER to our naming; both our dispatch paths wired |
| 7707ffb | **`LARP_DEFER_UPSCALER_RESET`**: upscaler and upscaler-scale changes that the title takes at a frame reset can be deferred to the next start, keeping a session's upscaler stable through changes a mid-session reset would interrupt. Off by default; four live×defer combinations tested | VGLALALA/vodka-rdna settings.rs (LarpCity lineage), adapted to our `Opt::when` and DLSS-only wording |

Verified already-absorbed this session (no action): audio decoder on
worker threads (our Slot/worker apu.rs + dsp.rs convolutions), texevent
per-texture sharding, staging RAM floor (a parallel lane's 96 MiB form),
ownedslab off-lock drop, slab/heapfeed/pager/clzero/detile ports of
vodka-rdna#79/#80-era LarpCity waves, alias-pool overlap limits,
R11G11B10 scene-colour protection, whole-level mip retention, hudless,
warm-manifest identity, stream budget (our `--stream-budget` CLI),
NVIDIA shadow-OD variant selection (our per-driver allowlist supersedes
their blanket skip), ByteViews/MRU caches. Excluded by mandate, with the
reason: every `amd_switch` workaround (BVH_FENCES device fences,
HEAP_FIRST_LANE, PLAIN_INTS, COHERENT_VIEWS — amdxc64/WGP specifics),
DCC/HTILE layout preservation, FSR paths and MVFG's vendor-neutral
generator as the default (DLSS FG owns our path; the parallel lane's
be49165 landed MVFG as the choice after it), DarlingLucia's dynamic-VRAM
texture-detail governor and LOD/ambient knobs (quality-compromising),
victory-bogdy's `bogdy-performance` DRS controller (render-scale trimming),
their WAVE10-12 experiment scaffolds (measurement-only, no behavior worth
carrying without their hardware), Revive's Wine/NVIDIA view-age gating
(Linux), their MSI/installer repairs (different launcher stack: ours is
Tauri/WebView2).

## Session F3 (2026-12-15, PR-merge lane: eight whole-PR ports)

All eight are whole-PR ports from `skuza-oss/vodka` open PRs (no excluded
content; the token gate ran on each batch's diff; every hunk kept, none
dropped). Commit `13771e0`: #2983 (watchdog feed while no frame begins),
#2915 (16 GiB bulk-throttle halving), #3009 (upload budget's
preparing/queued split — `release_room` adapted to our `Held` RAII guard
via a `DerefMut` generic), #2554 (falling rain: live count re-copied at
the sort pass and before the draw; card-owned raw SRVs bind the card's
shadow copy — the program table walks our `HostPipeline::stages` /
`stage.shader.hash` and `Stage::translated()` returns `&Translated`
directly here). Commit `d7c1902`: #2964 (`placedrt.rs` new module,
extracted from the PR's new-file hunk; `poolheap::castable_info` made
pub(crate); `host_texture`'s placed path inserted before the committed
zone and its accounting switched to `hostmem::heap`), #2967
(Generation shard-mask release on file close), #2976 (`Pending.made`
boxed), #3001 (25 FPS on 30 Hz). Deferred: #2991 — its float_bounds and
fdiv-denominator changes alter translated shader output (the
highest-risk class to port without visual validation); #2978 — needs
the Reflex 2 warp runtime validated on hardware.

## Session 10 — 2026-12-15: warp-every-picture, guards, warm-start

- `e06c145` — vodka #2997 (warm-start workers; AMD sizing stripped,
  fork keeps defaults for unasked NVIDIA hosts) + #3020 (staging's
  current-arena grace doubled on the fork's tunable idle; heapfeed
  idle-arena release).
- `0b7137c` — vodka #2991 (fdiv range-analysis clamp in the DXIL
  optimizer) + #3017 (README Defender section).
- `423cbd7` — vodka #2978 (LARP_FRAME_WARP_WITH_FG=each): presenthook.rs
  + framewarp/each.rs; upstream's xefg (XeSS) context dropped, the
  planes calls adapted to the fork's Plane-struct API, watch_factory and
  install wired at the fork's chain-creation sites.
- `8a9cdda` — vodka #3042's tested language-selector guard as
  larp-loader/src/language_guard.rs (hash-gated, byte-verified, read-only,
  LARP_LANGUAGE_GUARD=0 opt-out), routed in crash.rs; explicitly a
  workaround, not a root cause.
- Dropped at rebase as duplicates of owner landings: #2983, #3009, #3001
  (a141408, b5ac9b8). #2870's deferral is corrected: all its Built/Seen/
  Asker/Bits hunks verified present — full absorption.
- Skipped/blocked: #2931 (upstream keymap subsystem absent), #2945
  (launcher-line renames), #2924 (stacked on unmerged #2727), #2089/
  #3011/#2999 (EXCLUDED: RDNA3 sizing / Linux flake / Wine).

## Session F4 (2026-12-15, newest-issues-priority lane)

`366158a`: vodka #2807 (whole-PR port — the `LARP_NEAR_THIN_OVER_BUDGET`
switch, its test, the manifest entries, and pressure_tick's
`Figures::over_budget` log field) + the #3047 diagnostic
(`signed_copies` names the failing NGX search-path folder in the local
log; the fail-closed design is unchanged; the search-path test extended
with the failing-copy propagation case).

`19d86b1`: vodka #2453 (whole-PR port — `return_single` walks singles
and bundle_slots; both failure paths; its test) and vodka #1590
(adapted: our launcher is a monolithic process.rs, so the inherited
LARP_RT is read at the single env-setup site both launch kinds share
instead of threaded through upstream's build parameters; the
launcher's first env-mutating test serializes on ENV_LOCK with a
remove-on-drop guard).

Issue verdicts from the newest cluster (632 since 12-14):
#3038 fixed-in-tree; #3047 instrumented (root cause is an unsigned
runtime copy on the NGX search path on the reporter's disk — now
nameable from the next log); #3027/#2766 addressed by #2807's opt-in
cap; #3030/#2984/#3003 excluded (AMD / Linux).


## Session 16 (2026-12-15, later)

- `crates/larp-gpu/src/host.rs` (+18) — the lock-free fast-skip for
  `take_open_uses` and `ends_at_write` reads (two AtomicBool may-have
  flags, the file's existing gpu_work idiom), from Krighz/DarlingLucia @
  437e6cd (GPL-3.0-or-later, same license as this tree). The commit's
  rt::put half was assessed as already this tree's architecture (gone()
  returns the displaced structure; ended/retire run outside the map
  guard). Commit: 7a74a3e.
## Session H — 2026-12-15: fgcadence (both generators pace to the title's present cadence)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `b27f88b` | `crates/larp-gpu/src/fgcadence.rs` | VGLALALA/vodka-rdna @ `20b03d5` (adapting larp-nomesh-patch) | GPL-3.0-or-later (same family) | The file whole, tests included: a stall (>250 ms) or hitch (>2x the last +40 ms) present is not generated to; the pace is the mean of the last two steps, never longer than the last |
| `b27f88b` | `crates/larp-gpu/src/dlssfg.rs` | mechanism ported onto both of the fork's generators | — | MVFG's Presenting keeps step + cadence (replacing the ad-hoc EMA), resets on count/generator change; the Streamline path observes ahead of its inputs and pauses DLSS-G for the unsteady frame alone; UNSTEADY counter + report line |

## Session H triage verdicts (the graphics lane's reference-repo audit)

- **ambient.rs + ambient/gloss.rs (DarlingLucia, 3881+251 lines)**: NOT APPLICABLE —
  the module stands in for traced indirect light only when hardware ray
  tracing is off (`!rt::active()`), and this fork requires DXR 1.1 (RTX)
  by design (the scope reduction and the launcher's tier check); it has no
  RT-off mode, so the port would be dead code or re-introduce an excluded
  configuration. *Amended the same day: the PR lane then landed vodka
  #1407's tier<1.1 ray-query stub path for GTX 16-series hosts (0e53dc9)
  — exactly the rays-find-nothing condition ambient stands in for — so
  ambient returns to the candidate queue scoped to that path: it would
  light the GTX-16 stub's black interiors, gated on `rt::active()`'s
  equivalent for the stub, with the draw.rs interceptor still the large
  woven part. Re-evaluate with the #1407 stub's semantics in hand.
- **vodka upstream's four fresh perf/stability commits** (scoped copy
  barriers `7e11294`, VAD-lock rain cache `2ee84de`, 8C/16T audio
  crackling `3ab56a9`, mixer/spin yield `4d323f0`): already ported by the
  PR-merge lane (`cf48178`, `bb06bf3`, `e69738a`, `b021b7f`).
- **vodka-rdna's unique files**: antilag/fsr/ffx/fsrfg/xefg/xess are
  excluded vendor paths (it is the AMD fork); hudless is covered by
  Streamline's HUDLess; joinwake (HLE threading, title-address-bound) and
  bink (movie skipping) belong to other lanes; bcpack-tables.bin pairs
  with darling's formats only.
- **victory-bogdy's unique crate `bogdy-performance` (237 lines)**:
  two designed candidates recorded for a future session —
  (a) `FrameSummary`: real-fps and low-1%/0.1% percentile summarization
  (our frametimes.rs logs only averages);
  (b) `ResolutionController`: a GPU-time-EMA-driven dynamic resolution
  scale (0.25-1.0, ±0.02 steps, cooldown, CPU-bound guard: only lowers
  when the GPU is the bound) — a real FPS feature whose integration with
  the fork's DLSS scale (`dlss::ask_scale`) and a GPU-timestamp source
  needs its own design pass before landing.
- `crates/larp-gpu/src/host/sendprep.rs` (+6) and
  `crates/larp-gpu/src/host.rs` (+4) — the line's in-flight writes
  borrowed under the line Mutex instead of cloned out of it (sendprep's
  plan and ReadSettle::begin), from Krighz/DarlingLucia @ 25e83af
  (GPL-3.0-or-later, same license as this tree); the same commit's
  quick_weight and collection rewrites were already this tree's. Commit:
  260fc1d.
- `crates/larp-gpu/src/draw.rs` (+13) and `crates/larp-gpu/src/memory.rs`
  (+75) — the per-State `memory::ready_cached` answer reuse
  (MEMORY_GEN bumped at every copy hand-out/give-back, keyed on the
  writes demand, cleared on State::clear), from Krighz/DarlingLucia @
  17d4d8f with the @ 380a5ef corrections (their ddbc698 revert's two
  lessons) (GPL-3.0-or-later, same license as this tree). Commit:
  56db654. Also repaired the parallel lane's 3135323 clippy-gate red
  (then_some) in the same commit.

## Optimization session (Session 13, this lane — 2026-12-15/16)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `21dfeaa` | `crates/larp-gpu/src/copyback/buffers.rs` | xenia-canary `command_processor.h:215` (`kMaxReadbackBuffers` 64 / `kReadbackBufferEvictionAgeFrames` 60; Vulkan CP swap-side eviction, `vulkan_command_processor.cc:4673`) | BSD-3-Clause (idea only, no code copied) | `Kept` gains a `used` frame stamp (set at each ask and at each copy sent); `sweep_stale`, behind the next ask when the texture's buffer is gone, takes back buffers idle 60 frames with no copy in the air and one copy run — released through the same `release()` path as `forget`, remade zeroed on the next ask. Akin to Xenia's map-side age eviction, adapted to this layer's by-resource keying and ask-thread cadence |

Ledger reconciliation: the pcsx2 host-texture recycle pool and xenia arena-retention
candidates from earlier gap analyses are now superseded by the parallel lanes'
`cc55d3f` (fence-tracked recycled upload arenas for pieces) and `b4073f3` (60 s
spare-arena retention) — recorded, not re-implemented.

## Optimization session (Session 14, this lane — 2026-12-16)

The sandbox recycled between sessions: this session re-cloned the fork,
restored the toolchain (rustup 1.98.1, mingw symlinks, dxc), and re-verified
the gates before grafting. `larpcity/larp`'s source of record remains the
`heicfast/larp-archive` mirror (its main @ 9704be8d, 2,267 commits; the
backup the user asked for landed earlier this day).

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `c69ff5f` | `crates/larp-core/src/commit.rs` (new), `Cargo.toml`, `lib.rs`; `crates/larp-loader/src/{tls.rs,crash.rs}`; `crates/larp-gpu/src/{pager.rs,wcdemand.rs}`, `Cargo.toml`; `crates/larp-hle/src/modules/xmem.rs`; `crates/larp-game/src/hooks.rs`; `apps/larp/src/hooks.rs` | larpcity/larp @ `9704be8d` (#6784) | GPL-3.0-or-later | **The commit-limit survival graft, redone** (the session lost to the recycle had it local-only, unpushed). `larp_core::commit` (seqlock recorder, system figures, one message format) replaces xmem's private copy; pager gets `TakeError::CommitLimit` (counted apart, said once, starves the title's pool outside the streaming pause, drains the warm pool) and the title's `g_sys_pause_q` byte (table offset 0x744_6278); wcdemand retries refused eager commits with the lock released, marks refused ranges, credits per-range bytes exactly; xmem rate-limits 1455 warning storms to powers of two and records refusals; tls stops the near-image search at the first limit refusal; the crash report carries the refusal and the advice |
| `b99e79f` | `apps/larp/src/pieces.rs` | larpcity/larp @ `2fb9b927` (#6856) | GPL-3.0-or-later | `bvh_index_count`: zero index count when neither the packed-triangles object nor the index buffer exists (the geometry hook never reads address 0x8); packed triangles stay ahead of plain indices. Two tests ported |
| `3261856` | `crates/larp-gpu/src/host.rs` | larpcity/larp @ `a14a3780` (#6853) | GPL-3.0-or-later | The same wait decision in both builds: a wait that returns anything but `WAIT_OBJECT_0` ends the run instead of passing as satisfied, at `wait_long`, `wait_card` and the synchronous submission wait (whose non-diagnostics arm ignored the return entirely). The 5 s list dump on timeout kept |
| `71568b7` | `crates/larp-gpu/src/{byteviews.rs,descriptor/host.rs,draw.rs}` | larpcity/larp @ `93e415ba` (#6858) | GPL-3.0-or-later | Only successful buffer views publish: `byteviews::srv` writes a null view on refusal and returns the shown buffer; `raw_at` counts refusals and keeps no reference; the heap-view range and a list's table placement treat a refused view as absent; `null_buffer_view` takes the device in hand |
| `7a0861b` | `crates/larp-gpu/src/list.rs` | larpcity/larp @ `cbd731a5` (#6862) | GPL-3.0-or-later | `resolve_dispatch` validates MSAA resolves (2D, counts, subresources in range, extents fit a RECT) before recording a write; mismatched bases/extents use a bounded region clipped to both selected mips; skipped resolves counted and warned once. Seven tests ported |
| `6bbc94b` | `crates/larp-gpu/src/cardmem.rs` | larpcity/larp @ `34e3c363` (#6911) | GPL-3.0-or-later | One query, both DXGI segments; the shared (non-local) segment at 95% of its budget raises the pressure floor to the target-past level (this fork runs discrete NVIDIA adapters only, so the segment is a real second pressure); the pressure line reports both segments |
| `37d0dae` | `crates/larp-loader/src/{prepare.rs,windows.rs,lib.rs}`, `apps/larp/src/run.rs` | larpcity/larp @ `d420e192` (#6868) | GPL-3.0-or-later | `prepare_owned`: the loader takes ownership of the file's bytes so the 114.7 MB title image is read once and patched in place (the hash taken before the bytes move); the DLL loading path likewise; the virtual-HUD re-read half does not apply (no such subsystem here) |
| `f1ec19e` | `crates/larp-gpu/src/descriptor/host.rs` | (drive-by) | — | The parallel lane's `3135323` left the clippy gate red (`unnecessary_lazy_evaluations`); `then_some` repair, amended into `e492434`'s push |

Session verdicts (checked against the tree, not assumed):
- **#6859** (fence waits across deferred signal batches): absorbed by this
  fork's own fence design — `rewind_seq` + slot waiters with strict lock
  ordering already hide no reached threshold across rewinds.
- **#6916** (sharpen 0.2 default): absorbed —
  `Target::Sharpening => sharpen::ask(value.unwrap_or(0.2))` and the menu
  already name it.
- **#6873** (rebind indexed buffer views at submission): the same problem
  class is addressed by this fork's own descriptor machinery
  (publish/keep/`shows` + the #6858 refusal semantics); a full
  revalidation-architecture port (943 lines in descriptor/host.rs alone)
  is its own dedicated session.
- **#6921** (map drag let go outside the window): N/A — the world-map
  mouse subsystem (`mapmouse.rs`) was never taken by this fork.
- **#6848** (typeless no-discard hardware test): N/A — the
  `scope_hardware_test.rs` suite it fixes is not in this fork.
- **#6861** (PadHaptics resume on reconnect): deferred — this fork's
  haptics player design (start/wake on demand) differs from the source's
  session-latch design; needs a mapping pass before porting.
- **#6839** (source-only folders hiding compiled replacements): N/A —
  this fork's shader replacement reads the folder's files as bundled
  sets; it has no compiled-manifest completeness concept (`built:` list)
  for the fix's mechanism to check.
- **#6846** (heap-word reads of 4, 8 or 12 bytes): the shader-emit
  territory belongs to the graphics lane; deferred to it.
- **#6897** (Reflex frame latency from NVAPI/Streamline): deferred — this
  fork's reflex.rs diverged (Frame Warp work); the 594-line latency meter
  needs its own adaptation pass.
- **#1955** (audio buffer retention): deferred — a deep multi-part
  adaptation over this fork's evolved apu.rs/audio.rs.

- `crates/larp-gpu/src/shader_replace.rs` (+9) — the Blackwell -Od
  guard's driver range extended to 616+ (621.47 included; 621+ test
  rows), from Krighz/DarlingLucia @ 17d4d8f (GPL-3.0-or-later, same
  license as this tree). Commit: 825d187 (local; push pending token
  rotation).

## Session 19 (2026-12-16): upstream PR merges (skuza-oss/vodka)

- `crates/larp-formats/src/xma.rs` — PR #3540 (f0b70a0d): signed(0)=0 guard + zero-width frame test.
- `crates/larp-gpu/src/cardmem.rs`, `texheap.rs` — PR #3546 (c5e7414c): usable_figures zero-budget filter at LOOKS_OVER, the share/tight caches, select_block_size.
- `crates/larp-gpu/src/rootsize.rs`, `frame.rs` — PR #3547 (5d690864): stale carry cleared on window-past; test-only advance_frames.
- `launcher/src-tauri/src/process.rs`, `pcsetup.rs` — PR #3548 (5e953c2e): NvProfileAttempt {Applied, Unavailable, Failed}; exit 3 ≠ success.
- `launcher/src-tauri/src/process.rs` — PR #3567 (d4b73be1): MFG ToggleKey=45 (Insert) seed; EOL + explicit keys preserved.
- `launcher/src/shaderStats.ts`, `tests/shaderStats.test.mjs` — PR #3556 (f5d737fa): COMPILE_LIMIT (\d+) with >0 guard.
- `crates/larp-gpu/src/pipeline/make.rs` — PR #3555 (ffc65e67): HITCH_PSO_WAIT at the budgeted wait and wait_lasting.
- `crates/larp-gpu/src/dlssfg.rs` — PR #3542 (663212d4): pacer spawn result checked before publishing presenting state.
- `crates/larp-hle/.../mnk.rs`, `launcher/src/controls.ts`, 13 locales — PR #3565 (982f6fd6): "View (Controller)" label.
- `apps/larp/src/subrender.rs` — PR #3543 (964e563a + 42b0b6c7, cherry-picked): mirror filter weights preserved across split lighting passes; mirror helpers verified as ByteChecks before split install.
- `apps/larp/src/translate/prepare.rs` — fork's own repair (c97bbbb5): five stale scan() test call sites (pre-existing since v0.7.1).
All upstream PR content is GPL-compatible with this tree (same project lineage). #3560 excluded: AMD/Intel upscaler naming, out of platform scope.

## Optimization session (2026-12-16, perf/memory lane — this session)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `4459e3d` | `crates/larp-gpu/src/cardmem.rs` | vodka #2669 (refs #2503/#2654/#2883) | GPL-3.0-or-later (same lineage) | `Pressure` gains `refused_level`; the `level==floor` hold gets an exception — a floor the card alone holds above `refused_level.max(2)` (the levels 3/4 that thin the *nearest* band) accumulates the calm and unwinds after it, down to the card's floor 2. The PR's full-pool hold was this tree's to adapt: larp #6865 took the full-pool hold out of the calm test, so `refused_level`'s only work is the floor-branch exception. Fixes the #2883 class: a session whose card stays past its budget no longer spends its last hour at level 4 with the near band blurred for good. New test `card_only_near_band_thinning_unwinds_with_a_full_pool`; step semantics verified against the full existing suite shape by exhaustive mirror before compile |
| `d784a77` | `crates/larp-gpu/src/list/thin.rs` | vodka #2817 (refs #1896/#2761/#2814) | GPL-3.0-or-later (same lineage) | `retire_back` at the final `Recording` drop: the queue-borrow pins go; an untaken back's payload (uploads, earlier parts, gate, dynamic slots via `state.tables_done()`) is discarded and its host released outside the pool lock; the back pool is picked by the host's own type on return and taken by a plain `pop` — the old per-candidate `recording()` scan under the pool lock is gone. A hostless back is never pooled. Fixes the idle-backs VRAM creep. Both portable tests ported (pins vs queued work, payload discard); the ignore-marked D3D12 reopen test is CI's to run |

### #539 (45 ms/frame card waits in the hospital cutscene) — root-cause analysis, deferred as needing hardware validation

Read the full issue, its comment evidence, and the relay code path twice. The wait is the
**synchronous-submission settle** (`Host::submit`'s `!submit.late` arm → `settle` →
`relay_wait` until `line.line.is_empty()`), not the flight-cap wait (LATE_MOST 256 is never
hit at 1800-6500 draws/frame). The cutscene runs a *deferred* submission every frame that
reads a range a flight's shaders may write (`late_blocked` → WHY_READ) — and the reporter's
own numbers show fewer draws did not make it faster, which is the signature of the settle
waiting for the *card's* outstanding work, not for the CPU's. The correct fix direction
(narrow the WHY_READ settle to the flights that declared the read range, as `blocked_by(..,
false)` already tries) is a behavior change on the title-visible write path that the
reporter's 12-14 fps repro must validate — not something to land blind from a sandbox with
no GPU. Tracked for the next session with this analysis; the reporter offered full logs.

## Session 20 — 2026-12-17: the upstream tail's completion sweep (this lane)

| Fork commit | Source | Mode |
|---|---|---|
| `2047212` | larp #6889 (`82638cdb`) | adapted (Back carries the source; the Drop's first-copy removal moves before `made.take()`; ownership test on real D3D12 with child-process isolation) |
| `c6d66b1` | larp #6869 (`7137b9c9`) | adapted (streamline::resizing returns the verdict; this fork replaces its presenter only at window loss, so the defer gates the ResizeBuffers path) |
| `e503b24` | larp #6861 (`4a1da8f8`) | adapted (PLAYER_STARTED Mutex latch + PlayerExit unwind guard + generation-checked Capture; both reconnect tests ported with the child-process idiom) |
| `f4aa3f1` | larp #1955 (`0eae07b8`) | adapted (the restart semantics and channel buckets; the audio.rs VoiceBuffers pool and FTZ/DAZ sharing surveyed as already-carried — this graft carries the missing halves) |

Sweep verdicts against the tree: #6905 already-carried (read_payload
probe byte + once-warnings + boundary tests), #6855 already-carried
(PendingUploads + its test), #6870/#6857 N/A (no hud_layout), #6886 N/A
(no world-load marking; make.rs is this fork's selective-startup design),
#6915 N/A (upstream docs not carried), #6785 N/A (no safe-mode), #6872
declined (sendprep is this fork's Call/REPORT design; no frame-report
tools), #6873/#6887/#6864+#6897 deferred-designed (cross-lineage
architecture passes, per the standing session-F verdicts).

## Session 21 (2026-12-17) — PR & issue lane, second pass (5 unique PRs + the race reconciliation)

Ran the same newest-PRs-first directive in parallel with the lane that
recorded itself as sessions 19/20/I; the rebase onto their head (e0cc98b)
resolved the overlap — eight of this session's merges were duplicates of
their landings and were dropped at rebase with marker verification first
(their SHAs stand); five landed here. Full analysis in
docs/UPSTREAM_SESSION_2026-12-17.md + docs/UPSTREAM_TRIAGE_2026-12-17.md.

Unique landings (all from skuza-oss/vodka, GPL-3.0, same license as this tree):

- 84aacf9: vodka #3521 (2fe4f55) whole — pager elastic step-down past the
  card target; vendor-neutral VRAM policy (upstream reporters AMD).
- c8a4e3f: vodka #3535 (876d3c09) whole — launcher/vite.config.ts postcss
  isolation; closes vodka #3515.
- 9784ef0: vodka #3449 (fa2a0900, the #2259 content, + 0d9d3a91) onto
  byte-identical by_hash blobs — TemporalResolve1_Alpha patches 15->24
  (car-window squares).
- a081940: vodka #3493 (69811568) adapted — PC Setup rejects zero-byte
  startup files; the bundled #3314 CI prereqs and linux/tests dropped with
  cause.
- 99f23cc: vodka #3495 (e700a4e6) port — HDR10 fallback reasons in F10 +
  .gitattributes eol=lf; TEMP-fixture hunks dropped with cause.
- be61cc6: vodka #3565 locale-value alignment only (12 lines to the PR's
  verbatim translated strings, over the parallel lane's f0d497b landing) —
  not counted as a merge.
- 3a4f607: MSRV declaration corrected 1.88 -> 1.89 — apps/larp/build.rs's
  std::fs::File::lock (stable 1.89) predates this session, so the declared
  1.88 was unbuildable and clippy 1.98's incompatible_msrv failed
  -D warnings. Fork infrastructure; not an upstream PR.

Landed by the parallel lane during the race (verified by marker before my
duplicates were dropped): #3547 (5227824), #3548 (543caf8), #3567 (13b102c),
#3556 (498ae1d), #3555 (f881abc), #3543 (4fd24c5 + ebed982), #3565
(f0d497b), #3540 (d7557ea — including the frame-level zero-width test this
lane had dropped), #3546 (06645fd), #3542 (e52ae67, taken vendor-neutrally
where this lane had excluded the FSR framing — verdict corrected), and the
#3028 five-call-site test repair (ae23e8d), which this session had also
re-landed independently (dropped as a duplicate at rebase).

Issue dispositions: 25 (5 excluded-platform, 2 not-a-code-bug, 1
already-fixed, 3 fixed-by-merge, 1 deferred-with-map, 13 in-diagnosis with
named missing data); evidence cached under /home/z/my-project/upstream-work/diffs/.

## Session 22 (2026-12-16, cross-project borrow lane)

Reference repos cloned to `refs/` (read-only): larp-more-better
(gtahub.st, single-commit snapshot), Legend (github.com/fixafail/Legend,
GPL-3.0-or-later, 1536 commits), larpcity (git.larpcity.xyz,
GPL-3.0-or-later, 2294 commits).

- `d5702ff` — lmb #9's root cause, fixed: the DLSS jitter phase count
  (ceil + 16-phase floor, after the NVIDIA DLSS Programming Guide and
  Legend 0f66450/cc1a33f) and the exposure feature key (title texture
  wins; `use_auto_exposure`, strict key, `LARP_DLSS_AUTO_EXPOSURE` /
  `LARP_UPSCALER_AUTO_EXPOSURE` overrides; after Legend 3e8ae91 "G02",
  sov87 #248, RicerBoy/DropItLikeItsHot 3cce948 — all
  GPL-3.0-or-later, same lineage). Preset default stays K per this
  fork's transformer mandate.
- `da0f127` — vodka #3633 adapted: our `(cpus/2).clamp(2,8)` pool cap
  becomes 6 (8C/16T runs 8 recorders + 6 translators).
- `d2c588b` — vodka #3624 ported: VirtualFree + SITES.pop on a failed
  detour install.
- `84b5088` — vodka #3635 ported: the ubfe constant folder guards with
  `(0..32).contains` so a sign-extended negative offset never folds.
- `515942c` — Legend d1b2ab5 (G09) adapted onto our
  shaders/replace/sun_leaf_alpha.hlsli: GetDimensions-bounded stream
  reads, absent (0) instead of clamped garbage; shipped .dxil unaffected
  until rebuilt.
- Verified already-absorbed (no new commit): larpcity c5f9a1d1a
  (meshlet decode bounds-check + NaN/Inf vertex sanitize before BLAS)
  is present in rt.rs.
- Excluded by scope: vodka #3636 (FSR frame generation present queue),
  #3620 (Linux CI artifact), larpcity daa8e617b (Intel Arc).

## Session 23 (2026-12-17, upstream v0.7.6 absorption + race reconciliation + CI repair)

Upstream: skuza-oss/vodka @ `0f331e0` (v0.7.6, GPL-3.0-or-later, this
fork's own upstream — same lineage). Absorption wave landed on main as
`c449d9a..0a7f913`:

- `19c68e6` (#1896 driving-stalls core) — raced with the parallel lane
  (their `f2294c2` landed first; this lane's twin dropped at rebase).
  Contributions kept from this lane's port: the `usable_figures`
  zero-budget sanitizer merged with the lane's #3546 adaptation, and the
  watchdog-feed union (same-frames counter + long-compile notification).
- `b3fd722` (promoted-stage placeholder cache poisoning) — `993cf35`:
  the fork's weather-count machinery and taken-SRV wrapper kept whole
  beside upstream's `bind_promoted_held`/`finish`; the lane's 64-set
  MRU sizing kept, b3fd722's 32 dropped.
- `90aeb8f` (DLSS SR released under steady RR on <=10 GiB) — raced with
  the lane's `ecc6435`; this lane's twin dropped. The advisor-only API
  (`advisor.rs`, `active_preset`, `output_size`) not carried.
- `a40d8cf` (DXCache warm-map + bounded non-cull PSO waits) — `56db39c`,
  with `wait_until_ready` absorbing the fork's `skips_new` lazy path.
- `8080459` (ultrawide alloc_near below the image, vodka #2830) — `5a46c64`.
- `db5079b` (#416 SMT/hybrid audio placement, EcoQoS, opt-in MMCSS) —
  `e9e9e1a`, the fork's preload-placement block ahead of `select_cores()`.
- `bf7b00e` (LARP_THIN_STREAM_YIELD opt-in after VIrage A/B) — `07e281e`.
- `1280548` (sun-tile guard across vendors, build-id log, prerelease
  gate) — `c449d9a`; byte-identical on this NVIDIA-only fork.
- CI repairs: `0a7f913` (dlss Disabled-backoff test setup + the query
  warmup test restored to upstream 3f1f5ef's own contract) and the
  replay-leftover fixups `53bf190`/`f61cce4` at each rebase.
- Excluded by scope: upstream's AMD/Intel sun-tile translation variants,
  FSR/XeSS paths, the Wine/vkd3d allocator-retirement default (the
  mechanism stays, explicit-only), the Linux launcher, the Perf Alerts
  advisor overlay, and everything else listed in CHANGELOG 0.7.6's
  "Not carried" section.

## Session 24 (2026-12-17, DLSS-fidelity + crash/stability lane)

Upstream merges (vodka → this fork, GPL-3.0-or-later, same lineage;
all kept/dropped decisions in docs/UPSTREAM_SESSION_2026-12-17B.md):
- #3533 (head 50bb446) XMemVirtualAlloc own-memory give-back — whole,
  adapted into our reworked XMemVirtualAlloc tail (pre-`at` return).
- #3402 (head 4e7c026, switchboy's #1428 re-host) frame_batch_take SEH
  guard — whole module verbatim; the enable call lives outside our
  LARP_PARACHUTE_GUARD env gate (self-gated by hash + bytes).
- #3575 (head 1a6256e) MEMORY_SOURCE refcount — test-only: our guard
  was already byte-identical to the PR head (verified); test pins it.
- #3593 (head 666e17c) move_data rollback — whole; clippy -D bar
  adaptations (usize cast, &mut [u8], _new) documented in the commit.
- #3569 (head af8ec34, refs #3566) NR VRAM retry — whole, on our
  cardmem::fresh_figures() admission path (the #3464 graft).

Cross-project re-implementations (fixafail/Legend, GPL-3.0-or-later,
same lineage; per the lmb #9 directive, picked from
upstream-work/LEGEND_DLSS_REPORT.md's borrow list):
- 3e8ae91/4f66450 (exposure policy) — the lane's 156149b stands; this
  lane's unique deltas: strict feature key, first-dispatch reset
  (evaluate_with_history last==0 arm + the history test's first-row
  correction), exposure_policy_and_feature_key test.
- cc1a33f (jitter floor) — dropped at rebase: the lane's 9f34653 is
  semantically identical (ceil 8·ratio² .max(16), same test values).
- cc1a33f + 823a7ad (preset Auto(0) + validated parse) — whole, with
  the launcher choice relabelled to 'Auto (NVIDIA default)'.
- 7f1a213 / d9259d4 / cc1a33f (jitter trim, LARP_UPSCALER=0, unified
  project id) — whole trio with the two new tests.
- cc1a33f (two-phase NGX teardown) — re-implemented onto our structures:
  Shutdown1 optional export, OwnedCommonInfo (no Box::leak), EvalGuard
  in the RR/SR list holds, LIVE_FEATURES weak registry, Feature::
  release_locked idempotent, host::wait_graphics_idle_for_shutdown,
  lib shutdown_nvidia, lifecycle end() call. The FG-drain half is not
  needed: our FG is Streamline-transport with its own two-phase
  slShutdown (c6d66b1).

Race reconciliation: sessions 22/J/23's 44-commit wave rebased twice
(1bb3c0b → 4499b76); duplicates deleted with marker verification
(their SHAs stand: 156149b, 9f34653, the G03/G05/G06 set), unique
deltas preserved; the full workspace win-target --tests + launcher tsc
green before each push.

## Session 25 (2026-12-17, wave-2 absorption + fork-side root causes + the main-red chain)

Upstream: skuza-oss/vodka @ 0f331e0 (GPL-3.0-or-later, same lineage);
larp-more-better v0.6.2 (git.gtahub.st single-commit snapshot,
GPL-3.0-or-later, same lineage). Landed on main as the fast-forward
`6f6c867..3e6fcf0` (PR #2 closed with it).

- `33066e6` — vodka `0f331e0` whole (pressure-gated VRAM alerts, 180 s
  cooldown, context-aware hints, `LARP_VIEW_STRIPES` manifest),
  **unioned with the lane's own RT-fit diagnosis** (77f5457): VramFix
  gains RayTracing with the highest priority; the lane's strings kept
  verbatim for it; their 912 test's arithmetic repaired to the merged
  thresholds. Footer keeps this fork's Picture-page path.
- `1add46c` + `24d07c4` — vodka #3461 (8360875 + the 498d54a mojibake
  repair) whole per the session-21 split: the #3307/#3314 linux/tar CI
  prerequisites dropped with cause.
- `c48f71a..8f65594` — vodka #3445 whole (ed1bdbf, 9b5fd64, 098a767,
  680dcdf, d6c8af9, cf152dc): the DXC-switch DXIL rebuild stamp,
  adapted onto the fork's view-heap dual-variant build machinery; the
  two v072 pins recomputed for this fork's tree by a harness validated
  byte-exact against the fork's own 55dde58-era digest — which proved
  the pin stale since 515942c and restores `replacement_inputs` to
  green.
- `f7d9da7` — larp-more-better v0.6.2 `trim_if_needed`, adapted (the
  1 Hz kept-mip trim with no release; #1445/#1687's class). lmb's mip
  precreate verified already-present in richer form (made_ahead
  creation pool) — not re-ported, recorded as a regression risk.
- `3e6fcf0` — vodka #2897's discriminator: release-build flight naming
  at the 5 s mark and at the bound, each unfinished flight with its
  queue fence's completed value against the awaited value (lost signal
  vs stuck GPU).
- Raced and adopted (their SHAs stand; my twins dropped at rebase with
  marker verification): #3533 (b297818), #3569 (6e6ae3f), #3402
  (e336afc), the drs repair (5f507aa), the world_drawn_for re-export
  (c008131), the MappedCache allow-dead (242ae4b). Kept only the
  fork-tail they did not carry: the nr status lines' FSR/XeSS removal.
- The main-red chain repaired: the orphaned test_sampler_heap, the
  barriers writer-sync intent variable, rain.rs's un-gated `mod tests`
  (the release-build red of run 49902068784), the texevents
  diagnostics-feature import. No new third-party files;
  THIRD_PARTY_LICENSES unchanged.
## Session 22 (2026-12-17) — issue lane, log-first pass (3 PR ports + 3 fork fixes)

| Commit | Source | License | Taken / dropped |
|---|---|---|---|
| 60d24fa | skuza-oss/vodka PR #3217 (head diff) | GPL-3.0-or-later (same family) | Whole PR: guard statics + env gate + installer + test in apps/larp/src/hooks.rs, run.rs call, larp-game InstanceList entry (title+0x25E_6310, 0x940_BFF0..0x957_F170), manifest RUNTIME_ONLY. Nothing dropped. |
| b43b603 | skuza-oss/vodka PR #3402 (head diff) | GPL-3.0-or-later (same family) | Whole PR: frame_batch_take.rs as written (retail-image byte check, 5 s wait), crash.rs BREAKPOINT branch, run.rs enable, lib.rs export. Nothing dropped. |
| 1bdc385 | skuza-oss/vodka PR #2557 (head diff) | GPL-3.0-or-later (same family) | Whole PR: MIN_MEMORY_BUDGET_MB=512, load-time migration, validate message, config test; controls.ts min/description kept this fork's wording + the PR's floor; 13 locale catalogs carry the reworded English keys (this fork's localization convention). Nothing dropped. |
| 944c306 | fork-authored (vodka #2067 root-caused) | — | Bounds-checked mk() walk + overflow handoff + regression test at the exact reported panic site (structure.rs:311). The trigger class (commit exhaustion) is already guarded by the absorbed memory wave. |
| b91d114 | fork-authored (vodka #2490 root-caused) | — | allowed_update_url takes the mirror's 302 asset host (lucia.st) with a naming comment; allow-list test gains redirect-target + look-alike cases. SHA256 + Ed25519 release-signature verification unchanged. |

New third-party files: none. (The sixth commit of this lane, the thin-yield opt-in restoration, was dropped at the race rebase as a true duplicate of the parallel lane's 07e281e — same opt_in_flag, same VIrage A/B comment, same test assertions; substance verified before dropping.)

## Session 23 (2026-12-17, reference-borrow lane II — new repos)

Reference repos: GimzzyLarp (git.gtahub.st/gimzzy/GimzzyLarp,
GPL-3.0-or-later, same lineage, 410 commits) and XSEmu
(github.com/zortos293/XSEmu, independent codebase, core discontinued
2026-12-07) cloned under refs/ and audited with parallel read-only
agents.

- `a98379c` — Gimzzy af0a142 (larp #6864) ported: Reflex markers move
  to where each thing happens — SubmitEnd when the present copy list is
  sent, Present markers bracketing only the swap chain's Present call,
  and a late-close path for presents that never reach their call.
- `096c651` — Gimzzy 63dc7d6 ported: layouts of freed alias-pool
  reservations now evict their heaps once in-flight submissions run
  (~500 MB reclaimed per upscaler/mode change on 8 GB cards).
- `1e7b731` — vodka #3698 ported: a NaN title MipLODBias is normalised
  before CreateSampler so the verdict matches the sampler.
- Verified already-absorbed (no commit): Gimzzy 5c5010e, 7d8f6ea,
  ba56d46, d66e317, 12582e3; Legend 61ad5b8.
- Deferred with reasons: vodka #3699 (mixed; its StandIn is an AMD
  driver workaround — excluded path), #3691 (FG pacing, 387 lines),
  Legend 2913e33 (q3_guard.rs absent here), d382253 (2.6k-line
  replacement shader, needs on-title validation).

## Session 26 (2026-12-17): issue+PR lane

- `crates/larp-gpu/src/mip_bias.rs` — vodka PR #3698 (fe2e96ea): NaN MipLODBias normalised at the verdict (the 0-offset NaN reached CreateSampler as-is). Raced the K lane's `1e7b731`; the code-level duplicate was reconciled by `412bccb` (the NaN-bias test exists once) — the ledger counts the PR once.
- `apps/larp/src/mods.rs` — vodka PR #3692: host_done dedup + failed-host retry across folders; two tests.
- `crates/larp-hle/src/modules/gameinput/mnk.rs`, `native_actions.rs` — vodka PR #3702: the wheel notch's free time is at least the late poll's ms+1 (both generators).
- `crates/larp-gpu/src/rt.rs` — vodka PR #3687 base half: live_slab_capacity(total, pressure) — 2 MiB / 1 MiB / 512 KiB by streaming level; the PR's own cursor-sweep half rides on unmerged upstream machinery (deferred, noted).
- `crates/larp-gpu/src/rt.rs` — issue #3623 (+#3262/#2845 class): EMPTY_TLAS OnceLock + structure()'s None path binds the empty top level below tier 1.1 instead of dropping dispatches.
- `crates/larp-game/src/settings.rs` — one-line clippy repair of peer lane's 154becc.
- #3573/#3250: forensic dispositions in docs/UPSTREAM_TRIAGE_ISSUES_2026-12-17_22.md (no code — no safe fix without image bytes / upstream delta; documented for the owning lanes).

## Session 27 (2026-12-17): launcher-red-repair + queued-PR lane

| Commit | Source | License | Taken / dropped / adapted |
|---|---|---|---|
| 228cc7b (rebased) | fork-authored repair of the b90fa72/5882a08 half-ports | — | The upstream-dropped launcher files (state/shell/paths/persistence/render/graphics-presets, pages/, src-tauri diagnostics.rs + platform/ incl. platform/linux) deleted whole — unreachable from this fork's main.ts entry and carrying the excluded Linux launcher surface. vram-fit.ts kept and wired live for the first time through the new fit-host.ts boundary (the channel's own budget.test.mjs VM contract unchanged); the masked `state.definitions` slider crash (ReferenceError on the first FOV/HDR/percentage slider save in the shipped bundle, hidden by the VM harness's `const state = globalThis` shim) fixed to the fork's own definitions map. config_fit Tauri command + facts-bar line + hint/meter complete the GPU-arch wave's feature natively. budget.ts/linux blocks stripped (excluded platform). |
| 45a33ec (rebased) | skuza-oss/vodka PR #3438 + PR #3512 (head diffs) | GPL-3.0-or-later (same family) | #3438 whole (preparation_checkpoint + primary_exception, collapsed onto this fork's flat process.rs; upstream's runner wiring adapted to the existing output.note path). #3512 whole (WHEA_IDS 18/19/47, wevtutil XML query, whea_check into run_checks, hardware_error_hint riding `.or` after archive_hint, diagnose_exit 3-tuple); 13 locale catalogs carry upstream's own translations; backend-text formattedMessages entry; the linux platform stub dropped with the platform. |
| 255d6b7 (rebased) | skuza-oss/vodka PR #3492 (head diff) | GPL-3.0-or-later (same family) | Engine half whole: adapter_ids captured at creation, append_removal_reason/failure_header, fail() reworked (Aftermath wait and debug-layer message preserved). Launcher half adapted to the flat process.rs: removal_name factoring + the removed_hr= prefix parse + DXGI_ERROR_DRIVER_INTERNAL_ERROR (0x887A0020) named; the Play notice refine regex + localization test pin it across all catalogs. Upstream's crash-card serialization does not apply (this launcher has no crash card; the notice line is the user surface). nr/runtime.rs local_fixture + ci-dxc.ps1 + .gitattributes were already carried by this fork's #3445 port (verified); shortcut.rs/linux tests dropped with their platforms. |
| 5f4b6d6 (rebased) | fork-authored CI repair | — | The Legend scalar-load port's unused test imports trimmed (larp-shader buffer_tests) — -D warnings test-lane red repair. |
| f6b171f (rebased) | fork-authored (#3541's Geometry class) | — | The pieces' whole-buffer retirement answers card tightness: 5 s → 1.5 s while cardmem figures' used + reserve reach the target (the kept-mip trim's own tightness), with the branch pinned by unit test. |
| 03cc02b (rebased) | fork-authored (16B's lost a7da2b4 recovered) | — | 25 runtime-only knobs registered on the warm manifest, every one re-verified by its read site; the manifest otherwise hashes every unregistered LARP_* var, so one pacing A/B cost a full pipeline recompile. |
| cea8cad (rebased) | VictoryX-dev/Revive #149 6372f99's no-guess discipline, adapted (16B's lost 3ec1d08) | GPL-3.0-or-later (same lineage) | frame_report.py: frame-weighted fps, ten-frame-bucket 1%/0.1% lows (n/a below, never a guess), nearest-rank median/d95/max, fgcadence's hitch definition, 250 ms stalls, --compare A/B table; 12 unittest cases. |
| 0e3a4bf (rebased) | vodka-rdna f48ed06's launcher half, adapted (16B's lost db849fe) | GPL-3.0-or-later (same family tree) | The safe start: a Play ending in the device-removed family writes safe-next-start; the next Play takes it at read and runs LARP_FRAME_GENERATION=off for that one start, telling the player. Near misses never arm it; the once-only take is the delete itself. The AMD Anti-Lag half stays out with the platform. |
| 73f3d10 (rebased) | vodka-rdna f48ed06's preload ceiling, adapted (16B's lost 164cbb0) | GPL-3.0-or-later (same family tree) | The drawn keep-list stops at six tenths of the card's budget (the copies place under four fifths), with the resume interlock requiring both RAM and card to clear; preload_card_stopped counts on all three progress lines; the algebra pinned at the exact byte. |
| 5132754→a40307b | fork-authored (16B's lost b33a54d recovered) | — | The crash-dump activation: LARP_LOG_FILE + LARP_CRASH_DUMP_DIR set per run (separate play/shaders logs the runtime truncates per start), the dump folder pruned to the newest five, a failed run that wrote one names it, both variables join the managed keys; the note in all 13 locales. |

New third-party files: none. hardware.rs/architecture() and vram_bytes/logical_cores field exposure repair the never-compiled src-tauri state (the launcher crate sits outside the cargo workspace, so no CI lane had compiled it since b90fa72).

## Session 28 (2026-12-17F, issue lane continuation)

| Commit | Source | License | Taken / dropped | Validation |
|---|---|---|---|---|
| a12774a fix(rt): the title-made structure blocks answer the empty structure | fork-authored (root cause from vodka #3262/#2845/#3669's logs; the parachute_guard/language_guard patterns referenced for shape only) | GPL-3.0 (ours) | zero_unbuilt() zeroes the two title-made fallbacks of block(); LARP_RT_ZERO_UNBUILT=0 opt-out; three regression tests. Nothing taken from upstream; the 747eec1 empty-TLAS drop distinction documented in walks_unbuilt | win-target --tests + clippy -p larp-gpu --lib clean; on-hardware A/B on tier-0/1.0 GPUs is the residual |
| 279d01b fix(gpu): the D3D12 background pool stands down on its own under frame generation | fork-authored on top of fork c05c9ce (vodka #3641's crashes.log + #3464's measured A/B) | GPL-3.0 (ours) | stand_down_background() factored out of the env branch; the DLSS-G and MVFG on-transitions call it once per process; LARP_D3D12_BACKGROUND=on opt-out, =off as before. Nothing taken from upstream | win-target --tests + clippy clean; the env rule's test in the Windows CI lane |
| 116e15b fix(gpu): the DiffusionInScattering and TrailMapBlit indirect passes split past the group limit | fork list-extension (root cause + hashes from vodka #2652's refreshed thread: mirjomi's 65,536x1x1 measurement, CoverRat's resolution math) | GPL-3.0 (ours) | three hashes join OVER (0f303afc7d91c03a, 1a90e86251be0059, 731a39171b568298); safe by construction (bound_split only runs when the pipeline declares USER_GROUP_BASE); split never clamp | win-target --tests + clippy clean; OVER's sorted invariant verified; the #2652 4K DLSS-Q A/B is the residual |
| (dropped at rebase) fix(launcher): repair the pushed-red surface | this lane's duplicate of session 27/K's 9b1a3a6 + 362d2fc + the fit-host.ts mount | — | their launcher repair is the superset (same orphan cut, same linux strip, Hardware's arch field fixed, plus the native vram-fit mount this lane had queued); substance verified line-by-line before dropping | their tree green (tsc 0, 123/123, src-tauri compiled); combined tree re-validated here |

Ledger provenance: master_ledger23.json = master_ledger22.json + the eight
23B waves (review23/W23*.json) reconciled with platform-evidence precedence;
209 new dispositions, 7 upgrades, 39 re-verifications. Evidence quotes
per-record; the wave JSONs carry the full cluster root causes.

## Session 29 (2026-12-17, perf + UI lane)

- `8945fe6` (UI): rainFix toggle wired to LARP_RAIN_FIX (process.rs +
  MANAGED_LARP_ENV_KEYS); 19 dead Linux/Proton/Wine/vkd3d/FSR-runtime
  locale keys removed from all 13 locales (verified unreferenced).
- `4cbf638` (perf, larpcity eeac34170): new crates/larp-gpu/src/arch.rs
  (adapter-name DXGI classification, Blackwell/Ada/AmpereTuring/Other,
  GPL-3.0-or-later same lineage); DLSS preset auto -> K (transformer) on
  RTX 20/30 (no FP8 tensor math: K faster than M there); Ada+ keeps
  NVIDIA's per-mode 0; explicit LARP_DLSS_PRESET still wins.
- `965c568` (perf, larpcity 8f9c7e96b): system commit guard reads
  GlobalMemoryStatusEx instead of K32GetPerformanceInfo (same two
  numbers, no per-process walk: ~4 ms saved per pipeline creation).
- `5937c2f` (perf, larpcity 245c7f9d2): BLAS updates take the full
  build's kept decoded index buffers (Kept, bounded map, same_decodes
  guard) instead of re-decoding and re-uploading them per update.
- `f1a93f8` (perf, larpcity 3c9c2d918): warm-manifest identity stops
  re-hashing LARP_HOST_FLOAT / LARP_HOST_NVIDIA raw spellings (already
  represented resolved); avoids needless manifest invalidation.
## Session 29-H (2026-12-17, mesh-shader + borrow-queue lane)

- **Legend b70d16f** (signature rows keep declaration order;
  LowBacon/NonbigR 13c8a6b1 documented the stable sort) → 839c294,
  local re-application: identical `signature()` shape, upstream
  regression test carried whole.
- **Legend 1b44365** (unread linear pixel input follows its flat row
  sibling) → b178aac, applied as written on the matching `finish()`.
- **Legend fc9bb4c / eba0bf2 / bccb2f0** — verified-in-tree /
  verified-in-tree / deferred-offline-only (the session doc's table has
  the file-level evidence: link_mesh/link_pixel/packed_shifts/
  coalesce_raw_loads/keptagain-class mesh plan machinery).
- **Legend 791bc32** (GTALAB vodka #3280/#4418 class: NGX feature
  refusal gives DLSS FG up for the run) → f77c97a, adapted: consecutive
  per-present Streamline refusals replace Legend's NGX result-code gate
  (this fork's path surfaces no code distinction); same give-up, menu
  and log semantics.
- **Legend 278c845** (gtahub #5673: GRAPHICS queue + Present
  serialization, nvwgf2umx crash class of vodka #4785/#2568) → 56c4056,
  adapted onto the fork's `residency::execute` wrapper, send/send_groups,
  the tiles send and both Present sites; the concurrency test carried
  whole.
- **vodka #3250** — 08796ee: the subrender LPT lost-wakeup window
  (deferred SetEvents with no flush path) closed; the title-internal
  priority/EcoQoS half stays in-diagnosis with the symbolication table
  in the session doc.
- **vodka PR #3683** — EXCLUDED-AMD: RX 7000 hang workaround,
  off-by-default upstream, unproven there; no NVIDIA-side evidence.
- **lmb gtahub / larpcity open issues** — 30 + 50 dispositioned against
  this tree (the session doc's two paragraphs); the AMER perf
  candidates (#6358/#6357/#6356/#6355) all verified already-in-tree
  with file-level cites.

## Session N (2026-12-18, graphics/stutter lane — session L continuation)

- **vodka f95c0ab** (SplitMix64 texture-reader sharding, RDNA #99's
  vendor-neutral mechanism + lock-free paged RangeSet for WC/coherent
  heaps) → 719b8cd, taken whole and byte-equivalent to upstream's stat
  (466+/68-): texevents.rs shard_index finalizer + the shard spread /
  drain-fallback / worker-panic test set; regions.rs Page/RangeSet and
  the WC_HEAPS/COHERENT conversion with the six reservation-set tests
  (labels oracle, page boundaries, torn-slot readers, poison recovery,
  concurrent prefixes). The RDNA-gated default was NOT taken (the
  mechanism is vendor-neutral; our NVIDIA-only pool enables it
  unconditionally). Upstream issue reference is provenance only.
- **Issue dispositions**: #3763 (the "39 fps on RTX 3070" question —
  answered with the changelog benchmarks' exact configs and the
  reporter's 3060/617/720p/no-FG deltas; not-a-code-bug), #3752
  (CPU-100% primary thread: v0.7.7 PGO fix-family direction +
  larp.log request), #3753 (duplicate of #3752, same text same
  account).
- **Deferred with divergence maps** (record book section "DIVERGENCE
  MAPS"): a88725f, 0e53bc9 (split rules recorded), 658fe2e, f87f5a6,
  a635166. The a88725f vendor.rs half was landed during the session
  and then REVERTED — compact_prebuilt_rt without its rt.rs engine
  would be an inert knob that lies to the user.

## Session 30 (2026-12-17, issue-fix lane)

- `8c93878`: the heapwide marker — build.rs writes `<name>.heapwide`
  only for view_heap_layout sources; the loader gates the wide refusal
  on needs_wide (File field) and the guarded set agrees. Corrects the
  racing lane's 9125d63 (whose base.heap gate was wrong for all four
  layout sources: none declares `heap` in .views).
- `47bf609` (vodka #3817): a creation the cache lists as made that
  fails now logs one error per key with the cache-clear advice.
- `51664d7` (vodka #3825, #3829): a staged shader-replace folder whose
  top-level bytes equal its wide variant's (the 0.7.7.0 flat-staging
  fault) is refused at load, both heaps; the translation runs with
  correct bindings instead of wrong view slots (white-square particles,
  edge/fog squares).
- `1204bc8` (vodka PR #3802, head 421d15ef309b, ported; issues
  #3166/#3594/#3783): the title's 20,000-record pool raised to 40,000
  in its region's unused tail after layout, and a full pool returns the
  none-record + memory of ours instead of writing address 0. LARP_RECORD_POOL
  tunes (runtime-only in the manifest identity).
- `8489ec3` (vodka #3823): the RR fallback log is count-gated (first,
  first per reason, powers of two) instead of re-firing on every reason
  flip (~60/frame in the report).

## Session agent2-day2 (2026-12-20, day-2 upstream port lane — vodka Dec-18 CET wave)

Upstream commits are vodka main-line commits dated 2026-12-18 CET (the
v0.7.8-beta.4 → v0.8.0-rc.2 wave); per-commit detail in
todo/agent/assigned-2/ROADMAP.md and WORKLOG.md.

- `4a34f478` (vodka 0ed001f0): `clamp_into_at` flushes pending barriers
  before recording the indirect clamp — the clamp reads GPU-written
  arguments and counts, and our barriers machinery (session 25's scoped
  sync) already carried the flush primitive this call sites lacked.
- `46810ff3` (vodka 65c272da, #4020): `read_levels` gains the
  `!r.shown_whole` disjunct — a failed growth or a partial first upload
  can leave the shown texture coarser than the target, and only a
  complete unshifted 2D read repairs it at the expected base; the two
  allocation tests ride along.
- `d997562b` (vodka e4cf5402, #4160): comparison samplers are identified
  by the filter's reduction bits alone — CreateSamplerX maps an ordinary
  filter with an unused ALWAYS comparison function, which the old
  `ComparisonFunc != NEVER` test misread as comparison. The fork's
  #3698 NaN-bias test kept beside upstream's two new ones.
- `5f038b94` (vodka 9d732b47): `title_window` prefers windows that carry
  the HLE `larp.wndproc` property, falls back to plausible game windows
  only while the title made none — native mod overlays/trainers (#3989)
  no longer win the swap-chain race.
- `8d0b89bc` (vodka 8824de09): dstorage's failed zlib reads retry without
  the Windows file cache in the loop (the #2878 read-failure family).
- `4fbbd496` (vodka 6a180282, adapted): the DXR committed-triangle and
  instance getters read only on traced lanes behind a
  COMMITTED_TRIANGLE_HIT phi-join (`Shader::committed_record`) — the
  fork's ray_query_stub (GTX 16-series, #1407) early-return kept ahead of
  it. The v072 translator pin recomputed for the fork tree
  (`d18c8a6a…`), repairing the stale v0.7.3-era pin that had been red
  since the FP16 sources() additions; algorithm validated by reproducing
  the last-good pin (`84489667…` on 66cc429b's tree) byte-identically.
  Test fixture reshaped for the NVIDIA-only fork (upstream's
  amd-rdna2/amd-rdna4/amd-wine subprocess profile matrix dropped).
- `137c7448` (vodka 3377e4e9, adapted for MSRV): `cpu_mip0` detiles the
  CPU-readable mip zero once per slice into cached memory; the
  MaybeUninit write goes through `copy_nonoverlapping` (vodka's
  `write_copy_of_slice` needs 1.93, this fork holds 1.89).
- `a0a9777c` (vodka 7971c019, boundary-adjacent — Dec-19 00:01 CET,
  agent3's day by the strict boundary; landed here as a clean pick
  before the boundary re-verification, documented for agent3): plain
  files read directly into held mip buffers.
- `b4fa0828` (vodka a39824e1, boundary-adjacent — same note): streamed
  mip completions tracked with per-slice masks (whole-record readiness
  replaced; the mip-hitch family's accounting half).
- `df4804d2` (vodka f0f9529b): the RR conversion pass's root signature
  serialized host-side in code instead of the HLSL `[RootSignature]`
  attribute, which vkd3d-shader drops — the pass no longer depends on
  the compiler honoring the attribute.
- `9888dc20` (vodka a2442c89): a newly pressed key takes menu/map
  navigation back from the mouse (`menumouse::on_keys` on the keyboard
  edge, after F10 and pipeline filtering, before the poll stores).

Fork-side repairs of the same session:
- `7411aef3`: `SystemCommitMib::near_limit` compiled everywhere (an
  orphaned `cfg(any(windows, test))` from a removed constructor gated
  the method while the portable no-heap crash note read it — the Linux
  host lib build never passed; CI's windows-2025 never saw it).
- `45c7c7b8`: the DXR-guard port's gate repairs (NVIDIA-only test
  fixture, MSRV-safe cpu_mip0 writes, the translator pin follow).
- Baseline: the FP16 CI-red repair chain (session/wide-heap-fixes,
  9 commits 6a5d5722…2d023151) absorbed into main before the ports.

## Session (agent2 context-B, 2026-12-20, overlay arc)

- `3f1fd375` — vodka `fe17e006` (larp-overlay crate's interfaces): the
  whole crate (canvas/geometry/notice/perf/settings/text/theme/widgets,
  ab_glyph 0.2 + rasterizer + owned_ttf_parser in Cargo.lock), the
  workspace member row, the larp-gpu dependency and overlay.rs glue.
  Vendor-neutral by design ("No D3D12 or Windows"); exclusion grep clean.
- `99a7ff86` — vodka `781a3c44` (shader cache identity): the overlay
  dependency moved out of the workspace manifest (direct path with
  upstream's identity comment). Our translator pin hashes
  larp_shader::sources() + shader_cache.rs, not the manifest, so no pin
  recompute was needed; the larp-hle row lands with the F9 v3 chain.
- `fff9d818` (branch `session/overlay-v2-wip`) — vodka `47fa12ac`
  (engine half; the v5 restyle excluded per fork-divergence): 90%
  spliced, parked with the prerequisite map (Dec-16 `75aada96`
  input machinery + `8792e784`'s default_scale) in the worklog. FSR,
  XeSS and the day-1 vram-model paths stayed out of every splice.


## Agent-3 day-3 ports (2026-12-19 CET slice)

- host.rs (68bff35d twin): submission list reserve + HostList::drop texlevels reset.
- frame.rs + manifest (3c4a67ad): LARP_FRAME_CATCH_UP gating wait()'s missed-tick arm.
- pager.rs (c111dc2d, c21b51c3 = #4232 by @v8816): resting slots; ranges-push block.
- list/host/draw (d96453a3 twin): closed/pristine fields, spare acquire in reset.
- resource.rs (a389ba2b twin): LayoutShard bounded cache + texture_layout tests.
- list/thin + trace (ec32e997, 043d17cb): queue vs post-resume gap kinds.
- shadow.rs + watch.rs (678e7191, b8671759 = #4270 by @Finesse9x selective): FastSet/FastMap, no SipHash.
- overlay/canvas + overlay.rs (1444ea56) + descriptor/host.rs (61a2cc43): CI-red allows for in-flight waves.
- README: PengVIn + larp-more-better credit rows (386f3a4e).

## Session agent1-O (2026-12-20, day-1 Reflex arc)

- `431d21fb` — vodka `0e53bc9` (split, 4-of-5 files): reflex.rs effective
  machinery (reserved/force pinned false — the XeSS XeLL sources do not
  exist here), dlss.rs signed_jitter/dlss_negates (FSR/XeSS disjuncts
  fixed false), frame.rs Plan/wait_until with the fork's even-pacing +
  catch_up + ppsspp-sleep preserved inside the new shape, framewarp.rs
  Gate/Ticket/Sample/harvest with the eager unproven timer read removed.
  xess.rs untouched (excluded whole); xefg.rs untouched (XeSS); the
  dlssfg.rs half documented as follow-up.
- `5b3b296d` — vodka `12b43975`: SlSleep::Auto. limit_active pinned false
  (GIVEN_LIMIT is 15449c1f's, unported); upstream's FSR-FG doc mention
  dropped. Unblocks agent2's day-2 Reflex CPU-bound series.


## Agent-1 bulk-mode session (2026-12-20)

- host.rs/list.rs/thin.rs/draw.rs/buffers.rs/manifest.rs/ownedslab.rs (f226c2b9 twin 562cfb48): async close (LARP_DEFER_CLOSE + closing::State Parked/Closing), CBV scratch revalidation (cbv_epoch/CachedCbv/const_raw_srv on our 4-tuple key), idle bind/indirect trims, driver labels logging; sweep() adapted to single-`now` slab with Now.last_used.
- indirect.rs + draw.rs (ffcd228f twin f83d749e): GPU-3 bound_split bypass + split_extent/texture/buffer/groups + adaptive_split gating.
- draw.rs (654a4264): CI-red — 294efd7e-family test rows excised (return with that port).

## Session (agent2 continuation, 2026-12-20, day-2 lane: RT guards + Lists rework)

- `c1f5b499` — vodka `d6710c42` (+ `6405195e`'s launcher-side hash intent,
  covered by our pin-fallback scheme): triangle-only rayquery reads guarded
  at 38 sites in 13 replacement shaders. 26 conflicted hunks resolved to
  upstream's restructured full guard (supersedes our partial #3699 split
  from `4bf8d9e4`); guard-site parity 42/42 verified; fork heap adaptations
  (NULL_SLOT/view_heap_layout) preserved outside every hunk. The 13 DXIL
  hash rows refresh when our artifacts rebuild (shipped_replacements gate).
- `baccb200` — gate repair: the six stale/red-from-birth source pins in
  v072_cache_compat recomputed with the suite's own algorithm
  (cross-validated Rust↔Python; the committed constants had never matched
  any tree — ad-hoc-tool drift; per-pin staling attributions in the commit).
- `f998771f` — vodka `f50e8b76` wave 1: indirect_epoch gating on
  stores||replaced (bind/dispatch/dispatch_mesh/execute_indirect),
  DrawFlags on State (our 4-flag subset), one-call HostHeap::copy_bundle.
- `088d81ef` — vodka `f50e8b76` wave 2: Memo::take_indirect + State-pinned
  indirect Shadow Arcs (monolith-preserving adaptation; stage::seq() for
  upstream's buffer_seq()), PromotedStageCache decoupled from
  indirect_epoch with MaybeUninit PendingStage + SETS 128 + the new
  table-only survival test.
- `32f88126` — vodka `f50e8b76` wave 2.5: PromotedTake::Direct(Box<View>)
  (stage::Got stays unboxed by documented fork decision),
  DecodedRecord::Constant fast path in list_entry (our 2-tuple At shape),
  AtomicPtr<Page> stage::Table + AtomicU8 flag tri-states. Deferred halves
  and symbol translations: todo/agent/assigned-2/f50e8b76-mechanism-map.md.

## Agent-1 session P (2026-12-20, all-days continuation)

- `a38ad703` — vodka `d6d5bbf9` with its true prerequisites: `b9378de9`'s
  reflex.rs Frames half (491 lines the fork never carried — the
  session-O "already carried" verdict covered that commit's other
  halves only), `15449c1f`'s Streamline Reflex limit half
  (LARP_SL_REFLEX_LIMIT/GIVEN_LIMIT/frame::interval_us), and `12b43975`'s
  SlSleep machinery RESTORED (10ca4f95's rebase reconciliation silently
  dropped 5b3b296d's 131 lines). Five-stage presentation markers
  (pace-point SubmitEnd, title-DXGI-only PresentStart/End via
  reflex_present_frame, present_finish retirement), markers_opt
  default-off (tequila 0704de8a7e), per-kind event clocks + flip-clock
  rebase LARP_FLIP_REBASE (tequila cbae3eddce), LARP_PRESENT_MAX_INFLIGHT.
  Upstream's Script test suite + 6 rebase tests ride along. Excluded:
  all crate::xefg/XeSS-XeLL arms (pure-shape reserved/force kept), FSR
  presenting hunks. Gates: workspace win-gnu check 0, larp-gpu clippy -D
  0 (default + diagnostics), tests build 0, exclusion grep 0 functional.

## Agent-1 session P-2 (2026-12-21, Reflex CPU-bound series)

- `22778ebd` — vodka `7186ecb3`: LARP_REFLEX_CPU_SLEEP applies through
  NVAPI only; the card clock trusts only confirmed idle
  (card_clock_reached/landed), waits noted only while their thread runs.
- `ea93a3ec` — vodka `3a56f63f`: NvAPI_D3D_GetLatency (0x1A58_7F9C,
  NV_LATENCY_RESULT_PARAMS_V1 with nvapi-h byte asserts) drives the
  CPU-bound verdict; the idle-time machinery (CARD_IDLE_FRAME_US) retired.
- `199bb1e8` — vodka `6dfbe0aa` + `2f8e90c2`: Stamp{generation,since,
  presented} generations void late verdicts; Disordered/Frozen readings;
  slReflexSleep on native RTX 40/50 DLSS-G with
  streamline::dlss_fg_unlocker_active (MFG Unlocker + DLSS INT8 FG
  proxy). Upstream's host.rs clock-suspension half NOT taken: the fork's
  card clock is unconditional (b19a8878 decision) and never suspends.
- `b6404869` — vodka `fd6dff4a`: thresholds 86/93 + 2_000/5_000 us;
  pointer.rs hunk dropped (no settings/menu/pointer.rs in the fork).
- `e7c08823` — vodka `e81d5d48`: the driver's low latency mode pauses for
  CPU-bound stretches (SleepMode::new; refused pause keeps the sleep).
- `02cf060f` — vodka `1d39bf68`: 88/96% resume hysteresis.
  Standing exclusions per commit (scripts/port_reflex_series.py): XeSS/
  XeLL surfaces out; Pacing without fsr/xess (DLSS-G + MVFG only);
  effective()'s pure-shape reserved arm.

## Agent-1 session P-2 (2026-12-21, continued: DRED + warm-start + launcher)

- `cc5790fd` — vodka `166e0677` + `03bb7da0` + `28398694` (one combined
  port): fail_hr + 26-site fail sweep, DredGate (bounded concurrent-failure
  waits), reason-last for the launcher; the (String,bool) shape kept.
- `67d48a46` — vodka `b79e623f` eligible half: heaps::card_free_mb
  (try_lock sampling) + cardmem summary fields; rt.rs half BLOCKED-DEPS on
  a88725f's RtMemory/prebuilt ledger (not carried).
- `bfd4156a` — vodka `d3491718` refinements on the fork's existing #2997
  warm-start port: retire on uncached creations (absent+damaged+refused,
  counted before the compile, limit 8), tighter-of-RAM/commit headroom.
- `b445b356` — vodka `b6eba2c4` + `1b586687`: SetDefaultDllDirectories
  process-local DLL search restriction + /DEPENDENTLOADFLAG build flag +
  platform module (new); `94ca6b8c` core already carried by the fork's
  process.rs Auto design (display-surface hunks not taken — upstream v5
  launcher layout).

## Agent-1 session Q (2026-12-21, rebased onto the P2 lane's 19-commit landing)

Racing reconciliation (the landed commit wins; twins dropped at rebase with
content verification): this session ported the DRED trio, the b79e623f
heap-kind half and the launcher DLL pair in parallel with the P2 context;
theirs landed first (cc5790fd, 67d48a46, b445b356 — including the activated
platform/ module tree this session had worked around) and the twins were
dropped. This session's surviving unique landing:

- `6a705a4e` — vodka `61a735b9`: indirect_args_pin/count_pin cleared in
  State::tables_done (state-corruption fix; verified absent from the racing
  lane's tree before replay).

Also recorded: vodka `94ca6b8c` SKIP verdict (fork's launcher never requests
an Auto resolution — LARP_RESOLUTION is set only for explicit picks; no
display-size machinery exists in the launcher), reached independently by this
session; the P2 lane's b445b356 ported the DLL pair without touching it.
Queue claims registered for the rest of the session: batches B (Tequila),
C and D are this lane's; the P2 context keeps the perf chain (ab4dbab6,
82200c5, a093b0d4, Wave C) and batch E.

## Session agent5 (2026-12-21, Dec-20/21 PR wave)
| Fork SHA | Source | License | Taken / dropped |
|---|---|---|---|
| 54eb2f9e | vodka PR #4929 (6ccc52af) | GPL-3.0-or-later | Whole. load_ini() unreadable-file semantics + 4 tests. |
| a207e065 | vodka PR #4939 (8ef590b8) | GPL-3.0-or-later | Whole, adapted to fork's main.ts setLaunchOptionValue (launcher-v5 layout not carried); test on fork VM harness. |
| 545a9f07 | vodka PR #4927 (c63f341e) | GPL-3.0-or-later | 26 shaders + bitcode.rs strict_fp; hardcoded heap consts → NULL_SLOT/TITLE_LIMIT/HEAP_VIEW_SLOT; 4e816e1e dropped as fork-duplicate (7500f596/GimzzyLarp 39dd3c0); v072 pin recomputed; dead-code repair on cnf-lineage leftovers. |
| 70f9d72a (rebased) | vodka PR #4874 (f858a830) | GPL-3.0-or-later | Whole. PRESSURE_WAITS 10/50/200ms + sleep injection + tests. |
| e98b1e88 | vodka PR #4871 (9d80c55c) | GPL-3.0-or-later | Whole. map_runs rollback semantics + joined-mapping tests. |
| af261eca | vodka PR #4875 (3e9414c3) | GPL-3.0-or-later | Whole; fork's shutdown_nvidia() step (Legend cc1a33f) merged into the deadline closure. |
| 982e2aa6 | vodka PR #4876 (07780e74) | GPL-3.0-or-later | Mechanism whole; upstream's record_elapsed/timing_counts duplicate dropped (fork carries 8bd566ea's); beat+wait_once tests kept, HITCH_RESIDENCY test dropped. |

## Session agent4 — v0.7.7 perf wave (2026-12-21)

| Upstream | Fork | What |
|---|---|---|
| a88725f8 | 10f6a882 | RT BLAS compaction + memory ledger + 4 MiB RT slabs (keep_blas_compaction AMD quirk dropped; 4-arg resolved_build_flags kept = upstream's keep_compaction=false branch) |
| 658fe2e9 | d7f055ea | stale RT retirement sweep + compaction polish + AliasPool exact-ownership retention #1532 (fork's Evicted deferred eviction preserved via give_back) |
| d9ea23e9 | 767f5ad1 | B2 HeapScatter hardening + zero-gap heapfeed + single-drain guard (fork's always-drain placement kept) |
| 24754871 | b90e1ab1 | B1 plain-ZLIB dstorage store 8 GiB cap + free-space floor (fork's Generation shard-note fused into upstream's Miss tuple) |
| b96831ad | e1974dc7 | B5 empty state-only thin-list short-circuit (mark_empty_done stub got its caller) |
| 907360fa | ed41fb69 | B3 8 KiB L1 StagedMemo + table_const_raw_srv (published() ported from 3f1f5ef0; memo insert rides fcdd0d9e's quick_meta values) |
| 7b818221 | (this session) | B4 Hold::Unchanged + BatchHeap driver (duplicate batched-remake core dropped: already carried) |
| 8a34cee8 | — | ALREADY-CARRIED: read_records_batch/raw_at_fast/vzeroupper safecopy in tree; no port |


## Agent-6 session (2026-12-21, newest-cluster split + issue window)

- `d4430502` — vodka PR #4912 (adafb2bd): underwater mask atomics packed
  (groupshared 32→16, one InterlockedOr). Pin recomputed with the test's
  own algorithm.
- `6a1649e3` — vodka PR #4914 (222a7852): test-coverage delta only; the
  RUNTIME_ONLY substance was already carried.
- `75b2a988` — vodka PR #4926 (fe749194): WddmSpillGuard (7-17 GiB cards,
  12-look streak, 30-look cooldown) + trim_for_spill_guard (upstream's
  non-blocking mips trim, distinct from the fork's lmb trim_if_needed) +
  STRIPES 16384.
- `af5767eb` — vodka PR #4907 (16091b4e): placed_hosted_mb counts made
  bytes (host + twin colour + twin plane), not the title footprint.
- `bc9cf3a3` — vodka PR #4930 (4c0911cb): BAKE_PIXEL_SHADERS 12 (Env
  BRDF/Hair LUT #335 + DecorationBlend), LARP_ANISO_16 (seeded places
  27..31, three surfaces), LARP_FILES_BUFFERED (default on) +
  DirectStorage RANDOM_ACCESS. Two v072 pins recomputed.
- `ef1388bb` — vodka PR #4887 (c0360aa5): direct_inputs — the stale
  NoUiPlane reason clears when a menu restores the UI plane.
- `44dfd6be` — vodka PR #4925 (33592225): RR reactive mask never marks
  written G-buffer geometry; bilinear NaN-guarded hit resample; unwritten
  roughness 1.0; Behind<T> off-thread conversion-pass make (watchdog
  family #4924/#4901); RR aspect from the guide view; typeless SRVs
  concretized.
- `298139bc` — vodka PR #4893 (6d6dc84f): launcher repairs invalid saved
  settings at load (fork's own validate arms, deduped into helpers).
- `52881322` — vodka PR #4915 (093707e4): LARP_LOG_HITCH_DETAIL
  submission breakdown on the fork's checkpoints; rider: the doubled
  hitch::note(Prepared) repair.
- `2cb9d7f8` — upstream issue #4921 (fork-authored): re-armable
  dedicated raw-input thread (RIDEV_REMOVE handback + take-back).
- `168181ab` — vodka PR #4944 (fresh 04:11Z window): MB4/MB5/Bksp
  aliases in bindings.ini's key parser + round-trip test.
- Pushed-red repairs: `88c23069` (hardware_info #[tauri::command]),
  `74600c66` (post-#4927 replacement-sources pin).

## Agent-1 session Q — batch B Tequila (crash/correctness family, 2026-12-21)

- `5980399a` (rebased from 156ff039) — vodka `613d1d92`: Format 26 protected_bytes budget fix,
  exact-page tile_layout rewrite, opt-in multi-order placed packer
  (LARP_POOL_PACK/LARP_UHD_PACK), format-alias Enhanced Barriers (WAR+RAW,
  LAYOUT_COMMON). Kept everything; adapted the two hunks git apply rejected
  around the fork's Why::Room + castable_info. Vendor-neutral throughout.
- `67d9a549` — vodka `8df4d246`: two-phase slotfree retirement + linger,
  placed_mip_changed, isolated buffer_seq (LARP_BUFFER_SEQ_ISOLATE default
  on), direct Dispatch 65535 clamp. DROPPED-BLOCKED: texevents WATCH_BUDGET
  adaptive batching (lane-M's f5377c8 family); xefg term dropped (no xefg
  module here).
- `e3b5954e` — vodka `136d72fe`: PLACED_TEXTURES unmap eviction (OnceLock
  reservation + tombstones), Weak texture cache (texture_at_cache byte-
  identical), RTV/DSV TARGET_VIEW_EPOCH guard, object_changed flipped to
  stage::placed_texture_changed.
- `0257aef0` — vodka `dd7dc806`: batched placed eviction (take_batch under
  one write lock), stage SEQ batch-range invalidation (one stamp per batch,
  changes_in on partition_point), hardened resource pins (with_textures_at,
  EVICTED_PENDING), texevents take()-drain single invalidation; manifest
  registrations for the Batch C features pre-carried (LARP_WEATHER,
  LARP_PREPARE_FORCE_PIPELINES).

## Agent-1 session Q — batch C part 1 (features, 2026-12-21)

- `22c15b66` — vodka `27b881a4` (eligible half): LARP_HEAP_SCATTER flips to
  opt-in (1080q-60 bisects); the fork's single-switch shape kept. The
  pieces.rs LARP_GEOMETRY_FULLEST_FIRST half has no surface (never carried).
- `de791899` — vodka `599d6c41`: the 12-shader shortlist - by_hash rules
  (CUBE_ARRAYS/LOCAL_WAVE_BODY/ROUNDED_POINT_SAMPLES/SUBMERGED_VOLUME_
  COLUMNS), the lower.rs rework, descriptor/host.rs, the v072 pins, and the
  926c46bab3b86bd6 shader with this fork's NULL_SLOT/view_heap_layout
  adaptation kept. Byte-verified against upstream where the bases matched.
  Upstream's emit/key.rs LATER_SWITCHES rows have no surface (this fork's
  by_hash switches live outside SWITCHES, as SUN_TILE_PACK/WATER_TAPS
  already do). The changed shader compiled with the build script's exact
  DXC contract; Windows byte-identical DXIL stays the release pipeline's.
- `bd94aa63` — vodka `6405195e`: the pack-pin rotation over the current built
  pack (367 entries + the guarded nvidia-od variant) with
  scripts/recompute_pack_pin.py, replicating build.rs's digest recipe
  exactly (covers d6710c42's guarded set + the shortlist).
- `c4db216a` + `0a403ea9` — vodka `59ffdd61` + `3bb061a7`: the
  VODKA_EVIDENCE zero-dep JSON telemetry (app-side 19-field settings
  emitters + fail-closed bridge; GPU-side 4-hook pipeline/evidence.rs +
  clean_exit(0) end event; manifest rows).
- `f04ef0fa` — vodka `e4c14452` (gpu half): 120 FPS choice, >60 caps held
  across 60 Hz display commits, 30 FPS cutscene pass-through, advisor
  HIGHEST_CAP 120.
- `ed07b8c3` — vodka `e4c14452` (launcher half): profile-bound PS5 Pro
  preset with transactional restore - versioned settings-ps5pro-backup.json
  (validated, symlink-refused, fail-closed), apply/has/restore commands,
  the take/reinstate/move/discard family (API-surface until the profiles
  feature - upstream e3882f86/#521 - lands: this fork has no profiles.rs),
  PS5_PRO_OTHER_GPU without the FSR arm (excluded-scope; title TAAU
  instead), upstream's full settings test suite + larp-game choice
  validation. Dropped with cause: the pages/ settings UI + 13 locales (no
  fork surface) and the profiles.rs edit() rework (no profiles feature
  here - same root). Gate: src-tauri win-gnu check + tests build, zero
  warnings; host-side tauri check is impossible here (no gdk-3.0).
- `ff8ec68b` — vodka `82200c5` (directslab): 1.5 KiB-packed direct slabs
  (Uploaded/Taken pools, readback variants), lazy depth twins
  (Twin.plane OnceLock, made on first depth-plane UAV), VRAM-scaled slab
  geometry (2 MiB on <10 GiB cards), segregated compacted leases, RT
  transient pools (TransientUav: scratch/decoded/instances, pressure-trim),
  pressure-aware compaction budget (CompactCandidate/CompactBudget/
  title_build_frame age gate/auto_compacted + clone_reason +
  spill_query private queries), draw-side per-list bundle-view machinery
  (HeldRawBufs dedup, FedTableSrvCache with in_bundle shadow flag,
  table_const_raw_srv 5-tuple key, begin_raw_list on bind, Constants::At
  leases held for direct-slab ranges). Dropped with evidence:
  radeon_descriptor_holds/publish_late + Mirrored::Held + 2 held_pick
  tests (upstream's own attribution: larp-amd#209 via vodka-rdna 1d86ea3 —
  EXCLUDED-VENDOR; fork keeps unconditional early note_buffer);
  DROPPED-DEP: ownedslab::owned_buffer reuse wrapper (upstream's
  ReuseSlabs/SlotTag free-list machinery absent from the fork's
  ownedslab; shadow.rs keeps place() + owned_title_buffer). Deferred to
  0089284e (Wave C port): kept_raw parallel array + pre_read batch words.
  Finished from the P-3 WIP branch (all 36 conflicts + 16 documented
  errors closed against upstream-true shapes in this session).

## Session agent5-C (2026-12-21, continuation: Dec-20/21 pool + issues)
| Fork SHA | Source | License | Taken / dropped |
|---|---|---|---|
| 044711a | vodka PR #4969 (100d5f3) | GPL-3.0-or-later | Whole; dim rule into fork's getFieldDimState (main.ts), 13 locale keys, localization test on fork harness. Supersedes a207e065's setter-clearing per upstream final state. |
| e618fe57 | vodka PR #4878 (44e83c88) | GPL-3.0-or-later | Whole; forget_streamline() inlined as SL_PRESENTS reset (upstream's OBSERVED cache un-ported); restart path + streamline RESTART_FLAGS/dlssg_restart whole. |
| 764aa087 | vodka PR #4879 (a6bb0cc0) | GPL-3.0-or-later | Whole (f16 RNE + NaN quiet + tests). |
| 7890598c | vodka PR #4880 (1acbc8b9) | GPL-3.0-or-later | Whole. |
| 5e6f754e | vodka PR #4881 (5f540487) | GPL-3.0-or-later | Whole (includes #4880's commit). |
| 042a04dd | vodka PR #4882 (1fb5091a) | GPL-3.0-or-later | Whole (gamefixes.rs new module, Vilocity 85e8db98/129841fa lineage, BUILD b99f876b same as fork's other patch modules). |
| 0b93e801 | vodka PR #4873 (95c17183) | GPL-3.0-or-later | Whole (ALIAS_PAGES 0xFFFF + bounds test). |
| c74b2242 | vodka PR #4877 (aec51c9a) — test half only | GPL-3.0-or-later | Mechanism already-carried (telemetry wave superset); regression-test semantics adapted to larp_core::commit::is_commitment_limit + COMMIT_RETRIES. |
| 410f2939 | vodka PR #4917 (1f9023ef) | GPL-3.0-or-later | Whole (3-line test fix). |
| e970db8f | fork-authored (vodka #4975 root-caused) | — | Idle-path F11 dismiss: advisor::anything_shown (Alerts method + delegate) + gameinput idle thread gated on stale polls/focus/press-worthiness. |
## agent8 session (2026-12-21, newest-window #4942–#4978)
- vodka #4942 d5dd63c1 -> a76612a3: kept whole; fork adaptation = ready_cached
  pass-through of &Arc<HostHeap> + keep-fork's-#2578-arm semantics untouched.
- vodka #4948 2db6ae60 -> e4c35170: kept whole; store() pre-image matched.
- vodka #4951 f5939c37 -> bf85af59: kept mnk.rs + settings.rs halves; dropped
  menu/controls.rs + menu/tests.rs hunks (fork carries no such menu test
  files; their value covered by in-file mnk tests).
- vodka #4953 05b608fd -> cd4a6238: kept whole; fork-only (33_333, Some(25))
  arm from #2578 retained beside upstream's merged arm.
- vodka #4963 35364186 -> 83890840: kept whole; host_ram_tests + pager
  pre-images matched byte-for-byte.
- vodka #4971 7ed41f12 -> b7114155: kept whole; fork adaptations: bind_record
  instead of record_at, inline records-eq-nonzero instead of the helper
  upstream added separately, bytes_word_from_record keeps the fork's 5th
  entry_kind arg, write_entry keeps the fork's unconditional layout pass,
  TABLE_SHAPE defined beside CarryScan.
- vodka #4949 5d7b1308 -> ca36de6e: kept whole; settings/file.rs pre-image
  matched byte-for-byte.
- vodka #4964 0fdc0bfa -> 22aaaccc: clean git apply (pre-image identical);
  rc()/dxc() share the Windows-Kits pattern already in the fork.
- vodka #4969 100d5f35: NOT carried by this lane — racing lane's 044711a2
  landed first (twin-drop at rebase, documented).
- vodka #4970 d08b8ae9: released with a per-file plan (session doc); the
  fork-carries-d3d12ma correction recorded at 2911fb2d.

## Session agent9 (2026-12-21, agent1-Q handoff continuation lane)

- vodka a093b0d4 -> ad080878: SILK 3x FIR AVX2 (silk_fir_avx2.h +
  wideband FIR_LOOP dispatch; the whole add_audio_dispatch SILK FIR
  machinery arrived with this port — the fork never carried it), the
  post-refactor Vlc (const-generic VEC4, u16 primary, sub_meta) with
  read_run's inline sign consumption, barriers.rs reference-reuse +
  combined layout publications, apu workers sender-lock removal,
  encode_packets bandwidth corpus tests. Adapted: fork's Bits keeps its
  byte/pos shape (new/skip test-gated, consume = pos += n);
  add_decoder_dispatch (unported MDCT dispatch lineage) and the
  TEST_AVX2/audio_dispatch test surfaces NOT taken. Gates: 4 crates
  check+tests+clippy -D all 0; exclusion grep 0.
- vodka 82200c5: twin-dropped — agent1-R's 56b9de18 landed first; this
  lane's independent completion (local b658a9b9) converged on the same
  fix set (usable_figures rename, publish_late/radeon_descriptor_holds
  excluded-vendor strip, Option<u32> card_floor, title_build_frame age
  gate) and is preserved as cross-validation; merged-main workspace
  check re-run GREEN by this lane.

## Session agent2-C (2026-12-21, day-2 closeout + fresh-issue triage)

- `c8b08e94` — vodka `d0456a4f`: submission-planning, shadow-refresh and
  streaming-copy overhead reduction, adapted to the fork's shapes.
  Kept: sendprep `Prefix::take(need_reads)` (prefix read joins skipped
  once no suffix can write title bytes; `last_title_write` rposition),
  inline `check_sent` passes `true`, hosts SmallVec<8>, REPORT-only
  counts, `Call.sends/prepared` SmallVecs, LIVE first/last timestamps;
  queue `submit_cut` holds the `held` guard only when a pipelined prefix
  detaches below, `release_held` drops the WAITING recheck that raced the
  same removals, `drain_held` SmallVec clones; shadow `joined()` and
  texevents `union()` in-place `dedup_by`, `CopyRuns` SmallVec<4> through
  the stale-plan paths (fork's `Tracked` struct param kept), the
  `Shadow::update` single busy/outside/free computation (three
  `busy.clone()`s removed), by-size single-view `cut()` skip, pieces/
  group/jobs/fed SmallVecs, `Fed.layout` as `Arc<Layout>` with
  layout-keyed footprints cache, `feed`/`feed_made` IntoIterator + array
  call sites; dstorage `start_read`'s probe no longer folds per-lane
  waiting (publish_pressure remaining+1 feeds the fork's 5-arg
  `ReadBoost::for_read`; upstream's `guard` arg not carried),
  `Lanes::submit` returns `reads_waiting()` (bool), new
  `Scheduler::submit_explicit` gates the worker broadcast — the empty
  wake skip is upstream's adaptation of recompdev/tequila v0.3.0
  (49973e7, GPL-3.0) after larp-more-better (GPL-3.0-or-later), carried
  with its attribution note — plus the five submit-wake tests/helpers
  (sleeping-worker test adapted from upstream's 3-arg `start_for` to the
  fork's 2-arg), `execute()`'s Decoded-entry write-then-share path with
  `store.keep_shared` (Arc share, full retained capacity still charged),
  `Entry::fill(&self)`, store `Payload::{Owned,Shared}` + drop-before-
  release. Not carried (design, documented in the commit message):
  upstream's PlanScratch thread-local summaries retention + `summarize()`
  re-shape + line copies into scratch — this fork's sendprep keeps the
  whole-pass line borrow (zero copies, the plan_with comment anticipated
  vodka's wave-1 scratch) and the quick_weight fast path; the paired
  upstream test drops with it. Fork design also won on upstream-parent's
  `object_made` `note_published()` line (the fork routes publication
  through `mips_changed`) and on texevents' 3-tuple `with_runs`.
- `f886ef8b` — pushed-red repair on the a093b0d4 SILK port (ad080878):
  vodka's lib.rs half (audio_avx2 gate, TEST_AVX2 override, the
  #[unsafe(no_mangle)] extern "C" larp_opus_use_avx2 the generated
  dispatch objects call, plus the msvc-gated runtime arch test) — spliced
  verbatim from a093b0d4; invisible to metadata-only gates, live-red on
  any Windows-target link of larp-hle's tests.

## Session R batch rows (2026-12-21)

- `a6493391`(→bb335502) — vodka `42d8d1285e44`: first-bind serialization.
  FirstBind(AtomicBool) + 64 striped locks (LARP_PSO_FIRST_BIND_LOCK default-on),
  run/run_locked/done in pipeline/host.rs, prebind warm-up takes the same turn,
  manifest RUNTIME_ONLY row (fork-placed beside LARP_PSO_PREBIND). Zero drops.
- `004b3a48`+`ab6a8d4f`+`ab8918fc` — vodka `faade5099cd0` + its dependency
  `c8753476ec0c`: dependency-ordered pair. Counting base (CountedBinds/
  PipelineReads/Demand, State::counted, count_bind, tablefill N×17 +
  count_tests) then the 13 tightening hunks byte-verified over the base
  (begin/bound split, ComputeRepeat-at-made-whole, StagesIneligibleUav via
  could_keep_promoted, bind_text early return, 2 tests). The fork's 3-arg
  snapshot_promoted_slots stands in for upstream's 4th transient_fill_gen
  arg (unported generation machinery, literal-0 equivalent).
- `6729b3ae` — vodka `3c5020467e7d`: mip-hole credit default-on (8 GB
  regression rationale), LARP_KEPT_HOLES_CREDIT opt-out knob + manifest row
  + 6-size test. NOT pulled from unlanded base 2d46a58: kept_deficit (fork's
  free-term computes the same), adapter OnceLock cache, RR/NGX/DLSS-mask
  vendor halves.
- `e92b8ced` — vodka `08a579b008eb` (eligible half): thin.rs may_spin
  boost-gate (is_boosted() gate + bounded spin test + new OS-priority test).
  DROPPED-DEP: allocators.rs halves (vodka c859a81 carrier machinery —
  upstream-shipped dead code, absent in fork), queue.rs halves (vodka
  f20dbcb submit-ahead-translate — agent7's in-flight lane), within_bound +
  2 test bounds (f20dbcb Translation tests absent).
- `4c06d88f` — vodka `6f7d9d7b4bcd`: Surplus<T> parked chunks (SURPLUS_GRACE),
  larp-release off-thread retirement, Deferred::take_uploads, heapfeed
  trim_unlocked→release_later. DROPPED-DEP: 2 last_alloc_frame cooldown
  writes (fork pools lack the machinery).
- `5624668c` — vodka `6ac9aaad70e3` (eligible half): raw_at_fast returns
  refusal bool; State::write_raw_srv threads it; table_const_raw_srv insert
  made-gated (adapted onto the fork's cache where upstream used b28b04a's
  host_view_slot). DROPPED-DEP: prelude copy-states (vodka 6b7af0d
  UploadPrelude absent; fork has 3f1f5ef CopyBatch), SrvSite/SRV counters
  (b28b04a absent), typed-view widening.
- `f0c2323b` — vodka `36c8b255efb1` (eligible half): per-caller keeps
  (keep_const_raw/keep_fed_raw/keep_promoted_raw/keep_list_view) on the made
  answer at 4 call sites. DROPPED-DEP: promote-only-copied-sources host.rs
  half (6b7af0d), RawSlot (b28b04a).
- `1dd942ce` — vodka `3edc3b2bb784`: keep_fed_raw steady_out — a refused
  fed-heap view clears steady for the promoted stage cache and bundle
  records. Tests adapted to the fork's (slot, made) shape. Zero drops.
- `b1a77344` — vodka `7b6aca29814e`: cardmem SAMPLE epoch id +
  sampled_figures under one lock; mips trim_at/kept_budget reuse the sample
  within a frame; a zero DXGI budget evicts everything kept. 4 tests ported.
- SKIP-DROPPED-DEP `eaa5b0b8e46c`: inline_v2 legacy_pass normalization —
  module absent from the fork (never ported); requeue behind 0abd15d/5a4bc93b.
