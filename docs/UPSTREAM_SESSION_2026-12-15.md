# Upstream Session — 2026-12-15 (Session 6)

Protocol: upstream PR & issue triage/fix/merge per the integration brief.
Upstream: skuza-oss/vodka (GPL-3.0, same license family as this fork).
Base: fork main f223f3f; upstream/main at 926b76c (v0.7.5 era, +92 commits
past our v0.7.3-era fork point).

## Phase 1 — full triage

All 678 open PRs and 1283 open issues (1961 items) fetched via the REST API
and classified: `docs/UPSTREAM_TRIAGE_2026-12-15.md`.

- ELIGIBLE: 614 PRs / 1568 issues (NVIDIA 156/809, SHADER 166/196, GENERAL 110/263)
- MIXED: 182 PRs / 300 issues (split manually when processed)
- EXCLUDED: 342 items (AMD 49+297, Linux 13+75, XeSS/Arc 2+20)

Low-numbered PRs sit closest to our v0.7.3 base and cherry-pick with the
least conflict; high-numbered PRs increasingly depend on v0.7.4/v0.7.5
infrastructure this fork does not carry.

## Phase 2 — PRs merged (10)

Every merge passed: manual diff review, excluded-token gate (radeon/rdna/
amdgpu/fsr/anti-lag/xess/arc/wayland/x11/mesa/drm/macos/bsd scan of added
lines — all clean), and a Windows-target (x86_64-pc-windows-gnu) compile
check of every touched crate.

| PR | Upstream commits | Landing commits | Mode | Kept / dropped |
|---|---|---|---|---|
| #1020 XMA quant_step 5-bit extension bounds | c4e5b96 | 6c8f55f | cherry-pick -x | All; tests-module conflict resolved both-sides (our carry tests + PR tests). larp-formats 95/95 host run |
| #1324 saves: wrapped blob sizes | c3cd9e6 | e8af013 | split (tests only) | Fix hunks dropped: v0.7.3 baseline already carries blob_size/read_payload/layout. Took the 3 regression tests |
| #1065 FAST_MUL_LEGACY vs v_cmp_class 0x204 + fail-safe | e241eac, eeddf29 | 16f97dd | re-implementation | Both commits' core semantics ported onto this fork's depth-based may_be_non_finite (upstream moved to a node budget). Dropped: legacy_mul_zero_guards diagnostic + the 278-line NativeProgram test harness (needs v0.7.4 lower.rs). Added 2 unit tests + mojibake fix |
| #895 mnk Horn key | c3a5ff5 | e6f2000 | split | Fork's horn implementation (from the earlier harvest) is finer-grained (driving_buttons/driving_shortcuts gating, Horn=none, both-side modifiers, Y=N legacy conflicts) — kept ours per the conflict checklist. Took LS ControlMeta wording, menu-row horn mention (kept fork's N default), 9 launcher locales |
| #1248 RT counts buffer off the bus | d653f80 | 46dd8b6 | cherry-pick -x | All (diagnostics builds keep the mapped shared buffer) |
| #1321 pipeline disk-cache hit zero-copy | b218d22 | 44115e5 + 8dee0f6 | cherry-pick + adaptation | Zero-copy payload borrow through this fork's Attempt{cached} (upstream Attempt gained a name field we don't carry). 8dee0f6 restores a test-boundary brace lost in the both-sides tests merge. Tests: fork's + PR's both kept |
| #1124 nvprofile --mb | dab57af, 9981dba | 6dbc85b, 53a1ce0 | cherry-pick ×2 | Both commits. Dropped: upstream's on_wine() early-out (no such helper on this fork; Windows-only distribution). Kept fork's Command::Cpu arm alongside the new Nvprofile{mb} |
| #1291 heap pass claim-before-lock | 85b2e01 | abc7fc7 | cherry-pick -x | All; tests imports merged (HeapPass + fork's Mirrored/View), both test suites kept |
| #368 ultrawide Series X back-buffer pool | 7ccd530 | (see git log) | cherry-pick -x | All, clean |
| #427 Series S heap/page rows after ultrawide | 8793196 | (see git log) | cherry-pick -x | All, clean |

### Skipped / not merged (with reasons)

- **#856 dstorage zlib cut trailer — DUPLICATE.** The v0.7.3 baseline already
  fixes #820/#827 with a stricter mechanism (archive re-read + checksum
  verification, .rpf + 64 KiB scoped) than the PR's generic raw-deflate
  fallback. Taking it would loosen correctness.
- **#1110 launcher bindings fallback — DUPLICATE.** Baseline carries all
  three functional commits' equivalents, with finer behavior (dataDir change
  reloads bindings only when no file is pinned) and the matching tests.
- **#1059 DLSS-G stall recovery — EXCLUDED-LINUX context.** The detector and
  telemetry are Proton-conditioned ("no driver support under Proton"); the
  fork is Windows-native and its dlssfg.rs is a fork-specific rewrite.
- **#2600, #2608, #2613 — BLOCKED.** Depend on v0.7.4/v0.7.5 infrastructure
  this fork does not carry (texture_threads/pool_workers rework,
  neural_rendering launcher keys, WarpState status machine). The fork's
  framewarp.rs is a different, newer NGX-backend implementation.
- **Not yet processed (backlog for next session):** #312, #366, #381, #383,
  #411, #415, #426, #432, #453, #518, #833, #1146, #1241, #1246, #1247,
  #1250, #1251, #1252, #1270, #1273, #1294, #1347, #1407, #2585, #2605,
  #2607, #2610, #2614 and the rest of the 614-item eligible queue.

## Phase 3 — issues dispositioned (6)

| Issue | Verdict | Evidence |
|---|---|---|
| #299 Ultrawide+SeriesX startup int3 | **Fixed by this session's merges** (#368 + #427 are its fix PRs) | Both merged; back-buffer pool grows at non-4K and the capacities hook accepts Series-X-grown Series-S sites |
| #244 pipeline compile LLVM OOM | **Already fixed in baseline** | make.rs fit_to_free_ram/PHYS_PER_WORKER cite #244 directly; low-memory throttle log line matches the issue's report |
| #308 0xC000001D "AVX-512" on Zen 3 | **Not a code bug** | Upstream maintainer root-caused: on-disk bytes differ from in-memory bytes (c5 f8 59→fc) — external overlay/injector or platform instability; MemTest86 clean, BIOS update resolved it. No VODKA code path writes that page; all patches verify original bytes first |
| #122 long-session stall → watchdog | **Deferred (needs live title)** | Stall watchdog ("no frame begun for 20 s") + thread stacks exist (stall.rs). Underlying title-main WaitForSingleObject hang is unsolved upstream too; cannot reproduce without a live 5-hour session |
| #283 "cache VFS format" | **Not actionable** | Body is an LLM prompt-style task spec injected into the issue tracker (treated as data per the untrusted-content rule); no concrete defect or design request to act on |
| #362 BetterJoy virtual pad: no menu input | **Diagnosed, fix pending** | Full input path audited (SDL source selection, plug() — which DOES publish the initial snapshot, Packets is log-only, poll/menu_input joining). Root cause narrowed to the SDL-source menu path but not yet isolated; no fix claimed |

Honest accounting per the brief's no-fake-fixes rule: **0 new issue-fix
commits authored this session** — the six dispositions above are the
verified outcomes (fixed-by-merge, already-fixed, external, deferred,
not-actionable, in-diagnosis). No issue was force-closed to hit a number.

## Validation summary

- Windows-target checks green for every touched crate: larp-formats,
  larp-shader (lib + test harness compile), larp-hle (lib + test harness
  compile), larp-gpu (lib), larp-ultrawide, apps/larp (lib).
- Host-side real test run: larp-formats 95/95 (incl. #1020's new tests).
- clippy clean on larp-shader (the crate with re-implemented logic).
- Test-binary compilation for larp-gpu/larp-hle/apps/larp is deferred to
  Windows CI: the sandbox filled its 10 GB disk twice building Windows test
  harnesses (documented; artifacts cleaned each time).
- Windows CI on the pushed head: status at report time below.

## Token hygiene

The session token was used only inline via env/headers, never written to any
file or commit. It was pasted in plaintext chat (twice) and must be revoked
and rotated now that the session is over.

---

# Upstream Session — 2026-12-15 (Session 9, parallel lane)

Ran in parallel with another lane's session 8 on the same date; the fork's
main had already absorbed the v0.7.5 tail by the time this branch landed,
so Part A below records the work as done (and validated) here, dropped at
rebase in favor of the equivalent commits already on main.

Protocol: finish the v0.7.4/v0.7.5 absorption, then the eligible PR backlog in
priority order (memory/disk and stability first). Environment rebuilt from a
fresh sandbox: rustup 1.98.1 + x86_64-pc-windows-gnu, Debian mingw-w64
cross-toolchain (debs extracted without root, plain-name symlinks for the `cc`
crate), stub `dxc` so `apps/larp`'s build script passes local checks (real
shader compilation stays on Windows CI).

## Part A — remaining v0.7.5 absorption

| Upstream | Landing | Notes |
|---|---|---|
| vodka 3ab56a9 (audio/sched: 8C/16T crackling, prep_ms priority inversion) | 36b4b07 | cherry-pick -x; CHANGELOG resolved by hand after the 0.7.4/0.7.3 sections diverged |
| vodka 926b76c (1-click Reflex 2 Frame Warp runtime installer, v0.7.5 bump) | 8c5e369 | re-implementation: package entry + inline catalog contract test (fork's 10-package layout, fsr/xess entries never carried), framewarp status text, docs, controls + 13 locales (upstream translations), get-runtimes.ps1 DLSSLATEWARP, version 0.7.3 -> 0.7.5 |
| vodka a96eef4 | not applicable | managed-envs contract test needs the v0.7.4 process.rs rework this fork does not carry |
| vodka 9aee551 (QA2 strings) | not applicable | Linux-runner/QA2 launcher UX is not on this Windows-only fork; the keys have no consumers here |
| vodka fba7fab / 3e27ded (changelog syncs) | folded into 36b4b07 / 8c5e369 | |
| vodka eeb86ae (sidecar preservation) | already carried | runtime behavior verified present (translate.rs refused counts); upstream's addition is packaging-CI tests |

## Part B — fork regressions found and fixed (not upstream issues)

1. **Windows CI "tests + clippy gate" red since d1f333a** (session 7 left
   dead `Mirrored`/`View` test imports in `draw.rs` after the AMD-adapter
   test was excluded). Root-caused from the failing run's logs; fixed in
   9793628 and reproduced/fixed locally with the same gate
   (`RUSTFLAGS='-D warnings' cargo check --target x86_64-pc-windows-gnu
   --workspace --lib --all-targets`).
2. **Launcher latent compile breaks** (neither Windows CI job on `main`
   compiles the launcher, so they were invisible): `same-file` used but
   never declared in Cargo.toml; `Hybrid` lacked `Clone`/`Debug`; dead
   XeSS-FG `saved_settings` read (a full settings parse per launch) and
   unused `launcher_settings`. Fixed in fc153af; launcher now type-checks
   warning-clean on the Windows target.

## Part C — PRs merged (8)

Every merge passed the excluded-token gate (0 hits in added lines) and a
Windows-target `-D warnings` check of every touched crate, `--all-targets`.

| PR | Upstream commits | Landing commits | Mode | Kept / dropped |
|---|---|---|---|---|
| #1273 cache pruning + superseded blobs | f9be3ca | e1247ae | cherry-pick -x | All (based on the fork's own merge-base 0585b408) |
| #2607 30-day-unused cache entries | a59204d | 2670573 | cherry-pick -x | All + README (0.7.4-era changelog section added); `larp-pipeline` gains windows-sys + `age.rs` (430 lines, Windows-gated tests) |
| #833 larp-pe TLS callback bounds + tests | 4272bf9, 718bc78, 2634bbf | 8defd30, b817361, 40e9321 | cherry-pick ×3 | All; **larp-pe 22/22 run on this Linux host** |
| #1251 skip draws of brand-new pipelines (LARP_PIPELINE_SKIP_NEW_MS) | 19d9369 | 4cd2fd8 | cherry-pick + resolution | All; conflicts resolved both-sides (fork's `Pending::evidence` diagnostics field kept beside the new `skipped_since`); fork's `test_shader`/`guard_shader` helpers gained the PR's new `stores_any` field |
| #1294 pieces state priority raise | 16bbe47, 960f3d9 | 66cf2aa, 5c95a26 | cherry-pick ×2 + resolution | Priority machinery + raised_tests kept; **dropped `free_tests`** (tests the v0.7.0 `Free`/`BLOCK` free-list API the fork's newer BTreeMap free-list replaced) |
| #1146 smaller whole buffers where reserved off | 5e47513, 8100a2a | 7cac5d5, 3cff3d7 | cherry-pick ×2 + resolution | All; dead `on_wine()` (re-added by the diff context) removed again — the fork deleted it in the AMD-removal fallout; env-list conflicts combined |
| #1250 DLSS FG depth without chain-link fences (LARP_FG_WIRES) | 795beee | 5ddf9ca | cherry-pick + resolution | fgwires.rs/.hlsl + `wires_for` wiring kept; **dropped from lib.rs: `ffx`, `fsr`, `xess`, `xefg`, `fsrfg` modules (excluded)**; PR's `feature`/`refused` fields not carried (fork's dlssfg rewrite manages that state elsewhere); v0.7.0-era `show`/`present`/`catch_up` methods not carried (fork's rewrite moved them) |
| #1270 pre-translate unique startup shaders | 02b6ddb | 9816618 | cherry-pick + resolution | All; `left_out_on_amd()` AMD GLASS-prepass filter dropped (no AMD path on this fork — nothing is ever left out); `translation_outcome` adapted to the fork's `Variant` (upstream: `quad: bool`); both sides' tests kept; `cached()` now `#[cfg(test)]` (lib callers all moved to `cached_outcome`) |

### Memory / disk impact (the session goal)

- #1273: translator-change pruning of `cache/shaders` + superseded pipeline
  blobs (on by default, `LARP_PRUNE_CACHE=0` opts out).
- #2607: 30-day-unused cache entries removed in a background thread 90 s
  after start (`LARP_CACHE_MAX_AGE_DAYS`, `0` keeps everything).
- #1146: whole-buffer fallbacks shrink (positions' pool 384 MB vs 512 MB;
  streamed geometry 64 MB default via `LARP_PIECES_WHOLE_MB`; empty large
  buffers freed after 5 s).
- #1251: brand-new-pipeline draws skip after 4 ms instead of freezing the
  frame (a hitch AND a wasted-frame reduction).
- #1270: cold-start shader translation spread over spare cores.

## Part D — issues dispositioned (1)

| Issue | Verdict | Evidence |
|---|---|---|
| #1379 launcher "old cache cleanup setting and update prompt" | **Deferred (partial)** | The engine side landed this session (#1273 + #2607 give `LARP_PRUNE_CACHE` and `LARP_CACHE_MAX_AGE_DAYS` with age-based background pruning); the launcher UI setting and update prompt are still to do |

No upstream issue was closed to hit a number. The two fork-infrastructure
fixes (CI gate, launcher compile breaks) are not upstream issues and are
counted separately in Part B.

## Validation summary

- Windows-target gate (`RUSTFLAGS='-D warnings' cargo check --target
  x86_64-pc-windows-gnu --workspace --lib --all-targets`): **green** for
  all 16 commits' final state.
- Host-runnable suites: larp-pe **22/22**, larp-core **33/33**,
  larp-pipeline **14/14**.
- Launcher (`cargo check --target x86_64-pc-windows-gnu` in
  launcher/src-tauri, dist stub staged): **zero warnings** after fc153af.
- Excluded-token gate: 0 functional hits across all 16 commits.
- Windows CI (msvc, real dxc, real test runs) validates on push.

## Backlog for next session

#312, #366, #381, #383, #411, #415, #426, #432, #453, #518, #1241, #1246,
#1247, #1252, #1270-pipeline-rest, #1347, #1407, #2585, #2605, #2610, #2614
and the rest of the eligible queue. #381/#383 (GTX 10 / MVFG) are large
multi-commit re-implementations that deserve a session of their own.
