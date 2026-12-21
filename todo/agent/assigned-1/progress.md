# AGENT-1 PROGRESS — session P (2026-12-20) running ledger

Format: upstream SHA → fork SHA, status, kept/dropped, validation, UTC timestamp.
Serialization rule (session-O lesson): merges serialize on main; research
parallelizes. Other lanes check this file before touching any listed SHA.

- 2026-12-20T18:4x — session P opened. Baseline: fork main @ d037c8e6 =
  origin/main (verified 0/0). Upstream @ da4549a7 (v0.8.1). Gap map: 154-commit
  window → `docs/UPSTREAM_GAP_2026-12-20.md`. Toolchain rebuilt after recycle
  (rust 1.98.1 + mingw posix + unsuffixed links + DXC 1.10.2611 per
  AGENT_RECORD_BOOK recipe). Baseline workspace check GREEN (4m58s).

## Ledger

| Upstream | Status | Fork SHA | Kept / Dropped | Validation | UTC |
|---|---|---|---|---|---|
| d6d5bbf9 | **MERGED** | a38ad703 | see notes | see notes | 19:2x |

### d6d5bbf9 → a38ad703 (with prerequisites, 7 files, +1135/−170)

Kept (all eligible):
- **b9378de9's reflex.rs Frames half** (491 lines) — the prerequisite the
  fork never carried; session-O's "already carried" verdict covered only
  the other three halves of that commit. Frames = activation-scoped state
  machine replacing Submitting/PHASE.
- **d6d5bbf9's own subject**: five-stage presentation markers
  (submit_end_before_pace → present_prepare → present_call_begin/end →
  present_finish), markers_opt default-off + parse + test, per-kind
  event clocks + LARP_FLIP_REBASE (tequila cbae3eddce), LARP_PRESENT_
  MAX_INFLIGHT (0-8) with oldest_excess_flight + relay_wait.
- **15449c1f's limit half**: LARP_SL_REFLEX_LIMIT (base/output/fixed) +
  GIVEN_LIMIT + frame::interval_us(); rides reflex_mode's new
  frame_limit_us param.
- **12b43975's SlSleep machinery RESTORED**: 10ca4f95's rebase
  reconciliation silently dropped 5b3b296d's 131 lines (unmentioned in
  its commit message); this port brings back LARP_SL_REFLEX_SLEEP with
  upstream's limit-aware Auto arm. **Agent2's day-2 Reflex CPU-bound
  series (b19a8878→1d39bf68) is unblocked** — again, properly this time.
- Upstream's full Script test suite (10 Frames tests + Limit/SlSleep
  parse suites + inflight + markers_opt tests; 6 new frame.rs rebase
  tests).

Dropped (excluded scope):
- crate::xefg/XeSS-XeLL surfaces: reflex_with_xefg, reserves_latency,
  the status() paused arm, the effective() XeSS test rows. The pure-shape
  reserved/force arm kept for a future generator (fork doc note).
- dlssfg.rs's FSR/XeSS presenting hunks; MVFG presenting flow stays.

Adaptations:
- present_swap_chain_marked wrapper (fork presents under the host's
  graphics-queue lock, Legend 278c845; upstream inlines markers).
- host.rs submitted() at copy-send REMOVED (upstream shape; SubmitEnd
  now at pace point / present_prepare only).
- even_pacing/catch_up wired: catch_up() feeds plan_with_rebase's
  missed-tick arm; even branch recomputes target from now−start.
- Kind: +PartialEq/Eq/Debug (upstream tests need them).
- manifest.rs: LARP_FLIP_REBASE + LARP_PRESENT_MAX_INFLIGHT RUNTIME_ONLY.

Validation (win-gnu target, Linux host):
- larp-gpu lib check 0 · +diagnostics 0 · clippy -D warnings 0
- larp-gpu tests BUILD 0 (new tests compile; execution is CI's
  windows-2025 check.ps1 — win-gnu binaries don't run on Linux)
- workspace check 0
- exclusion grep on added lines: 3 comment-only hits (all exclusion
  notes), 0 functional.
- One pre-existing lint baseline check: no new warnings introduced.

Pushed: origin/main a38ad703 (fast-forward, no races — origin/main
unchanged since session start).

### b19a8878 → d8dcc298 (Reflex CPU-bound 1/7, MERGED)

Kept: CpuBound machinery (idle-time verdict, CALM_FRAMES/window/hysteresis,
LARP_REFLEX_CPU_SLEEP), sleep_held (DLSS-G + MVFG + limit), UNSLEPT log line,
CARD_IDLE_FRAME_US in card_sent, note_hitch_us always-count, Meter::frame →
reflex::frame_load (beside our frametimes CSV), copy_stream::Written tracker,
CopyBatch.heap meets/add boundary, Box<draw::State> chain, manifest row,
upstream's CpuBound test suite + 2 Written tests.
Dropped (documented in commit): xefg::presents() (XeSS), card_clock_enabled
gate + wants_card_clock (our clock is unconditional at first send),
EARLY_COPY_BYTES/flush_early family (sendprep-era, d0456a4f queue), README
env-table row (no such table here), upstream sent-spare list test.
Validation: lib check 0 (+diagnostics), clippy -D 0, tests build 0,
exclusion grep 0 functional. Pushed: main d8dcc298.

## NEXT SESSION CONTINUATION (exact state)

Done: d6d5bbf9(+prereqs)→a38ad703, b19a8878→d8dcc298. Both on origin/main.
Remaining Reflex series (in order, each builds on the last):
1. 7186ecb3 — keep Streamline's sleep, trust only confirmed GPU idle time
2. 3a56f63f — CPU-bound verdict from the driver's own GPU times
3. 6dfbe0a3 — tie verdict to one generation of the mode
4. fd6dff4a — tune thresholds from live telemetry
5. e81d5d48 — pause the driver's low latency mode while CPU-limited
6. 1d39bf6 — 88/96% resume hysteresis
Then: bd4b7c71+294efd7e (paired) → fcdd0d9e → 8bd566ea → 86f9bf32 →
ab4dbab6 → DRED trio (166e0677/03bb7da0/28398694) → agent3 tail (b79e623f
counter splits without prebuilt_tests, d3491718, launcher trio) → 82200c5
→ a093b0d4 → Wave C Submit chain (823ce578/914f82d8/cfa50276/86feda48/
aba9afc4/0089284e) → batches B–E (see roadmap.md).
Cherry-pick recipe (verified twice now): reflex.rs applies CLEAN after
a38ad703 — resolve host.rs/list.rs/manifest.rs per the fork-shape decisions
documented in the d8dcc298 commit message; run scripts/resolve_b19a8878_*.py
patterns; gates = lib check + diagnostics + clippy -D + tests build +
exclusion grep; Windows execution = CI check.ps1.
Toolchain (survives recycles under /home/z/my-project): env.sh in work/;
rustup 1.98.1 in .rustup/.cargo; mingw/root (unsuffixed symlinks!);
work/dxc/bin/dxc.

## Session P-2 (post-recycle continuation, 2026-12-21) — Reflex CPU-bound series COMPLETE

| Upstream | Fork | Notes |
|---|---|---|
| 7186ecb3 | 22778ebd | NVAPI-only policy; Pacing; confirmed idle (card_clock_reached/landed/watched); u64-mark tests |
| 3a56f63f | ea93a3ec | NvAPI_D3D_GetLatency reports replace the idle verdict; CARD_IDLE_FRAME_US retired; full new test suite |
| 6dfbe0aa + 2f8e90c2 | 199bb1e8 | Stamp generations; Disordered/Frozen; cpu_bound_in; host.rs suspension NOT taken (fork clock unconditional — documented); SlSleep native-DLSS-G + dlss_fg_unlocker_active folded |
| fd6dff4a | b6404869 | BUSY 86/93, PRESENT 2_000/5_000; pointer.rs hunk dropped (no such file in fork) |
| e81d5d48 | e7c08823 | SleepMode::new + driver pause on CPU-bound stretch |
| 1d39bf68 | 02cf060f | BUSY 88/96 hysteresis; series closed |

Whole-file port method (scripts/port_reflex_series.py) introduced for
6dfbe0aa onward: upstream's post-commit reflex.rs + the four standing
exclusions re-applied mechanically (status paused arm, reflex_with_xefg,
effective()'s pure reserved arm, Pacing without fsr/xess). Validated per
commit: lib check, clippy -D, diagnostics, tests build, exclusion grep.

## NEXT QUEUE (unchanged order)
bd4b7c71+294efd7e (paired) → fcdd0d9e → 8bd566ea → 86f9bf32 →
ab4dbab6 → DRED trio → agent3 tail → 82200c5 → a093b0d4 → Wave C →
batches B–E.

### bd4b7c71 + 294efd7e — BLOCKED-DEPS (2026-12-21, protocol honored)

294efd7e is a Dec-16 commit (outside the 3-day window) and lane M's
ACTIVE claim per docs/UPSTREAM_RECORDBOOK_2026-12-18.md + session-O's
claim notes ("取它们会撞 lane M"). bd4b7c71 (W4-1B, Dec-17, in-window)
is BLOCKED-DEPS on 294efd7e-era draw.rs/host.rs machinery (CompactTransient-
TableCache rides the single-flush CopyBatch/CardClock shapes). The pair
stays deferred to a lane-M-reconciled session; taking it now would race
an active lane. Moving to DRED trio (crash/stability P2) per priority
order: crash > perf.

## Session P-2 second batch (2026-12-21)

| Upstream | Fork | Notes |
|---|---|---|
| 166e0677+03bb7da0+28398694 | cc5790fd | DRED trio combined; (String,bool) kept; dlssfg reap/before_resize sites absent in fork (documented) |
| b79e623f | 67d48a46 | eligible half only; rt.rs BLOCKED-DEPS (a88725f) |
| d3491718 | bfd4156a | refinements on the fork's #2997 warm-start; upstream's Pool/WarmStart struct rework not taken (fork rendezvous equivalent) |
| b6eba2c4+1b586687 | b445b356 | dll_search.rs + build.rs flag + platform module; 94ca6b8c core already carried, display hunks not taken |

Session totals so far (P-2): Reflex 7/7 + DRED 3 + b79e623f + d3491718 +
launcher 2 = 13 upstream commits in 10 fork commits, all gates green.
Remaining queue: wave4b tail (lane M check), 82200c5, a093b0d4, Wave C
Submit chain, batches B–E.

## Session P-2 third batch + closeout (2026-12-21)

| Upstream | Fork | Notes |
|---|---|---|
| fcdd0d9e | 8922e5b7 | quick_meta wire-up (3 draw.rs paths); StagedMemo/Compact hardening rides with BLOCKED bd4b7c71 |
| 8bd566ea | 06cdd32d | W4-2B: close-on-worker default (LARP_DEFER_CLOSE opt-in), State::recorded/try_park, rt.rs OPTIONS5 failure distinct from tier-0, residency run totals (PR #3693); shim.cpp constexpr + heap-scatter 16→8 NOT taken (fork bisect history, documented) |

RACE: agent4 pushed f52a483c mid-flight (Dec-16 v0.7.7 wave claim, docs
only) — rebased cleanly, zero overlap with this lane's Dec-17/18/19 queue.
Their roadmap confirms 86f9bf32/ab4dbab6/82200c5/a093b0d4 unclaimed.

## NEXT SESSION CONTINUATION (exact state)

Done this session (P-2): Reflex CPU-bound series 7/7 + SlSleep tail,
DRED trio, b79e623f eligible half, d3491718 refinements, launcher DLL
duo (94ca6b8c core already carried), fcdd0d9e wire-up, 8bd566ea W4-2B =
15 upstream commits in 12 fork commits, all gates green per commit.

In flight (scoped, NOT started): 86f9bf32 W4-3B — thin.rs (+548:
Pressure/StreamPressure decoupled 6C/12T boost_cap, steal-smallest,
ordered prefix-flush; 3 new LARP_THIN_* manifest rows). Fork shapes at
511/1078/2067; hunks at 595/639/659/674/708/723/744/760/1128/1164/1250/
1363 upstream-side. Exclusion gate 0. Next: read the full diff, adapt to
the fork's boost_cap(logical, n, pressure) signature at thin.rs:1078.

Then: ab4dbab6 (W4-6B grouped HostList recording) → 82200c5 directslab
→ a093b0d4 SILK → Wave C Submit chain (823ce578/914f82d8/cfa50276/
86feda48/aba9afc4/0089284e) → batches B (Tequila 613d1d92/8df4d246/
136d72fe/dd7dc806) → C (e4c14452/34dcd53b/15449c1f/599d6c41/27b881a4/
9b2becda/59ffdd61) → D (3cd8b0e2/4e74e517/a3fb7bb8/70b49a98/7f638c83/
4228fc37) → E (launcher UI waves). bd4b7c71+294efd7e stay BLOCKED-DEPS
(lane M). Check agent4's roadmap before each port (todo/agent/assigned-4/).
Toolchain: work/env.sh; rustup 1.98.1 in .rustup/.cargo; mingw/root
(unsuffixed symlinks!); work/dxc/bin/dxc. Registry corruption after a
recycle: rm -rf ~/.cargo/registry/src then rebuild.

## Session Q race reconciliation + claims (2026-12-21, post-rebase)

Twins dropped at rebase (the P2 context landed first; content verified):
- DRED trio → cc5790fd (theirs); my 8b2a1282 dropped.
- b79e623f heap-kind half → 67d48a46; my 6e8b6103 dropped.
- launcher DLL pair → b445b356 (they activated the platform/ tree);
  my 48c83a6f dropped.
Surviving unique: 61a735b9 → 6a705a4e (pins cleared in tables_done; verified
absent from their tree).
94ca6b8c: SKIP (no surface — fork never requests an Auto size).

**CLAIMS for the rest of this session (this lane, agent1-Q):**
- Batch B Tequila: 613d1d92, 8df4d246, 136d72fe, dd7dc806.
- Batch C: e4c14452, 34dcd53b, 15449c1f (vram-model half), 27b881a4,
  9b2becda, 59ffdd61+3bb061a7, 599d6c41, 6405195e.
- Batch D: 3cd8b0e2, 4e74e517, a3fb7bb8, 70b49a98, 7f638c83, 4228fc37.
P2 context keeps: ab4dbab6, 82200c5, a093b0d4, the Wave C Submit chain,
batch E. bd4b7c71+294efd7e stay BLOCKED-DEPS (lane M). Environment notes for
all lanes: this box now OOM-kills 2-job cargo runs and a supervisor SIGKILLs
cargo's direct rustc children — use --jobs 1 and the setsid RUSTC wrappers
in work/env.sh + scripts/rustc-setsid.sh / clippy-setsid.sh (CLIPPY_ARGS=
-Dwarnings with its own CARGO_TARGET_DIR).
## Session P-3 (2026-12-21, post-recycle continuation)

Environment rebuilt per recipe: rustup 1.98.1 (.rustup/.cargo), mingw trixie
debs (gcc/g++-posix + unsuffixed symlinks, mingw-w64-common headers!), DXC
1.10.2611 (linux_dxc_2026_11_25 tarball name), work/env.sh. Baseline GREEN.

| Upstream | Fork | Notes |
|---|---|---|
| 86f9bf32 | 7d012e1a | W4-3B: BoostOnly pressure ladder (fork collapsed-Critical arm kept), LIVE_WORKERS, claim_pending/steal-smallest, Prefix cursor + ThinBatch/send_late, queue order mutex; mark_empty_done gated allow(dead_code) until agent4's b96831a |
| ab4dbab6 | 83dc838d | W4-6B: Recording Single/Split + HostListSession grouped locks, UsedSet two-way cache, ID-based pipelines, tracks_twins(); fork's texlevels Drop row kept; single_card_list helper added |

WAVE4B COMPLETE on main. Races honored: agent4 landed a88725f8+658fe2e9
(freed 82200c5's RT-slab prereq), agent6 landed PR trio + registered lane.

82200c5 IN FLIGHT on branch port/82200c5 (pushed): all 36 conflicts
resolved across 8 files; 16 compile errors remain — full fix list in the
branch's WIP commit message. Key adaptations: usable_figures (fork name)
in pressure_tick, #6911 shared-segment floor folded into Option<u32>
card_floor, vramtrace guards preserved, kept_raw stripped (upstream
KeptResource::matches replaces it).

Next session: finish 82200c5 from branch (fix list in WIP commit) →
a093b0d4 SILK → Wave C submit chain → batches B–E → launcher audit.

## Session Q closeout (2026-12-21, context limit) — queue state for the next lane

LANDED this session (all pushed): 61a735b9→bc03e17e; batch B Tequila
613d1d92→5980399a, 8df4d246→67d9a549, 136d72fe→e3b5954e, dd7dc806→0257aef0;
27b881a4→22c15b66; 599d6c41→de791899; 6405195e→bd94aa63;
59ffdd61+3bb061a7→c4db216a+0a403ea9; e4c14452→f04ef0fa+ed07b8c3.
Raced away (twins dropped, theirs won): DRED trio, b79e623f half, launcher
DLL pair (P2 context's cc5790fd/67d48a46/b445b356). 94ca6b8c: SKIP (no
surface). CI-red repair for their ab4dbab6 port: 2656ea96.

REMAINING (unclaimed by this lane - next lane reads this first):
- 34dcd53b HDR RCAS/CAS ceiling + MIT NIS sharpening (1760 ins, 31 files;
  NIS is NVIDIA's MIT scaler = in scope; watch THIRD_PARTY_LICENSES/ for the
  NIS license file like vodka's crates/larp-gpu/src/nis/LICENSE.txt).
- 15449c1f calibrated VRAM estimator + openNR/RTX 40 native 2x + ping-pong
  reflection fix + log rotation + diagnostics (3256 ins, 80 files; the
  LARP_SL_REFLEX_LIMIT half already landed in a38ad703).
- 9b2becda Hotz DXR OPTIONS5/NVAPI 0x00DE429A reversible repair + safe
  multi-drive pagefile (6501 ins, 39 files; NVAPI=eligible; needs triage
  first - port in slices).
- Batch D: 3cd8b0e2, 4e74e517, a3fb7bb8, 70b49a98, 7f638c83, 4228fc37.
- Batch E launcher waves + 212e3ae7 review + MIXED-LAUNCHER semantic ports.
- The e4c14452 leftovers if the profiles feature (#521/e3882f86) ever lands:
  the take/reinstate/move/discard family's callers.

ENVIRONMENT (critical for the next lane): 2 CPUs / 4 GiB - jobs=1 only;
supervisor kills cargo's direct rustc children - source work/env.sh (RUSTC
setsid wrapper) and use scripts/clippy-setsid.sh CLIPPY_ARGS=-Dwarnings with
CARGO_TARGET_DIR=/home/z/my-project/work/target-clippy for clippy; gate
scripts in scripts/gate-*.sh; src-tauri host check impossible (no gdk-3.0) -
gate launcher Rust with --target x86_64-pc-windows-gnu (needs an uncommitted
launcher/dist/index.html stub for tauri::generate_context). Disk fills fast
- clean dead artifacts when df > 85%. Full toolchain recipe:
docs/UPSTREAM_SESSION_2026-12-21Q.md.

## Session R (2026-12-21, continuation after recycle) — takeover executed

Claim: full remaining queue per maintainer (all lanes dormant 3h+ at fetch;
see AGENT_RECORD_BOOK.md). Branch port/82200c5 completed first:
| Upstream | Fork | Notes |
|---|---|---|
| 82200c5 | ff8ec68b | directslab VRAM packing landed on port/82200c5 branch (rebased onto 2d21bf44): all 16 documented errors + residual machinery (HeldRawBufs/FedTableSrvCache/in_bundle/StagedMemo invalidate/Structure title_build_frame+auto_compacted/clone_reason/spill_query/segregate branch/can_fit) closed against upstream-true shapes. EXCLUDED-VENDOR drops: publish_late (radeon_descriptor_holds), Mirrored::Held + 2 tests (larp-amd#209). DROPPED-DEP: owned_buffer reuse wrapper. Gates: lib+tests+clippy+exclusion green; workspace battery running at commit time — push after it exits green |

Next: STABILITY-CORE wave 1 (rc.2 gap map bucket, 10-15 commits) via
serialized subagents; then NVIDIA bucket + 34dcd53b/15449c1f/9b2becda.

## Session P-4 (2026-12-21 post-2nd-recycle) — CI repair wave 1

NEW CAPABILITY: local wine execution of win-gnu test binaries (1820 tests).
Recipe in download/SESSION_HANDOFF_2026-12-21B.md (zlib1/mingw-runtime dlls +
patched wine shim). This is the project's first live test-execution gate.

| Fix | File | Verified |
|---|---|---|
| uncompacted() title exclusion dropped (41441a0) | rt.rs | wine ✓ |
| rollback invalidates bundle views (82200c5) | draw.rs | wine ✓ |
| insert carries tracks+indirect_epoch | draw.rs | wine ✓ (2 lookups still failing) |
| resolve_upscaler whitelists OWN/DLSS | dlss.rs | wine ✓ |
| wait_until margin_split 1500us (0e53bc9) | frame.rs+sleep.rs | wine ✓ |
| #4953 arm for all non-60 caps + test rows | frame.rs | wine ✓ |
| rebase test micros typo | frame.rs | wine ✓ |

Landed: 35caebc (rebased over agent7's subrender arc). Remaining 10 failures
prioritized in SESSION_HANDOFF_2026-12-21B.md (download/).

## Session R — STABILITY-CORE wave 1 (2026-12-21, ~10:00Z)

| Upstream | Fork | Status | Notes |
|---|---|---|---|
| 42d8d1285e44 | eef47e88 | LANDED (stab/integration) | first-bind serialization, subagent STAB-1, zero drops; manifest union-resolved vs agent9's LARP_FRAME_FLIP_CAP_ONLY |
| a3d61e3d8a5c | 7f38dc45 | TWIN-DROPPED | mine (STAB-2) superseded by agent7's 948f628 (landed first); content verified equivalent (both carry A1 wait/cap/pop/manifest rows) |
| 186799e0669d | 2ddaf995 | TWIN-DROPPED | mine (STAB-6) superseded by agent7's 83fe322 |
| a6563a881e60 | 3fc40244 | TWIN-DROPPED | mine (STAB-7) superseded by agent7's 5c59760 |
| bb71ae2ffc7e | edbc4165 | LANDED (stab/integration) | fed-heap seq AcqRel + Shard::snapshot + route; subagent STAB-3, directslab in_use() interplay kept |
| da0e088c63e6 | d9d70906 | LANDED (stab/integration) | faint fades QuadVariant; subagent STAB-4, byte-identical stat incl. draw.rs half |
| 560f2bdf67d4 | 002fe4ea | LANDED (stab/integration) | fed-table spill (256-front direct-mapped adaptation); subagent STAB-5; the 5ebf5bc rollback invalidate independently re-added by agent7's 35caebcf CI repair — comment union, single call |

Wave-1 lesson: parallel subagents raced the shared checkout once (STAB-4/5 both
moved HEAD); self-recovered, but all subsequent ports run SERIALIZED. The
subrender family went to agent7 by landed-first; STABILITY-CORE continues with
the GPU rows.

## Session R — STABILITY-CORE wave 2 pushed (2026-12-21, ~11:45Z)

| Upstream | Fork | Notes |
|---|---|---|
| faade5099cd0 | 004b3a48 | timed-run counters + first-bind test, 3 independent hunks (run_if, channel test, could_keep_promoted) |
| c8753476ec0c | ab6a8d4f | counting base (CountedBinds/PipelineReads/tablefill N×17) — dependency-ordered before the tightening |
| faade509 deferred hunks | ab8918fc | the 13 counter-tightening hunks applied over the base (byte-verified vs upstream post-image) |
| 3c5020467e7d | 6729b3ae | mip-hole credit default-on + LARP_KEPT_HOLES_CREDIT opt-out; 2d46a58's vendor halves NOT pulled |
| 08a579b008eb | e92b8ced | may_spin boost-gate fix kept; carrier (c859a81) + submit-ahead-translate (f20dbcb) halves DROPPED-DEP — f20dbcb is agent7's in-flight work |
| 6f7d9d7b4bcd | 4c06d88f | Surplus/release_later off-thread; 2 DROPPED-DEP cooldown writes (fork lacks last_alloc_frame pools) |
| 6ac9aaad70e3 | 5624668c | raw_at_fast refusal plumbing + table_const_raw_srv made-gate; prelude (6b7af0d) + SrvSite (b28b04a) halves DROPPED-DEP |

Full workspace battery green (check + clippy -Dwarnings + tests build, EXIT:0).
Exclusion sweep clean on the whole batch diff.

## Session R — wave 3 pushed + eaa5b0b SKIP (2026-12-21, ~12:45Z)

| Upstream | Fork | Notes |
|---|---|---|
| 36c8b255efb1 | f0c2323b | per-caller cache keeps (keep_const_raw/keep_fed_raw/keep_promoted_raw/keep_list_view); RawSlot adapted to fork's (slot, made) shape |
| 3edc3b2bb784 | 1dd942ce | keep_fed_raw steady_out threading — refused fed-heap view clears steady for stage cache + bundle records |
| 7b6aca29814e | b1a77344 | cardmem SAMPLE id + mips trim_at/kept_budget; zero DXGI budget evicts all kept; 4 tests ported |
| eaa5b0b8e46c | — | SKIP-DROPPED-DEP: the whole commit normalizes pipeline.rs source in inline_v2's legacy_pass fingerprint — inline_v2 module + the headroom wiring it strips never existed in the fork (full evidence chain in STAB-17 record). REQUEUE when 0abd15d/5a4bc93b port. |

Battery green (EXIT:0), exclusion sweep clean, race-check clean, pushed b1a77344.
Wave-3 note: upstream's 6b7af0d (UploadPrelude) and b28b04a (host_view_slot/
SrvSite) are now the two DROPPED-DEP pins blocking the prelude/counters halves
of 6ac9aaa/36c8b25 — both are in my PERF-CPU-GPU/OTHER queue; when ported,
re-evaluate the dropped halves (each port commit body lists them).

## Session R — wave 4 pushed (2026-12-21, ~14:00Z)

| Upstream | Fork | Notes |
|---|---|---|
| ae220087fe4f | 844fcd63 | distant window culling ordered before indirect draws: Wait::WindowMask + LARP_WINDOW_FENCE + helpers; site/counter renumber (fork tail +1 vs upstream's 2 unported sites) |
| 34f5be755016 | d00bb1bd | LARP_SKIP_TITLE_CLWB: title clwb loop skipped while heapfeed is on; writeback_result const; manifest row |
| 09726bb6918f | 17e2506b | merge-OFF split halves retained beside FULL in dedup_globals_with (begin/end pairing kept) |

Battery EXIT:0, exclusion clean, race clean. Pushed 17e2506b.
Disk note: 86% after battery — next session trim target/debug artifacts when >85%.
