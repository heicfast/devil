# Upstream session 30 — 2026-12-17 (post-recycle issue+PR lane)

Fork base at start: d415d68 (37 peer commits since session 29's push;
peers' totals 103 PRs / 1,342 issues). Queue reconciliation: peers closed
#3250 (08796ee + 6ba1875) and took #2185, #2068; #3573 stays blocked on
title-image bytes per the record book.

## Fixed by code this session (9 commits, every one gated)

| Issue/PR | Commit | The fix | Gates |
|---|---|---|---|
| #3255 (PR #3308 half) | ed485ff | The signed `unattributed_card_mb` in the periodic summary (runtime/driver/swapchain bytes named at last) | check+tests 0, clippy clean |
| #3255 (fork half) | 5559d7f | Pool::NeuralRendering + Pool::FrameWarp rows; nr.rs, nr/timing.rs, margin.rs, nearer.rs re-pointed | same |
| #3111 via PR #3666 | c3a1184 | 4-way lighting: A1 signals at its 0x15b5120 handoff; A2 waits before recording; task-exit backup; LARP_LIGHTING_A1_SYNC knob | larp bins+tests 0 |
| #794 | 4353cc2 | Fast path no longer routes persistent binds away from constcheck in diagnostics builds (reporter-validated gate removal) | diagnostics check 0 |
| #2782 | 653b227 | first_person off between selector runs restores the title's mode at once via the retained mode address | larp-hle tests build |
| #2711 via PR #2808 | fbbf1fe | 4K UI overlay plane stays on at 4K (settings+budget pair); single-plane presents drain inputs and skip the warp (WarpState::NoUiPlane) | 3 crates gated |
| #764 via PR #1123 | 1528ce8 | GI low/medium/high get ultra's lighting grid (title+0x6B4D760 first two words) — indirect-shadow flicker | bins+tests 0 |
| #3662 | 02836f1 | Rotation minigames (fishing) follow the mouse's direction; hold-type keep the positional stick; matched hash published | tests+clippy clean |
| #2445 | 1c15e63 | LARP_UNPROMOTED_HASHES per-shader promotion opt-out by BLAKE3 prefix (RenoDX's three shaders) | test row green |

Plus the triage addendum (d3a2763): #1339 routed to perf with the named A/B,
#2580's dump queued, #2762 left as a defaults decision, #2254 to the audio
lane.

## Adaptation notes (protocol honesty)

- PR #3666's LightingOrder scheduler hunks build on upstream machinery this
  fork does not carry; the signal/wait half above IS the fix and is
  self-contained on our base.
- PR #2365 (the #2782 full fix) is a 700-line view_state::Update rework with
  RVAs byte-verified against upstream's build; grafting needs on-hardware
  validation against this fork first. The detour-side immediate-restore fix
  addresses the stuck toggle within our architecture now.
- #794's four E0308 mismatches were upstream-main-only; our diagnostics
  build compiles clean.

## Running totals

PRs: 103 + 2 (#3666, #2808 as PR ports; #1123/#3308 counted in their rows)
= **105 / 200**. Issues fixed by code: 8 (#3255, #3111, #794, #2782, #2711,
#764, #3662, #2445) + 4 dispositions (#1339, #2580, #2762, #2254).
Session records: this file, the triage addendum (d3a2763), PROVENANCE rows.
