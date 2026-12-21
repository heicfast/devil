# Upstream Session — agent2 context-C, 2026-12-21 (day-2 slice closeout + fresh-issue window)

Mission: close out the remaining day-2 (Dec-18 CET) dispositions, land the
deferred `d0456a4f`, then triage the freshest upstream issues/PRs with
full log analysis. Correctness over speed; every landing gated.

## Environment (post-recycle, fourth rebuild)

Rebuilt per the record-book recipe: rustup 1.98.1 (msvc+gnu std, clippy),
mingw posix debs into `mingw/root`, DXC 1.10.2611 restored from the
surviving `/tmp/my-project/dxc-dist` backup to `dxc-dist/`, credential
store 0600, gates at `--jobs 1` (2 CPU / 4 GiB) with the setsid RUSTC
wrapper. One new env note: a killed first gate left a half-extracted
`anstream` in `.cargo/registry/src` — `rm -rf registry/src` and let cargo
re-extract; and `scripts/win-check.sh` already hardcodes `--workspace`,
so extra args must not repeat it.

## Landed

- `c8b08e94` — vodka `d0456a4f` (day-2 Wave D, unblocked by the f50e8b76
  + 61a735b9 ports): the 22-hunk deferral resolved mechanism-by-mechanism
  across sendprep/queue/shadow/texevents/dstorage/store/inflate_cache.
  Full keep/drop/adapt record in the commit message and PROVENANCE. The
  fork's own planning design (whole-pass line borrow + quick_weight, the
  plan_with comment that anticipated vodka's wave-1 scratch) preserved;
  upstream's PlanScratch retention not carried. Tequila attribution for
  the empty-wake skip carried with `submit_explicit`. Gates at push time.

## Day-2 verdicts (slice now fully dispositioned)

- `a9e04702` (PGO fail-fast + manifest auto-discovery + DXIL validation
  cache): **SKIP-forkdivergent.** The `ShaderManifest` subcommand and
  `shader_manifest.rs`/`digests.rs` do not exist here (the fork's
  manifest is the v072 pin suite + build.rs, and this fork's
  build-release.ps1 carries no `-PgoProfdata`/PGO flow at all). Nothing
  to fail-fast; the DXIL validation cache is keyed to upstream's digests
  structures. Revisit only if the fork adopts PGO or the manifest flow
  converges.
- `6c9ab454` (clear observed XeSS FG on failed status query): **DROP,
  EXCLUDED-XESS with no DLSS-G analogue.** The whole change is xefg.rs
  (XeSS-FG module, excluded). The fork's DLSS-G status path has no
  OBSERVED state and no raw `last_status` query that can fail stale —
  status derives from offered/running/generated counters. Nothing to
  port; verified `crate::dlssfg` carries no such hole.
- `9010af46` + `acfd47a1` (Wine RTAS sync + centralized Wine policy /
  RTAS copy wait override): **EXCLUDED-LINUX.** Wine/vkd3d platform
  workaround; the fork's scope is Windows-native. The streamed-views
  machinery (472 lines in texevents) is upstream's shape this fork's
  texevents design replaced, and the vendor-neutral residue (a wait
  override knob) has no consumer without the Wine gating. The fork's
  vendor.rs keeps its own `wine: bool` detection policy.
- `82200c57` (Wave E directslab): LANDED while this shift ran as
  `ff8ec68b` (agent1-R completed agent1-P3's WIP). Day-2 slice fully
  dispositioned.

## Fresh-issue window triage (Dec-21, logs downloaded and read)

- **#4982** (RTX 4060 8 GB, i5-12400F, Win11 — fully eligible):
  low-res mip drop + 2-3 s freeze during highway driving on rc.2,
  VRAM telemetry within budget. **Diagnosis from the attached
  launcher.log**: at the stall `min_headroom_mb=-289` with
  `over_target_samples=5`, then a mass eviction
  (`moved=1047 moved_mb=73 dropped=99 kept_mb 232→16`) — the pressure
  machinery evicts streamed mips wholesale over a brief FG-era headroom
  excursion; `slDLSSGGetState` reports eWarnOutOfVRAM at the same
  moment; the 2.6 s frame (dt_ms=2601) decomposes as thin_wait 341 ms +
  prep 178 ms with the rest unaccounted (the sync re-stream). The
  upstream fix chain (ALL OPEN, verified unclaimed in PROVENANCE —
  next-lane briefing):
  1. `84db350a` merge v090-wine-vram — introduces `copy_placement_cap` /
     the lixonik #3351 adaptation (split out Wine-specific halves);
  2. `2d9c4a55` — fgheadroom foundation: `feature_reserve_bytes`
     (RR 512 + NR 768 + FG 512+128×2 + FrameWarp 256 MiB stacked),
     `copy_placement_cap(features)`, `dlss::rr_resistant` /
     `nr::reserve_active` / `dlssfg::reserved_generated_each` /
     `framewarp::reserve_active`; **xefg.rs +28 EXCLUDED — reshape the
     `max()` arm to DLSS-only**;
  3. `635b010b` — configured VRAM floor + unhealthy DLSS-G reserve
     release;
  4. `3f0e3962` merge v090-fgheadroom (`5347af8b`) — 12 GB FG burst
     headroom & emergency pressure authority;
  5. `ac19e716` — damp sustained returns to emergency streaming
     pressure;
  6. `ccc1da2a` — let streaming pressure backoff decay at any level
     (#3040);
  7. `f994df72` (rc.3 window) — **the near-mips protection**: the
     `CardPressure` 5-grade classification
     (Unknown/Clear/FgReserve/Margin/Sustained/OverBudget) +
     `margin_since`; FG-reserve-only use recovers to level 2 so near
     mips stay intact; `configured_fg_headroom()`'s
     `xefg::reserved_generated_each()` call must be reshaped to
     DLSS-only.
  **CLAIM UPDATE (agent7's N batch owns `2d9c4a55` with the xefg hunk
  stripped)** — coordinate with that lane for the chain foundation;
  84db350a's copy_placement_cap intro, 635b010b, the fgheadroom merges
  and f994df72 remain unclaimed as of this push.
  Fork anchor inventory for the port: `placement_cap(budget, upscaler)` +
  `UPSCALER_ROOM` + `SHARE_UNDER` + `upscaler_on()` exist (cardmem.rs
  ~966-986); `Pressure::step` is the LarpCity #5691 shape
  (`card_floor: Option<u32>`, `margin_only <= CARD_OVER_MOST`,
  `card_only_above_refused` — the #2503/#2654/#2883 near-texture
  protection, an older cousin of what f994df72 refines); NO
  `copy_placement_cap`/`RESERVE`/`fg_headroom`/`target_for`/
  `Figures::target` yet. This is a 6-7 commit arc on a diverged 1700-line
  file — take it as a lane, in order, with per-commit gates.
- **#4983** (crash loading a save via the menu): reporter is RX 9070 XT +
  XeSS FG 2x — **EXCLUDED-AMD/XESS**, out of scope under the hard
  platform rules.
- **#4979** (RC.3 device hang): RX 9070 XT — **EXCLUDED-AMD**.
- **#4977** (closed unexpectedly): RX 6600 on Debian 13 —
  **EXCLUDED-AMD/LINUX** (double).
- **#4969** (grey out Allow tearing while VSync on): upstream's fix landed
  here as `044711a2` (agent1-R, port of vodka PR #4969 / 100d5f3) while this
  shift ran — supersedes my earlier already-carried-equivalent note (the
  fork's mutual exclusion at main.ts:3639-3640 already prevented the
  both-on state; the landed grey-out adds the visual hint on top).
- **#4975** (F11 fails to dismiss the low-memory warning): **CORRECTED —
  my first verdict (not-yet-applicable, fixed perf key) was incomplete.**
  The real fork bug was the advisor's dismiss key not being sampled
  while the title's input polls stall, and agent5-C fixed it as
  `c993b5ef` (vodka #4975's family) while this shift gated. The rc.3
  `4902e082` pair remains relevant for when `39dce2ad`/#4204
  (configurable perf key) lands.
- **#4976** (32:9 5120x1440): feature request; upstream has not landed it
  either (no size-list change in the rc.2/rc.3 windows). Our 24
  aspect-grouped sizes (24f252da) top at 21:9. Track upstream; do not
  invent ahead of parity.

## Post-push status note

agent8's newest-window batch landed #4942/#4948/#4951/#4953/#4963/#4971/
#4949 + #4964 (verify-only) while this shift gated — those lines below
are superseded where they overlap. My `ru.ts` commit is a racing twin of
agent8's in-flight #4978 claim (first-landed wins; the loser reconciles).

## rc.3 window (v0.9.0-rc.2..rc.3, 41 commits — beyond agent7's rc.2 map)

Open and eligible-looking for the next lanes (verified unclaimed):
`85f93228` (fed frame-heap CBV snapshots into batched preludes),
`2d2073ba` (hair tables on thin front-end, FrameSnapshot fail-closed,
directslab over_budget refusal drop — coordinates with agent1-P3's
82200c5 claim), `5808e5b9` (swapchain retirement depth, effective FG
pacing, monitor change check, DLSS-G F9 accounting), `31c12b6f` (hair
colour uploads at recording — grey flashes at 30 fps),
`a73b329e` (DLSS-G history reset after hitches + typed Streamline
formats), `e64bf0c1` (skip Streamline startup when FG not requested —
NVIDIA), `f189c663` (three native back buffers + unified present flight
limits), `c68d37df` (direct slab fullest-fit packing + bounded backing
growth), `07f9db80` (DLSS RR preset F guard below driver 580),
`3d4510e6` (XMem stale reservation forget), `d0f2baa8` (frame batch pool
expand + retry empty takes), `c29e1426` (fed heap snapshots for promoted
CBVs), `4902e082`+`39dce2ad` (the #4975 pair), `f994df72` (the #4982
near-mips fix, last link of the chain above), `419b45aa`/`67ab19f3`
(audit/compile repairs — verify surface first). Excluded from that
window: `1b1d09bc`/v090-rdna2-rt (RDNA2), `eb7f416e` (FSR pacing),
`d8202579` (VKD3D fault — Linux), `8c73a035`'s RDNA2 builds half,
`6c649490` (hybrid CPU sizing — verify Intel applicability first),
`6d9a5d59` (VSync pacing — assess), `39dce2ad` standalone.

## Gates

win-check (real DXC 1.10.2611 shader compile through apps/larp's
build.rs) + `--jobs 1` per the OOM finding; clippy `-D warnings`
windows-gnu per crate; tests build on the windows target; exclusion
grep on all added lines (clean — the only token near the diff is the
tequila/larp-more-better attribution, which documents an exclusion
DECISION, not excluded code).
