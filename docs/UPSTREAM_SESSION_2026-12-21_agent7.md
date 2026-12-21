# Upstream Session — agent7, 2026-12-21 (rc.2 window: v0.8.1 → v0.9.0-rc.2)

Mission (maintainer directive): import the v0.9.0-rc.2 release source (it
exists only as the upstream release archive; upstream `main` is at v0.8.1),
publish a verbatim mirror, and port the window's commits into this fork —
v0.9.0 launcher UI updates semantically onto the v5 layout, core↔launcher
wiring verified, AMD/XeSS/Linux hunks stripped, no fabricated support.

## Environment (rebuilt this session; next sandbox: reuse this recipe)

rustup 1.98.1 (minimal + windows-gnu std) at `~/.cargo`; mingw posix debs
extracted to `/home/z/my-project/mingw/root` with unsuffixed symlinks
(`win-check.sh` expects exactly that path); Linux DXC 1.8.2502 at
`/home/z/my-project/dxc-dist/bin/dxc` (`DXC` env, feeds apps/larp's build
script); `work/env.sh` exports PATH/DXC/`CARGO_BUILD_JOBS=1` (2 CPU / 4 GiB —
default parallel cargo OOMs); launcher `npm ci` done (node_modules 65M).
Gates run this session: `bash scripts/win-check.sh -j 1` (workspace,
windows-gnu) — green at baseline `bc9cf3a`; per-crate
`cargo check --tests --target x86_64-pc-windows-gnu`; `npx tsc --noEmit`;
`node --test tests/*.test.mjs` (130/130); `cargo test -p larp-game --lib`
(host-executed, 79/79). The RUSTC setsid wrapper was NOT needed in this
sandbox instance (cargo children survive; agent1-Q's supervisor finding was
theirs).

**Launcher windows-gnu gate restored**: the launcher crate had not
compiled on any target — `hardware_info` lost its `#[tauri::command]`
(`b445b356`'s restrict_search_path port). agent4's `d49dd54` and this
session's repair raced; theirs landed first, mine twin-dropped at rebase.
After the fix `cargo check -p larp-launcher --tests --target
x86_64-pc-windows-gnu` is green and usable as a gate.

## Mirror

`heicfast/vodka` — verbatim GPL-3.0 snapshot of the rc.2 release archive
(main + annotated tag `v0.9.0-rc.2`); zip SHA-256 in the initial commit;
zip == tag tree verified (`diff -qr`, one line). Compliance scan of both
trees: zero PE/ELF/MachO binaries, zero console/game-asset red flags.

## Landed this session (all pushed to origin/main)

| Upstream | Fork | What |
|---|---|---|
| `a1ef48f` | `db2dfcd` | explicit output sizes take precedence over the Ultrawide ini: hooks `budget_now` drops the pending flag; mods `ResolutionPath::{Title,Hosted,Ini}` replaces `unlisted_resolution`; launcher emits `LARP_ULTRAWIDE=1` only for Auto; new tests both sides |
| `3592afc` | `24f252d` | 24-size resolution catalog + `Aspect`/`aspect_group` in larp-game; `host_covers_size` gate in larp-ultrawide; four new back-buffer budget classes; launcher 24-entry `resolutionChoices`; budget fixtures recomputed to this fork's model (7.16/6.68 GB @ 24 GB card) |
| `6662e03` | `56106c8` | aspect derivation + grouping: new Aspect ratio row above Resolution; resolution select collapses to the picked aspect's sizes / aspect-grouped optgroups on Auto; Ultrawide dims with the explicit-resolution hint; 13 locales gain the 4 keys, 2 orphaned keys dropped |
| `c4f91bb` (doc hunk) | `6d40526` | ultrawide module doc updated to the landed 24-size/precedence behavior; rest of the commit redesign-internal (SKIP) |
| docs wave | `6d40526` | CHANGELOG Unreleased section; gap-map verdict table; record-book lane entry + progress |

## Verdicts recorded (docs/UPSTREAM_GAP_2026-12-21_RC2.md)

- `96ea742` SKIP-NO-SURFACE (icon-only reset buttons — no label overflow).
- `8b2ad43` SKIP-ALREADY-CARRIED (native `<select>`: keyboard + theming
  inherent; the commit is redesign-internal dropdown.ts machinery).
- `9594fd7` SKIP-ALREADY-CARRIED (`formatChoiceLabel` already renders ×;
  no stepper surface in v5).
- `3592afc` display half + `6662e03` display hints SKIP-NO-SURFACE (fork
  launcher has no display facts; Auto stays console-budgeted — standing
  `94ca6b8c` verdict; upstream's own AUTO_SIZES gate keeps new presets
  manual-only anyway).
- VIrage rows DEFERRED-VIRAGE (benchmark surface depends on upstream's
  VIrage runtime download contract the fork never carried).

## Continuation (next session, in order)

1. **P arc — adaptive frame pacing** (the v0.9.0 headline): `47c8e38`
   (engine, 1335 insertions: new `crates/larp-gpu/src/frame/framepace.rs`
   [provenance a310a04f] — `Pacer` behind `LARP_FRAME_PACING`, `arrived(now,
   interval_us)` → hold; frame.rs gains `pacer:
   Option<Arc<Mutex<framepace::Pacer>>>`, `flip_pacer`, try-lock in the
   present/hold path — mind the lock-ordering note "no caller holds CLOCK
   over a sleep, Reflex call or log"; manifest identity adds
   `LARP_FRAME_PACING` beside `LARP_FRAME_RATE`/`LARP_FLIP_REBASE` etc.)
   → `8923bad3` (isolate holds from native cap) → `a5b88ddb` (reset after
   loading gaps + during live FG) → `e0e64442` (reusable waitable deadline
   timer) → `57cb75d` (cap attribution split) → `58237bee` (F10 + launcher
   Smooth frame pacing toggle, 13 locales, settings catalog) → `06fb0aed`
   (S4-combo defaults — benchmark-verified upstream; land default-on with
   the `LARP_FRAME_PACING=0` kill switch, flag for hardware A/B on the
   RTX 5050 runner) → `ac4a427d` (test alignment).
2. **N arc** (xefg/fsr hunks stripped everywhere): DLSS 5 NR controls
   `10616aaf` (#2531), NR pass count `e061d58`, RTX 50 signed model
   `ac7cda8`, RTX PRO 5000 `9bb1350`, NR atomic saves `92f2070`; RR:
   `8ba2f2c`, `167cc7d` (probe first — agent6's #4925 may carry halves),
   `2d46a58`, `72a165b`, `5f2120c`, `3004150`; Reflex: `265de6e`,
   `198f789`, `ec055d6` (rc.2 evolution of the P2 context's CPU-bound
   chain — race-check against that lane); DLSS-G release `fabbe24`,
   Reflex 2 FW download gate `27b05e6` (#4839), framewarp UI-plane
   `d266345`, jitter preservation `8c0a147`, Blackwell RT compaction
   `a38d381`, NVIDIA cache probe `e55a8b2`+`e3beab5e`, CBV dynamic
   `b66448f` (#3894), RTSS `e0a1e09`+`b2fa71b`.
3. **S batch**: stability rows per the gap map table (d5800d0, 37b2b2a,
   272d26f, 458e31b, 6a35f10, 339b188, 2757e8c, 3bf6b12, 773405c, be53e45,
   dae4ed9, 6a66951, launcher fix rows cc6777b9/c157c756/f12599c5/4ce3f109/
   692e19f2/88734b8c/7492a4ca/fbe4d366/cbe31ed/10461bb/a820e09/d2acfab/
   cd4a8c7, input rows 43a6274/a01f436/e5f5770/c9d12af, weather 3f8b7d78/
   3bfdc0f, shader fidelity 02b49c4/951bb66/643a8c3/1b022a5/d43fc84).

## Validation status (honest)

In-sandbox gates green (compile windows-gnu, host-executed larp-game tests,
tsc, node 130/130). NOT validated here and explicitly pending: everything
that needs Windows + RTX hardware — the 24-size catalog's live back-buffer
budgets at the four new classes (constants taken from upstream's
hardware-verified table), the Ultrawide precedence behavior with a real
`uw-options.ini`, and the aspect picker's on-screen grouping. No NVIDIA SDK
surfaces were touched this session (the repo pins DLSS 310.9.16 / Streamline
2.14.16 / MFG-Unlocker 1.7.3 via `scripts/get-runtimes.ps1`, SHA-256
verified at download — unchanged).
