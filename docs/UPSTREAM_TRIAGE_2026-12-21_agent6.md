# Upstream Triage — 2026-12-21, agent6 lane (newest-cluster pass)

Scope: newest open PRs and issues on `skuza-oss/vodka` at 2026-12-21T04:00Z,
created 2026-12-20T22:00 → 2026-12-21T04:00 (the "last hours" directive:
newest first, then backwards). Method per protocol: API metadata + full diff
review for PRs; body/comments/logs for issues (subagent log-first pass,
verdicts in `upstream-work/issue_triage_newest.{md,json}` — scratch dir,
not committed).

## PR triage (15 newest open PRs)

| PR | Title (short) | Verdict | Notes |
|---|---|---|---|
| #4939 | VSync/Allow tearing mutually exclusive (launcher) | ELIGIBLE-GENERAL | Adapts to fork main.ts `setLaunchOptionValue` (fork has no pages/settings.ts). Fixes issue #4933. |
| #4930 | Env BRDF/Hair LUT bake protection + LARP_ANISO_16 + LARP_FILES_BUFFERED | ELIGIBLE-NVIDIA | 8 files, whole-mechanism port. BAKE_PIXEL_SHADERS 4→12 (#335 family), aniso16 seed table, files buffered read flags. |
| #4929 | Never overwrite unreadable uw-options.ini | ELIGIBLE-GENERAL | Fork options.rs is same-vintage; near-clean port. |
| #4927 | Wave32 LDS shadow reduction merges, NaN/OOB guards, strict_fp | ELIGIBLE-SHADER | 25 shaders + larp-shader/bitcode.rs. Fork has all files; pins need recompute (test's own algorithm). |
| #4926 | WddmSpillGuard proactive trim + STRIPES 16384 | ELIGIBLE-GENERAL (memory) | Fork has all trim targets; fork's own `trim_if_needed` (lmb VRAM-creep) must be preserved — spill path needs upstream's non-blocking shape. |
| #4925 | RR: un-exposed HDR reactive mask, bilinear hit upsample, Behind<T> pipeline make | ELIGIBLE-NVIDIA | No XeSS hunks in diff (title mention only). Behind<T> = the #4924 loading-screen watchdog family. |
| #4917 | Wait for in-flight texture reaper in tests | BLOCKED | Targets upstream `placed_unmap_tests`/`REAP_TEST_LOCK` machinery the fork never took (fork: `placed_mip_tests`). No equivalent race surface verified. |
| #4915 | LARP_LOG_HITCH_DETAIL long-frame submission breakdown | ELIGIBLE-GENERAL (diagnostics) | Fork host.rs anchors differ (fork send/submit machinery); hand-port of instrumentation points. Feeds #4922/#4938/#4905 diagnosis. |
| #4914 | Keep warm manifest with D3D12 diagnostic switches | ALREADY-CARRIED (substance) | Fork RUNTIME_ONLY line ~365 already lists LARP_D3D12_DEBUG/GBV/DRED; only the test keys are missing — porting test coverage. |
| #4912 | Pack underwater mask atomics (groupshared 32→16) | ELIGIBLE-SHADER | 2 shaders + v072 pin recompute. |
| #4911 | 8 GB VRAM governor (PressureTier, residency tiers, D3D12MA trim) | ELIGIBLE-GENERAL (SPLIT, heavy) | Fork has NO d3d12ma module (that half N/A); fork residency.rs is different machinery (async paging) — name collision. Portable: PressureTier, burial lag, MEMORY.copies LRU, cold shadow demotion, telemetry, kill-switches. Claimed by this lane as follow-up after the batch; do not race. |
| #4907 | Placed-texture census made-bytes | ELIGIBLE-GENERAL (partial) | Fork already has placed_hosted/placed_hosted_mb (#3630 adaptation, footprint-based). Genuine delta: made-bytes accounting (host+twin+plane) + HostTexture::sized + census test. |
| #4896 | VKD3D_CONFIG=fault 5 s wait note | EXCLUDED-LINUX | Pure vkd3d-proton (Linux/Proton) documentation; fork dropped VKD3D paths. Skip. |
| #4893 | Repair invalid saved settings instead of blocking saves | ELIGIBLE-GENERAL (launcher) | Fork config.rs close cousin; adapt with fork's theme set and budget bounds. |
| #4887 | Frame Warp/direct warps skip without a UI plane | ELIGIBLE-NVIDIA | NoUiPlane state + direct_inputs + generation_path arity; fork framewarp.rs is same family. |

Exclusion-token gate on all 15 diffs (added lines): zero functional hits
(one pre-existing status string "FSR/XeSS frame generation" is context, not added).

## Issue triage (32 newest open issues, #4887–#4941)

Subagent verdicts: 22 eligible / 10 excluded. Buckets:
ELIGIBLE-CRASH 6 (#4924, #4901, #4891, #4895, #4897, #4903), ELIGIBLE-PERF 7
(#4938, #4935, #4922, #4928, #4905, #4898, #4894), ELIGIBLE-VISUAL 5 (#4934,
#4932, #4909, #4900, #4936), ELIGIBLE-FEATURE 3, ELIGIBLE-QUESTION 1;
EXCLUDED-AMD 7 (#4916, #4910, #4906, #4899, +3), EXCLUDED-XESS 2 (#4937, +1),
EXCLUDED-LINUX 1.

Plan for this session's issue work (log-first, no blind fixes):
- #4933 → fixed by PR #4939 port (verify + document).
- #4924 + #4901 (0x80000003 / int3 on loading screen + long-session AVs in
  `larp-image+0x4da10b9`/`+0x22106e0`) → #4925's Behind<T> (conversion-pass
  pipeline made off-thread, never waited on) is the candidate root cause for
  the watchdog class; symbolize offsets against our v0.8.1 PDB if reachable.
- #4922 (LARP_TEXEVENTS_DEFER_BLOCKED hitches) + #4938/#4905 (thin_wait
  hitches) → port #4915 (LARP_LOG_HITCH_DETAIL) as the diagnosis surface;
  verdicts documented with the reporters' A/B data (0=0.4/min vs 1=1.1/min).
- #4935/#4894/#4898 (VRAM creep) → #4926 spill guard + #4907 census bytes
  land the first mitigation layer; #4911 governor queued as the heavy fix.
- #4921 (mouselook raw-input thread fails to re-arm) → own root-cause pass in
  larp-hle mouselook after the PR batch.
- #4897 (RTSS overlay + DLSS-G crash) → read stack, check against fork's
  take_for_framewarp/dlssfg present path.
- Excluded items: documented with hardware evidence; no code action.

## Claim (this lane, agent6)

PRs: 4939, 4914 (test delta), 4929, 4912, 4926, 4907, 4930, 4887, 4925,
4893, 4915, 4927, 4911 (in that working order; 4927/4911 are the heavy tail).
Issues: 4933, 4924, 4901, 4922, 4938, 4935, 4894, 4898, 4905, 4921, 4897,
4891 (log-first dispositions; fix only what is verified). Other lanes:
please don't race these numbers; the record book gets exact keep/drop
per PR and per-issue verdicts as they land.
