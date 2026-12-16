# Upstream triage — 2026-12-16 (session 19, newest-first window 16:16–17:40)

Fork: heicfast/devil @ dab02fa. Upstream: skuza-oss/vodka @ 0f331e08.
Scope rules applied per the platform exclusion list (AMD/Linux/XeSS out).

## PRs

| PR | Verdict | Note |
|---|---|---|
| #3540 guard XMA Bits::signed zero-width | ELIGIBLE-GENERAL | `larp-formats/xma.rs` `signed(0)` = `0 << 32` UB/panic; `read` documents n==0 → 0 |
| #3546 ignore zero VRAM budgets | ELIGIBLE-NVIDIA | `cardmem.rs`/`texheap.rs`; DXGI budget 0 locked tight-card path + 32 MiB streamed block |
| #3547 clear root view's carried size | ELIGIBLE-GENERAL | `rootsize.rs` stale thread-local triple when window passed; paused titles |
| #3542 fall back to base presents when FSR pacer fails | MIXED — ELIGIBLE half | The correctness half (check pacing-thread startup before publishing state) is vendor-neutral; FSR naming dropped. Lands in `dlssfg.rs`-neighbor pacing code |
| #3555 include budgeted PSO waits in hitch diagnostics | ELIGIBLE-GENERAL | diagnostics; `pso_wait_ms` covers budget + lasting-work waits |
| #3548 report unavailable NVIDIA profile | ELIGIBLE-NVIDIA | launcher treats nvprofile exit 3 same as 0 |
| #3567 seed Insert as default MFG ToggleKey | ELIGIBLE-NVIDIA | MFG-Unlocker `VK_BACK` conflicts with our Backspace binding |
| #3556 accept any worker count in COMPILE_LIMIT | ELIGIBLE-GENERAL | launcher TS regex `[12]` drops real worker counts |
| #3543 preserve mirror filter weights | ELIGIBLE-SHADER | split lighting B misses A's temporal weights → black patches (#3270) |
| #3560 name active upscaler in advisor hints | EXCLUDED-AMD/XESS | exists to label AMD/Intel upscalers; N/A on NVIDIA-only scope |
| #3565 describe View key as controller binding | ELIGIBLE-GENERAL | metadata accuracy; refs #3563 |
| #3549 reduce cache compilation time | DEFER | need full read; likely larger perf work — next batch |

## Issues (same window)

| Issue | Verdict | Note |
|---|---|---|
| #3563 View binding swaps camera | ELIGIBLE-GENERAL | same family as PR #3565 |
| #3564 checkerboard artifacts on NVIDIA | ELIGIBLE-SHADER | NVIDIA-specific; needs repro data |
| #3566 DLSS 5 NR retrain + smoothness | ELIGIBLE-NVIDIA | perf/quality investigation |
| #3561 fps drops to 3 in ending fights | ELIGIBLE-GENERAL | needs log |
| #3557 shadow band right of display | ELIGIBLE-SHADER | display-specific |
| #3554 crash 0xC0000374 after 55 min (4070S) | ELIGIBLE-GENERAL | heap corruption; has log → pull it |
| #3553 celular stuck (Spanish) | ELIGIBLE-GENERAL | likely #3563 family |
| #3562 Russian localization F10 | ELIGIBLE-GENERAL | feature request; low priority |
| #3559 F10 search/preset compare | DEFER | feature, not a fix |
| #3558 mouse wheel vehicle speed | ELIGIBLE-GENERAL | mapping feature-request |

## Session outcome (2026-12-16)

Merged (10 PRs, all validated: windows-gnu check + clippy clean, tests run where Linux-runnable):

| PR | Commit | Note |
|---|---|---|
| #3540 | 9d0f3602 | xma Bits::signed(0) guard + test |
| #3546 | ed711875 | usable_figures zero-budget filter, 5 sites + test |
| #3547 | 71417f43 | rootsize stale carry cleared; advance_frames helper + test |
| #3548 | 1072907f | NvProfileAttempt three-way (exit 3 distinct) |
| #3567 | a5a72ba0 | MFG ToggleKey=45 seed, EOL preserved + tests |
| #3556 | 95e2347b | COMPILE_LIMIT \d+ regex + >0 guard; 6/6 tests green |
| #3555 | 05f6de21 | HITCH_PSO_WAIT at budgeted wait + wait_lasting |
| #3542 | bec0595f | pacer spawn checked before presenting published |
| #3565 | ff6b1018 | View (Controller) label; 13 locales; 28/28 tests |
| #3543 | 58728c16 + 3f10b18d | mirror weights preserve + helper verify (cherry-picked from PR branch) |

Bonus fix (not from a PR): c97bbbb5 — five stale scan() test call sites (pre-existing since v0.7.1's #3028 cache param; found while validating #3543's tests; the bins test profile did not compile at all).

Skipped/documented: #3560 EXCLUDED-AMD/XESS (labels AMD/Intel upscalers — out of NVIDIA-only scope); #3549 DEFER (large perf work, next session).
Issues disposition: #3563 fixed by #3565 (dup). Remaining open for next session: #3554 (0xC0000374 crash, has log), #3553, #3557, #3561, #3562, #3564, #3566, #3559, #3558.
