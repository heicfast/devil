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


## Session 2 — the pacing arc landed

Environment rebuilt from scratch in a fresh sandbox (recipe: rustup 1.98.1
minimal + windows-gnu std; mingw posix debs from the preserved `apt-dl/`
extracted to `/home/z/my-project/mingw/root` with unsuffixed symlinks; DXC
1.8.2502 re-extracted to `/home/z/my-project/dxc-dist`; `npm ci`; clones
re-fetched; the 0600 credential store survived the recycle). New tools
this session, kept for the next one: `scripts/gate.sh` (per-crate direct
cargo check when the first arg is `-p`, else win-check.sh),
`scripts/gate-launcher.sh` (the launcher crate has its own workspace),
`scripts/host_tests.sh`, `scripts/launcher_tests.sh`,
`scripts/run_framepace_tests.sh` (the standalone host harness executing
the controller's upstream regression suite — 14/14 at 47c8e38, 16/16 at
a5b88ddb), and the apply scripts under `scripts/apply_*` (exact-match
python ports, one assertion per replacement).

### Landed (session 2)

| Upstream | Fork | What |
|---|---|---|
| 218c354 (structural half) | `c06350c` | Pacing struct + parse_catch_up split; missed_ticks + catch_up_skips_backlog tests |
| 47c8e38 | `2688659` | the engine; INTERVAL_US store restored (reflex sl_limit_us read 0); harness 14/14 |
| 8923bad3 | `355410e` | generation-gated completion, FrameClock.last under CLOCK, Plan.extra/cap_wait_us |
| e0e64442 | `0b9db0f` | finite bounded timer waits, timer_request, 600 us tail, coarse fallback; **masked WAIT_OBJECT_0 polarity bug fixed**; always-on policy kept (no knob, no manifest row) |
| 57cb75d | `cf8c6a6` | CapEvents + LARP_FRAME_FLIP_CAP_ONLY (trace/1), opt_in |
| a5b88ddb | `f731b65` | loading-gap full reset (host 16/16) + FG suspends pacing via dlssfg::generated_each() (upstream's Observed cache = a commit the fork never took); HITCH_ADAPTIVE_WAIT |
| 58237be | `f9a4e78` | catalog entry (auto-renders on F10 Picture + launcher Graphics), 13 locales verbatim, README, localization neighbor test, evidence overrides row |
| riders | `61939ca`/`850d0cb` | dead-binding cleanup that twin-collided with agent8's recovered upstream row — resolved keeping both; record_room VirtualAlloc extern canonicalized |
| docs | this wave | gap-map verdicts + CHANGELOG wave 2 + record book progress |

Gates: workspace win-check green at baseline and per-commit windows-gnu
`--tests` checks (larp-gpu, larp-hle, apps/larp) with zero warnings;
larp-game 81/81 host-executed; launcher tsc clean + node 132/132.
**Not gated here:** the launcher Rust crate's windows-gnu check OOMs in
this 4 GiB sandbox (rustc killed on windows-0.62); the wave touched only
its TS/locale surface, which prior lanes validated — flagged, not hidden.

### Adaptation notes the next sessions must know

1. `06fb0aed` (S4 defaults) flips pacing on **plus** early-large and
   defer-wake — those switches arrive with the subrender/list-thin rows
   (55f4323, 0f7180a and the 0a27c42..47c8e38 block), so port those rows
   first, then land 06fb0ae+ac4a427 with the `LARP_FRAME_PACING=0` kill
   switch and a hardware A/B note for the RTX 5050 runner.
2. The topo order of the arc is a DAG, not the session-1 chain:
   47c8e38 → 8923bad3 → {merge bee17e6} → 06fb0ae → f2b22c4/4cfa97b/
   9dfe76a → ac4a427 → e0e6444 → 57cb75d, with a5b88ddb and 58237be on
   side branches. ac4a427 is e0e6444's PARENT (session 1's tail-first
   note was wrong).
3. N-batch probes before porting: `fabbe24` (DLSS-G release) against
   agent1-R's `e618fe5` ("release DLSS-G resources when restarting a
   stuck generation" — adjacent but distinct; verify what it covers);
   the RR rows against agent6's #4925 (`44dfd6be`); `e0a958d`/`b2fa71b`
   (RTSS #4897) against the recorded #3906 launcher-side fix plan.
4. agent8 routed issues #4947/#4972 to this lane's launcher face; the
   fork's v5 does not carry that surface — adjudicate, don't force-port.
5. The upstream Observed cache (dlssfg/live.rs) is the read site the
   pacing flip gate uses upstream; here the gate reads
   `dlssfg::generated_each() != 0`. If a future port brings the Observed
   family in, re-point the flip gate and keep `generated_each` for the
   rearm path.

### Next

The subrender/list-thin prerequisite block (upstream order: a3d61e3,
d16acab, 0f7180a, 186799e, a6563a8, 0a27c42, 2a8ce1a, ae805e0, 60eb7f5,
f7f5f00, f20dbcb, 08a579b, 7e212c8, 73c7d8b, 7ab2025, 7ffd323, c52887f,
3dc4401, 5f33dae, 55f4323, 3db3959), then 06fb0ae+ac4a427, then the
NVIDIA batch (10616aaf first), then the S rows per the gap map.

## Session 3 — the subrender/list-thin prerequisite block begins

Environment rebuilt after another recycle (clones/toolchain/DXC extraction/
node_modules lost; the 0600 credential store, rc.2 tree, apt-dl debs and
rustup-init survived). Kept for future recycles: RUSTUP_HOME/CARGO_HOME now
live under work/ (persistent across recycles); scripts/restore_env.sh
materializes the ~700 mingw dev-package headers that dpkg-deb -x drops as
symlinks (vadefs.h, wtypes.h, sys/*, wrl/* -- the historical wtypes.h trap,
now scripted); scripts/gate.sh recreated (-p per-crate / bare win-check).

### Landed (session 3, the subrender scheduling chain)

| Upstream | Fork | What |
|---|---|---|
| a3d61e3 | 948f628 | carried-probe: the fork's #3666 half is its A1->A2 handoff edge; this lands the bounded A1 wait (100ms cap + A1_WAIT_TIMEOUTS), the never-start-C-ahead-of-a-queued-A1 pop rule, A1-first wave order, and the missing LARP_LIGHTING_A1_SYNC manifest rows (the earlier adaptation read the env var but never listed it) |
| d16acab | 509f98c | LARP_SUBRENDER_SKIP_YIELD byte-verified Sleep(0) skip; waits.rs half verbatim (RecordingTask scope, armed-place predicate, both unit tests); parse_split_opt_in reused as upstream's default_off |
| 0f7180a | 874172c | LARP_SUBRENDER_DEFER_WAKE wakes after the sentinels; DEFER_WAKE_CHECKS (5 entries) + SITE_WAVE_WAIT; take_wakes keeps the fork's #3250 slot-clearing |
| 186799e | 83fe322 | A1 promotion inside the hoist budget (u32::MAX pre-selection, others share the remainder, strict FIFO tail) + no cap once a worker runs A1 (light_claim_part_a1, called before A1 enters the title); supersedes this session's own send rotation exactly as upstream superseded its own |
| a6563a8 | 5c59760 | FIFO restore behind the hoists (restore_fifo_behind_hoists); the sweep asserts the fork's own swap invariants (its a2/b producer swap differs from upstream's a2/c consumer case) |
| 2a8ce1a | ba89716 | LightProgress + LIGHT_WAKE[2] targeted wakes (LARP_SUBRENDER_TARGETED_WAKE, off by default); the fork's A1 state stays in A1_READY/A1_CLAIMED atomics and its C predicate is its sync point only (the A1 ordering chains through A2's wait) |
| ae805e0 | 10fe8dc | LARP_SUBRENDER_LATE_PRODUCER: +200us to an already-heavy ready producer after two consecutive exposed late frames, initial selection only |
| 60eb7f5 | 2d8df49 | streaks by render invocation (next_render_run) + applied-bias count reported outside the queue lock; safecopy doc; WAVE_BOOST doc hunks skipped (0a27c42 is EXCLUDED-CHORE here) |

Gates: baseline win-check green before the first edit (4m26s incl. shader
compiles); per-commit windows-gnu --tests checks (larp, larp-gpu, larp-hle
as touched) with zero warnings; post-chain workspace battery re-run.

### Adaptation notes the next sessions must know
1. f7f5f00 (thin.rs) is next; between the window base and it nothing else
   touched thin.rs, so the fork's thin.rs is a clean adaptation base.
2. 08a579b's parent c859a81 (allocator leases; gap-map line 258, an
   unlisted implicit prerequisite of this block) needs a per-hunk
   carried-probe and a loud record-book row if taken.
3. 2a8ce1a's parent is 0a27c42 (EXCLUDED-CHORE): the wave-scoped boost
   (LARP_SUBRENDER_WAVE_BOOST) is not carried, so any row referencing it
   adapts to the fork's own boost shape.
4. The a1 module's LIGHT_A1_TEST_LOCK and mod tests' LIGHT_SPLIT_TEST are
   separate mutexes; cross-module races stay benign only because every
   epoch-changing reset releases parked waiters. Keep new LIGHT_SYNC tests
   in the module whose resetters they share.

### Next
f20dbcb (f7f5f00 landed as 1248e68) -> -> {c859a81 adjudication} -> 08a579b -> 7e212c8 ->
73c7d8b -> 7ab2025 -> 7ffd323 -> c52887f -> 3dc4401 -> 5f33dae -> 55f4323
-> 3db3959 -> 06fb0ae + ac4a427 (S4 defaults) -> N batch (10616aaf first).
