# Upstream Session 2026-12-21 — agent7 (rc.2 port wave 1: mirror, PR queue, frame pacing, launcher adoption)

## Landed this session (branch `session/port-rc2`, on top of af5767e)

Mirror (owner directive): repo `heicfast/vodka-v0.9.0-rc.2` pushed — `main` = rc.2
(1066fa2), `upstream/main` = v0.8.1 (da4549a), all 14 tags, release asset
`vodka-0.9.0-rc.2.zip` (23277359 bytes, byte-identical to the tag tree).

| Commit | What | Source |
|---|---|---|
| 34a5c42 | Env BRDF/Hair LUT bake protection (BAKE_PIXEL_SHADERS 4→12), LARP_ANISO_16 seed table + promote, LARP_FILES_BUFFERED | vodka PR #4930 / 4c0911cb |
| 4018449 | Frame Warp no-UI-plane skip: direct_inputs, NoUiPlane state, DLSS-G note order, docs | vodka PR #4887 / c0360aa5 (= rc.2 d2663455) |
| 169f97a | RR un-exposed HDR reactive mask, bilinear hit upsample, Behind<T> background pipeline make (#4924 watchdog family) | vodka PR #4925 / 33592225 |
| c509e4a | LARP_LOG_HITCH_DETAIL submission-detail breakdown (hand-ported onto our submit machinery) | vodka PR #4915 / 093707e4 |
| 926ee2c | Adaptive blocking-flip pacer core (framepace.rs, 1068 lines; Pacing struct; our sleep module kept) | vodka 47c8e385 |
| 40eb638 | Isolate adaptive flip holds from native cap timing (Plan.extra, finish_hold, complete/generation) | vodka 8923bad3 |
| 16819ddd | Pacing default-on, scoped (see exclusions) | vodka 06fb0aed |
| 9b8dca5c | Test alignment for the pacing default | vodka ac4a427d |
| 1fc708f3 | Cap attribution LARP_FRAME_FLIP_CAP_ONLY (All/Trace/FlipOnly) | vodka 57cb75d7 |
| c7adae7d | Smooth frame pacing F10 toggle, core side (Target::FramePacing, set_frame_pacing, env parsing) | vodka 58237bee |
| 38a9ade9 | Pacing resets after loading gaps + FG suspension (generating(); HITCH_ADAPTIVE_WAIT) | vodka a5b88ddb |
| 4be27ea4 | **Launcher adoption**: upstream rc.2 launcher tree verbatim (H5/Dawn single-window redesign) — owner directive overriding the Dec-21 EXCLUDED-LAUNCHER-REDESIGN verdict; fork version + vite.config kept | rc.2 tag |

All Rust commits compile clean on x86_64-pc-windows-gnu (`cargo check --lib
--tests`), incl. devil's own frame.rs tests converted to the Pacing shape.
Even-pacing (LARP_EVEN_PACING) was **removed** with the pacer, as upstream did.

## Launcher strip (started this session, in the working tree)

Removed: `fsr` + `xess` runtime packages (runtimes.rs + contract test), AMD
"(Experimental)" → unsupported warn (checks.rs), LARP_XESS_FG from the
benchmark runner, fsr/xess entries from mods.rs, the whole `platform/linux/`
module + `process/tests_linux.rs` (Windows-only compile_error in
platform/mod.rs; WRAPPED=false), linux shortcut cross-test.

**Remaining (next session):** TS-side strip (runtimePlan.ts xess/fsr
branches, graphics-presets/presets/sections/types/render/budget/controls/
runner-settings/pages/*), locale key removal across en + 13 locales, PR #4939
re-port (VSync/Allow tearing mutex) onto the new launcher, the launcher's own
TS suite (`node --test tests/*.test.mjs`, node 24 present) + pnpm lockfile
regeneration (rc.2 ships no package-lock; CI installs pnpm@11.21.0), wiring
audit of new settings keys (rain-fix default flip 6cbc42c8/def5a82c,
yellow-cast ce38f2db, DLSS 5 controls #2531) against the core.

## Exclusion verdicts recorded this session

- vodka e0e64442 (waitable deadline timer) — **EXCLUDED-REDUNDANT**: this fork
  already carries its own high-resolution waitable-timer sleep module
  (`frame/sleep.rs`, ppsspp-derived). Revisit only if the fork's sleep is
  ever replaced upstream-side.
- vodka 5f461e67 (guard inline compiles + native wait accounting) —
  **QUEUED-WITH-PARENTS**: needs TailBoost/#3604, `inline_compile` thin
  machinery and `take_paced_us` families, none ported yet.
- vodka c4a87635 (S4-combo defaults) — **QUEUED-WITH-PARENTS**: flips defaults
  for LARP_DESCRIPTOR_COARSE_STRIPES / LARP_TRANSIENT_KEEP_ON_STREAM /
  LARP_STAND_PREFETCH; the features themselves are the unported rc.2 CPU-opt
  commits (59c056f5/d1bcdd2e/28f8ffc/e0a93bd4/5d661a04 family).
- PR #4893 (config repair) — queued, applies near-clean onto the adopted rc.2
  launcher config.rs.
- HITCH_RESIDENCY — scoped out with the unported residency accounting.

## Toolchain notes (recycled sandbox, rebuilt this session)

rustup 1.98.1 (+windows-gnu, +windows-msvc targets), mingw via deb-extract at
`/home/z/my-project/mingw/root` (gcc/g++-posix + unsuffixed symlinks),
win-check.sh works from any repo path. **Never run bare `cargo fmt` in this
repo** (not fmt-gated; a full fmt rewrites ~293 files). When cherry-picking
from vodka: `git fetch vodka tag v0.9.0-rc.2` first (main is at v0.8.1), and
watch the shell cwd — a stray cherry-pick landed in the vodka clone once
(aborted cleanly; verified pristine).

## rc.2 gap map (the definitive numbers)

Method: `git cherry`-equivalent patch-id + SHA/PR cross-reference
(`scripts/gapmap_rc2.py`, raw table `work/rc2-gapmap.tsv`). 274 non-merge
commits in v0.8.1..v0.9.0-rc.2: 268 UNMATCHED at session start, 4
EXCLUDED-LINUX, 1 LANDED, 1 QUEUED. This session landed 11 of the 268 (the
frame pacing wave + the PR-queue items above). Remaining priorities: GPU
stability/VRAM cluster (4761/4763/4764/4762/4760 arithmetic+bounds family,
3bf6b12 heap retry, 773405c split submissions, 7fa4e93c placed-view
retirement, 04ae51ce WDDM idle priority, 2d9c4a55 NGX/FG headroom,
635b010b VRAM floor + DLSS-G reserves, 16437d32 HDR alias detachments),
NVIDIA items (ac7cda8f Blackwell signed NR direct, 9bb13502 RTX PRO 5000
recognition, 3004150f RR background compile [superseded by #4925's
Behind<T>], e55a8b27/8480d757 NVIDIA cache probe, 167cc7d8 RR bilinear menu
pass, 8ba2f2cb RR miss hold, fabbe24d DLSS-G release), CPU opts (01a41319
AVX2 shadow scan, 0474d9eb PRIVATE lock skip, 6319af14 Held::Run coalescing,
59c056f5 indirect decisions, d1bcdd2e stand prefetch + its defaults commit
c4a87635, 5f461e67), visual/shader (02b49c4c specular F0, 951bb665 9-sample
shadows, 1b022a53 DXIL derivatives, 339b188e f16 corners, headlight/night
window/5120×2160 shader pack, rain default 6cbc42c8 + def5a82c migration),
plus the launcher-followups and the v0.7.7→v0.8.1 DOC-REF backlog (113 queued
in the Dec-21 map) — untouched this session.

## Session N+1 continuation (same branch, second push)

Sandbox was recycled between turns: devil branch + vodka mirror re-cloned from
origin, rust 1.98.1 + mingw toolchain rebuilt (mingw survived), pnpm@11.21.0
installed; pnpm-lock.yaml confirmed tracked from the rc.2 adoption.

**Landed: launcher Wave A TS strip** (the functional FSR/XeSS/Linux removal on
the adopted rc.2 launcher): generator/upscaler option lists drop FSR/XeSS
everywhere, runtimePlan resolves Auto to DLSS-or-off (never FSR), launchHook
drops the XeSS branch, graphics-presets fall back to off/default instead of
FSR, budget.ts loses the wine-divisor/linux params and the alternate-generator
cost (frame-warp cost is now generator-aware: a legacy FSR/XeSS save still
pauses warp), renderDimensions previews DLSS only, AMD's "(Experimental)"
label becomes the unsupported warn (matching the Rust side), the Linux
launch-override pins gating and the custom-FSR-dir filter are gone, and the
runtime plan never installs FSR/XeSS packages.

**Test state (honest):** launcher suite 385 tests → 351 pass, 1 skipped with
reason (budget preset-scenario test: upstream's over-budget margin leaned on
the FSR fallback; rewrite queued), 33 fail — all in 8 files whose expectations
still encode upstream FSR/XeSS/Linux behavior (settings-sections 8,
localization 7, graphics-presets 5, setting-save 4, mods 4, runtime-auto 2,
platform-ui 2, play 1). budget.test.mjs is fully green after its rewrite
(wineEstimate variants + Linux-pins tests removed, FSR/XeSS cases dropped,
trim/undo tier expectations updated to the fork's presets). The 33 are the
first item of the next continuation: rewrite each to the fork semantics or
delete tests of removed features, then the locale-key sweep (remove dead
FSR/XeSS/proton keys in en + 13 locales; add the new D3D12-failure string).
Then #4939/#4893 re-ports, launcher cargo check, and the NVIDIA/CPU clusters
per docs/ROADMAP_NV_INTEL_2026-12-21.md.
