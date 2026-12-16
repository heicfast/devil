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
