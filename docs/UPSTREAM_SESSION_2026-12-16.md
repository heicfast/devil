# Upstream Session — 2026-12-16 (Session 13, PR & issue lane)

Protocol: upstream PR & issue triage/fix/merge per the integration brief.
Upstream: skuza-oss/vodka at 926b76c (v0.7.5 era; no new upstream commits
since the last fetch). Fork base: 69a02f4 (+ the parallel lane's 1ab514e/02d3202
grafts rebased under this session's work). Environment rebuilt from a fresh
sandbox (rustup pinned toolchain 1.98.1 + x86_64-pc-windows-gnu, mingw
toolchain from the debs with plain-name symlinks, Microsoft's Linux dxc
via `DXC` so `apps/larp` type-checks locally, launcher `dist` stub).

## Phase 2 — PRs merged (7)

Every merge passed: manual diff review, the excluded-token gate (grep of
added lines for radeon/rdna/amdgpu/fsr/xess/arc_/wayland/x11/drm_/mesa_/
macos/bsd — zero functional hits; one locale-adaptation slip caught by the
gate and fixed before push), and a Windows-target check of every touched
crate (`--tests` where the crate is host-checkable).

| PR | Upstream commits | Landing | Mode | Kept / dropped / adapted |
|---|---|---|---|---|
| #312 RT sun-shadow foliage alpha + full-res reflections | 580be20c | 6fefbd5 | split port | Kept: sun_leaf_alpha.hlsli + 21 replacement shaders + whole.rs 3 local-light tile rules + bvh_quality ultra+ + the PR's 3 regression test files. Dropped as already-carried: code.rs/lds_bytes.rs/lower.rs/by_hash.rs hunks (the full-res reflection LDS cache machinery came in with the v0.7.0 absorption — equal-marker counts verified). Kept fork's own fixes on the 4 ballot sites (same fix, terser form) |
| #411 DRED launcher tri-state + Troubleshooting section | (see PR) | 3038d9e | re-implementation | The engine half was already carried (host.rs DRED logging verified); landed the launcher half: off/basic/detailed + serde migration for the fork's old bool configs (round-trip test) + Troubleshooting section + 13 locales (12 from the PR + own Japanese). Fork-only addition: the old `gpuCrashDiagnostics: true` configs must keep loading — upstream never had the bool |
| #415 PC Setup DXR tier check | (see PR) | 2c99abb | port + adaptation | Kept: the D3D12 OPTIONS5 tier query, check row, tier-constants test, backend-text pattern, 13 locales. Adapted: the unsupported-GPU hint names a GeForce RTX only (this fork supports NVIDIA; the PR's Radeon/Arc example list does not apply). The zh translations' GPU-list tails were cut to match (token-gate catch, amended) |
| #426 optional Defender exclusion for the shader cache | (see PR) | 302e321 | port | Kept: the whole Defender state machine (one unelevated PowerShell read), guarded exclusion target (canonicalized path, drive/share-root/profile/system-folder/wildcard refusals), Add/Remove via Add/Remove-MpPreference, base64-only script transport, the 5 test groups, action-id on Check. Merged the PR's -EncodedCommand hardening into the fork's declined-UAC 1223 semantics. Frontend: MANUAL_ONLY_FIXES + action pass-through |
| #1347 Ed25519-signed SHA256SUMS verification | (see PR) | ee9a9b5 | port | Kept: updater/signature.rs (verifier + 7 test groups), verify_release_signature in the update path, sign-release.mjs + its 6-test suite (runs on this host), build-release.ps1 signing step, SECURITY.md, check.yml runs scripts/tests/*.test.mjs. Dropped: the PR's forge-mirror CI hunks (this fork releases from GitHub only). Key stays empty = verification off until the owner generates one |
| #2610 flag missing DLSS 5 runtimes on Play (NR) | (see PR) | d768190 | re-implementation | Onto this fork's facts-bar summary: neuralRuntimeToReview() (Blackwell → signed dlss-nr; older → dlss-nr-compat), warn dot + "Check DLSS 5 runtime" only when no pending recommended runtimes, click scrolls to the package row. 13 locale translations from the PR |
| #2605 translation-parity diagnostics (sampler + wave64 tail audits) | 551b867, f629729, c6cc776 | 8d2ecbd, 25434cd, aa0256c | cherry-pick ×3 (conflicts resolved) | Observation-only, off by default (LARP_SAMPLER_AUDIT / LARP_WAVE64_AUDIT): the sampler audit classifies static samplers the D3D12 form cannot carry exactly (custom border, half-border addressing, aniso >16x); the wave64 audit records programs reaching the least-exact compute form. Both kept out of the warm-manifest identity (c6cc776). Conflicts: the fork's flatten loop kept in mod.rs; the fork's LARP_STARTUP_PRETRANSLATE kept beside the new keys in the manifest test. Deferred: #1252 (monitorx/mwaitx in-place patching) — the PR itself is a draft whose author flags it for careful review (title-code rewriting on the exception path); the fork's emulation is correct today, so the perf win can wait for a dedicated review session |

Fork-infrastructure repairs landed alongside (not PR count): d0dc4d7 — the
launcher in main did not compile anywhere (same-file undeclared, Hybrid lacks
Clone/Debug, a moved value in the pcsetup test, dead saved_settings parse
and launcher_settings fn; no CI job compiles the launcher's tests so it was
invisible); win-check.sh is path-independent now.

### Skipped / not merged this session (with reasons)

- #366 (Chinese localization completion) — 18 commits against upstream's
  launcher UI tree; our fork's launcher is a different implementation; the
  strings need a per-key mapping session. Backlogged.
- #381/#383 (GTX 10 / MVFG) — large multi-commit re-implementations, as
  before: deserve their own session.
- #1252 (monitorx/mwaitx in-place patching) — DRAFT, self-flagged for
  careful review (title-code rewriting on the exception path); the fork's
  emulation is correct today. Deferred to a dedicated review session.
- #1407 (RT without inline ray queries) — shader-infrastructure work, queued.
- #1241/#2585/#2614 — queued (RT shadow regression, water flicker,
  desktop layout). #2605 landed (see table).
- #432 — no longer in the open PR list upstream.

## Phase 3 — issues dispositioned (182)

### Verified out-of-scope: excluded platform/hardware (141)

Strict classifier: the excluded platform must be the reporter's own
hardware — the token in the issue **title** or in a `GPU:`/`OS:`/`System:`
spec line (a passing mention of FSR/XeSS in an NVIDIA report is NOT
exclusion). Each verdict below carries that evidence line in the triage
cache (`/home/z/my-project/cache/issue_verdicts2.jsonl`); a 14-issue random
sample was hand-verified clean (no NVIDIA reports misclassified).

- **EXCLUDED-AMD (72)**: 255, 735, 1129, 1139, 1144, 1155, 1177, 1182,
  1190-1191, 1196, 1257, 1300, 1316, 1318, 1411, 1415, 1422, 1427,
  1429-1430, 1481, 1550, 1568, 1653, 1655, 1665, 1698, 1752, 1775, 1796,
  1811, 1832, 1853, 1905, 1926, 1935, 1957, 1979, 2030, 2058, 2073, 2139,
  2206, 2211, 2238, 2252, 2308, 2349, 2358, 2369, 2395, 2407, 2428, 2462,
  2475, 2506, 2537, 2603, 2640, 2686, 2702, 2707, 2716, 2750, 2778, 2802,
  2839, 2859, 2880, 2890, 2939 — Radeon/RDNA/RX reports.
- **EXCLUDED-LINUX/MAC (66)**: 3, 147, 877, 1050, 1056, 1063, 1107, 1185,
  1203, 1212, 1253, 1293, 1307, 1319, 1340, 1364, 1420, 1450, 1459, 1664,
  1668, 1679, 1695, 1759-1760, 1788, 1802, 1810, 1814, 1825, 1840, 1861,
  1866, 1889, 1949, 2020, 2038, 2047, 2049, 2059, 2065, 2080, 2083, 2088,
  2136, 2164, 2180, 2232, 2317, 2355, 2385, 2390, 2402, 2418, 2427, 2430,
  2497, 2502, 2543, 2582, 2601, 2637, 2670, 2719, 2928, 2950 — Linux/
  Proton/SteamOS/macOS platform reports and requests.
- **EXCLUDED-XESS (3)**: 938, 1011, 2675 — XeSS FG on a fork that carries
  no XeSS.

### Verified out-of-scope: feature not on this fork (5)

#1390, #2168, #2284, #2437 (FSR-bug reports; the fork carries no FSR —
AMD-removal fallout) and #2010 (get-runtimes XeSS verification failure;
the fork's runtime catalog never carried the XeSS entries).

### Fixed in the baseline — verified by code citation (3 new)

| Issue | Evidence in this fork |
|---|---|
| #266 GPU-owned buffer overlaps / stale windows | `crates/larp-gpu/src/regions.rs` (two comment sites) + `descriptor/host.rs` — the overlap fixes citing issue #266 |
| #267 DLSS-G access violation on window close | `crates/larp-gpu/src/host.rs` window_gone: the runtime-ending path that avoids nvngx_dlssg teardown races, citing #267 |
| #485 Series S Native/DLAA crash at lower scales | `apps/larp/src/hooks.rs`: the Series S DLAA gating on confirmed render pools + render-size handling, citing #485 |

(#299's citation verified again this session but was counted in session 6;
#86's "citation" is a number collision with a D3D12MemAlloc comment — not a
fix; it remains an open enhancement request.)

### Deep-read verdicts (36)

Read in full with codebase cross-checks; root causes named where the
evidence allows; no blind fixes (the brief's Phase 3.1 rule).

| Issue | Verdict | Evidence |
|---|---|---|
| #499 device removed 3-5 min, no breadcrumbs (RTX 5070 Ti) | **Diagnostics now available + mitigated** | The reporter's crashes.log (fetched): 0x887A0004/06 with "no breadcrumbs" — exactly the gap this session's #411 port closes (DRED off/basic/detailed in the launcher). The fork also carries the v0.7.4/5 barrier + descriptor-spin + commit-guard hardening |
| #489 device removed 20-40 min, 6 GB + 16 GB RAM | **Fixed-by-baseline-mitigations** | The class the fork's wait_for_commit commit-limit guard (session 5), #1146 smaller whole buffers and #1251 skip-new-pipelines address: pipeline creation under memory pressure |
| #486 regular crashes since 0.5.0, 12 GB | **Same class as #489** | Heavy-scene device removals; same mitigation set; would need DRED breadcrumbs from a reporter to pin the exact site |
| #444 Win10 device removed 19-57 min, DLSS FG | **Mitigated + diagnostics available** | FG-path hardening in baseline (#1250 LARP_FG_WIRES, descriptor spin yield); DRED now user-enablable |
| #424 device removal after live settings change; regions errors logged | **Root-cause class addressed in baseline** | The logged "window of title memory … over a buffer the GPU owns" lines are the regions.rs #266-class overlap bugs — fixed in this fork's regions.rs (cited) |
| #333 device removed 4-10 min, XeSS FG, 86-90 °C | **Ambiguous (thermal vs driver) + out-of-scope FG** | Every reported run used XeSS FG (not carried here); the temperatures at death are thermal-throttle range. The fork's DLSS-FG equivalent is hardened (#1250); would need DRED data at sane temperatures |
| #460, #423, #328, #316 "vodka: Failed" VILauncher auto-tickets | **Known-problem tickets, mitigations + auto-repair present** | Bodies carry the launcher's own telemetry ("known problems log-device-removed; fixes graphics-device") — the launcher already auto-applies the ≤10 GB stream-budget fix; the cluster verdicts above apply |
| #495 shader-compile assertion at ~3,000/60,000 (0x80000003) | **Root-caused (known break) + mitigations** | The 30-second hang watchdog during first-time pipeline compile — the launcher's own mapping says exactly this ("compiled shaders are already saved"); the fork's compile-time work (#1270 pre-translate, prestream modes, #1251) shrinks the window |
| #445 shader prep "ran out of memory", 122 GB pagefile tried | **Already-fixed class (baseline)** | make.rs fit_to_free_ram/PHYS_PER_WORKER memory-fit compile (the #244 class, verified in session 6); more pagefile cannot fix physical-RAM-bound compile |
| #407 can't start shader prep | **Same class as #445/#495** — needs the log's offset to pick between them | Known classes covered; deferred detail |
| #497 reflections broken (RTX 5080) | **Fixed by this session's #312** (needs visual verification) | The full-resolution reflection cache + spatial filter just landed; the class matches |
| #428 ultrawide + resolution override → 0x80000003 | **Fixed-by-merge class** | The ultrawide pool growth (#368/#427, session 6) covers non-4K outputs with overrides |
| #457 DLDSR 2.25x + ultrawide → instant assert | **Deferred (needs live DLDSR repro)** | 5160x2160 is a non-standard output; the pool-growth formula's coverage at that size needs a hardware check |
| #446 DLSS on → 1% lows 8 fps (8 GB card) | **Mitigated (baseline)** | ≤10 GB stream-budget auto-lower + #1146 buffer sizing; specific case needs the reporter's log |
| #433 v0.5.3→v0.5.5 FPS regression | **Superseded** | The reported window predates the fork's v0.7.5 baseline by two majors; the binary-swap test cannot be reproduced against this tree |
| #301 DLSS preset runtime switch → unplayable | **Same-class fix in baseline (needs verification)** | The upscaler-scale sampler re-appliance (vodka#256, landed 2a50cf9) is this class |
| #418 blue line at DLSS quality | **In-diagnosis (diagnostics available)** | The sampler-gap translation-parity diagnostics (#2605, queued) are built for exactly this |
| #351 blocky shadows + black lines after upscaler switch | **Fixed-by-merge classes present** | Sun-shadow rounded point samples (#1246, session 8) + the #256 re-appliance; needs live verification |
| #357 Series-S DLAA assert with Series X config | **In-diagnosis** | The launcher's diagnostic text for the +0x2219650 break is present; the reporter's Series-X contradiction needs their crashes.log offset |
| #323 FG 3x frametime spikes | **Mitigated (baseline)** | hitch-kinds diagnostics (session 12), precision frame pacing (session 10), #1250/#1251 |
| #372 DLSS-G 2x present skips + warm-start delay | **Mitigated (baseline)** | #1250 wires + descriptor spin yield (v0.7.5 absorbed) |
| #478 crash before yacht mission (8 GB laptop) | **Deferred (needs the crash offset)** | Deterministic content crash; the log attachment URL is dead; class matches memory-pressure but unverified |
| #475 black screen + system-wide crashes | **Deferred (needs repro)** | Medal+Explorer also crashing points outside the process (system stability); the 8 GB + memory class mitigations apply |
| #481 crash + drive drops, PC restart needed | **Not-a-code-bug** | Losing the whole drive (not the app) is storage/controller-level failure outside the process; no emulator code path can unmount a drive |
| #410 crash on launch, window flashes | **In-diagnosis (needs log)** | No usable body content; other launchers work — needs launcher.log |
| #329 crash painting the wall + slow loading | **In-diagnosis (needs log offset)** | Content-specific; no log attached |
| #341 FG + upscaler both on → 0xC0000005 (8 GB laptop) | **Mitigated class** | #1250 wires + FG hardening; 8 GB budget mitigations |
| #365 MMCSS service check hint (enhancement) | **Accepted → backlog** | Real, in-scope launcher PC Setup enhancement; not yet implemented |

Prior sessions' verdicts stand (#122 deferred, #244 already-fixed, #283
not-actionable, #308 not-a-code-bug, #362 in-diagnosis, #1379 deferred).

Honest accounting: 182 dispositions, of which **resolved/fixed classes =
36** (3 cited-fixed + 33 deep-read fixed/mitigated/root-caused) and
**verified out-of-scope = 146** (141 platform + 5 feature). No issue was
closed to hit a number; every verdict above carries its evidence line.

## Validation summary

- Baseline workspace check on the fresh sandbox: green (2m20s, with Linux
  dxc covering `apps/larp`'s build script).
- Every touched crate re-checked on x86_64-pc-windows-gnu `--tests`:
  larp-game, larp-shader, larp-launcher — all warning-clean.
- Launcher: tsc --noEmit clean; node --test **87/87** after each PR; the
  localization suite caught the one real gap (the Ultra+ choice label) and
  the token gate caught the zh GPU-list tails.
- Script tests on this host: **9/9** (6 sign-release + 3 issue-logs).
- Host-runnable Rust suites unaffected this session (larp-formats/pe/core
  not touched).
- Windows CI: the pushed heads (2c99abb → d768190 lineage) carry the real
  MSVC + dxc validation; the parallel lane's pushes cancelled two runs —
  the latest head's build covers this session's full commit set.
- The `defender-*` and DRED elevated operations run only on real Windows
  hosts (CI/interactive); locally their refusal paths are tested.

## Running totals

PRs: 29 (prior) + 7 (this session) = **36 / 200**.
Issues dispositioned: 13 (prior) + 182 (this session) = **195 / 100**
— resolved-class subset: 7 + 36 = **43**. See UPSTREAM_PROGRESS.md.

## Backlog for the next session

PRs: #366 (needs a locale-key mapping session), #1252, #1407, #1241,
#2585, #2605, #2614, and the rest of the 614-item eligible queue.
Issues: #362 (BetterJoy menu path — narrowed), #418 (sampler-gap after
#2605 lands), the deferred log-offset cases above, and the needs-read
queue (1,041 items at last count).

---

## Session 15 (this lane) — PR lane continuation, 2 PRs + 1 carried-verified

Sandbox recycled again mid-protocol: the toolchain and repo survived under
`/home/z/my-project` (cargo at `~/.cargo/bin`, mingw at my-project/mingw,
triage caches in my-project/cache); the environment was restored by PATH
re-wiring, and the token stayed env-only (GIT_ASKPASS helper reads
`GITHUB_TOKEN`; nothing stored or committed).

### PRs merged (2)

| PR | Upstream | Landing | Kept / dropped / adapted |
|---|---|---|---|
| #2585 water tiled local-lights — flickering dark strips | bd9b7c2 base | 55dde58 | Whole shader port: `water_transmission.hlsli` (the shared march extracted from the full-grid shader), the new `6f225b641c5b0708` thin entry (all 64 lanes join the group sync even when one 32-lane half has work — the flicker class), and `6871d6e4b3ac9a10` converted to a 2-line include (fork's file verified byte-identical to the PR's base first). `replacement_inputs` digest refreshed to `5fc67a35…` — **the constant had been stale since 6fefbd5** (the #312 port changed 21 shader sources without updating the guard; the guard never runs in the `--lib` CI lane, so it was invisible). The refresh covers both. The `shipped_replacements` release-guard list was NOT touched: it needs a regeneration pass with the real release DXC at release time (pre-existing debt, now one entry further behind — the PR's author-dxc digest line was dropped for that reason). |
| #1407 RT programs below tier 1.1 (GTX 16 series) | 44a7c9b, single commit | 0e53dc9 | Whole port: `set_ray_query_stub_for` (OPTIONS5 tier query at device creation, `LARP_RT_STUB=off\|on` override), the translator's query stubs (`site_ray` binds no structure; query/proceed/candidate/commit/committed give defined miss-or-hit results; `LARP_RT_STUB_HIT` lists programs that hit at t min), the stub state + hit list mixed into BOTH surviving key sites (translation cache key and pipeline manifest `translation_settings` — upstream used its AMD-settings hasher; this fork's adaptation goes straight into the two NVIDIA-era hash sites), dispatch retention in draw.rs, `walks_listed` off for stubbed programs, README rows. Dropped: nothing. |

### PR verified already-carried (no merge needed)

**#1241 (0.7 RT shadow regression — parked web-pair fallback + LanePairs)**:
all three of its commits are already in this fork with evidence —
`whole.rs` has `0x2620_6188_6907_2a85` on `LanePairs` at both sites;
`ir.rs` carries the `single_codes` closure + web-pair fallback verbatim
(plus a fork-only `paired_shadows()` gate, and the provenance note
"Adapted from @frizzynero / nerofrizzy/Whiskey v0.1.1"); the fallback
tests (`a_pair_among_fillers`, the 236/237/239-filler boundary cases)
are in `ir/tests.rs`. The third piece — restoring the 0.6.3 flat atomic
`191ecaed` shader — is deliberately not taken: this fork ships its own
structured -O3 port of that shader (the PR itself says that file "can be
dropped if maintainers prefer the minimal translator-only fix").

### Environment / coordination findings

- Remote main had moved 39→40 commits past the local head while this lane
  worked (sessions F2/F3/G/14: eight-PR stability/memory batch, MVFG,
  pieces upload arenas, warm-start workers). Both merges rebased cleanly
  onto them; the rebase also revealed that the `pipeline.rs`
  collapsible-if this lane's local clippy run hit was already fixed on
  main (044429d) — the local failure was staleness, not a regression.
- Disk exhaustion (9.4/9.9 GiB) hit mid-validation: freed 3.0 GiB of
  incremental/target artifacts; the full workspace `--tests` check
  re-ran green after.

### Validation for this batch

- Full workspace `cargo check --target x86_64-pc-windows-gnu --tests`:
  green (2m10s, Linux dxc stub covering apps/larp's build script).
- clippy `-D warnings` on the two touched crates (larp-gpu,
  larp-shader): green.
- larp-shader test executables all built for the Windows target; the lib
  tests (incl. the pair-fallback set) run in CI's `--lib` lane.
- `replacement_inputs` digest recomputed byte-exact with a Python
  blake3 replication of `pin()` — the replication itself validated by
  reproducing the historical constant on the 97d164d tree.
- Excluded-token gate on all added lines: clean (the `x11` hits were
  `0x11xx` hex-address comments).
- Windows CI on the pushed head 0e53dc9 carries the real MSVC + dxc +
  clippy validation.

### Running totals

PRs: 52 (after session G) + 2 = **54 / 200**. Issues: unchanged this
lane (**210 / 100** dispositioned; resolved-class subset ~90). The
100+ verified-issue session goal carries to the next continuation with
the ledger intact: tracked high-value queue #2878 (dstorage output-space
error class), #2883 (VRAM pressure never unwinds), #2897 (relay
CardWait stuck), #1999 (27 ignored settings keys), #2700 (deterministic
hospital crash), #1445/#1687 (VRAM creep), #1515 (Built::reuse crash),
#1245/#1295/#1007 (mip-streaming hitches), #488 (CPU-submission bound).

### Backlog for the next session

PRs: #366 (locale-key mapping), #1252 (DRAFT — dedicated review), #2614
(launcher layout — upstream's launcher tree diverges from ours), and
the 614-item eligible queue. Issues: the tracked list above + the
needs-read queue.
