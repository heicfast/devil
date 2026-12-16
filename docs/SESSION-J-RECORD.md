# Session Report — Upstream Sync COMPLETE + Phase 2 Start — 2026-12-16

## The headline: the upstream sync is DONE
All 18 gap commits between our v0.7.5 sync point (926b76c) and vodka's latest are now in this fork's main. This session landed seven of them as adapted ports; the parallel lane landed the rest (each verified by content tokens before skipping). Final state: **workspace compile+tests 0 errors, clippy (lib) 0, launcher suite green, excluded-token gate 0** (no AMD/Intel-graphics/VKD3D/Wine code paths).

### Landed by me this session (all pushed, compile+clippy clean)
| Commit | What | SHA |
|---|---|---|
| 19c68e6 | #1896 driving texture streaming: Dekker-epoch pipeline-worker ownership, thin-list priority modes, urgent DirectStorage boost, decoded-cache reclamation | f2294c2 |
| f71bf6b | Auto Perf Alerts (F11) + live Limiter advisor, all 13 locales; **xefg (XeSS-FG) status check removed per platform scope** | 06d3973 |
| 1c0235c | HDR picture settings #1287/#1538: peak nits/black level/brightness/live HUD paper-white, sliders dim unless HDR10, startup refresh; launcher dim-gating + nits readouts implemented | 5882a08 |
| 164d9fa | Launcher GPU arch detection, VRAM fit bar, Experimental/Heavy-VRAM badges, 1-click Trim-to-fit + Undo, Config fit triage | b90fa723 |
| bfc640e | F10 Picture split into Picture + HDR & FX (settings.ini compatible) | 8536eb00 |
| bc03b22 | rain/barrier guards, verify-release-gate.ps1 (427-line Windows release gate), v0.7.6 changelog rows | ce222ef6 + 95aa57c2 |
| 3f1f5ef (W1 crash half) | Lock-free SEH crash reporting: Text<N> fixed-capacity formatting, bounded frame walk, file-first sinks, the async logger's 150 ms lock-free drain hook — completing the lane's async-logger half of W1 | a097a301 |

### Landed by the parallel lane while I worked (verified, then skipped)
b3fd722 (descriptor poisoning — 993cf35), db5079b (#416 audio — e9e9e1a), bf7b00e (THIN_STREAM_YIELD opt-in — 07e281e), 0f3cfc6 (lazy NGX #2629/#2633), 8792e78, 1280548, 6fe66ca, 8080459, a40d8cf, 90aeb8f, 0f331e0, rain/barrier guards, and the W1 async logger (logging.rs).

### Exclusion gate verdicts (applied everywhere they appeared)
Wine/RADV allocator retirement (#2375) never carried; LARP_AMD_FAST_FP / LARP_AMD_GLASS_PREPASS / VKD3D_CONFIG / LARP_ALLOCATOR_RESETS keys stripped; xefg status check removed from the advisor (NVIDIA-only frame generation). The Radeon-gating TEST in pcsetup was kept (capability detection is required by the platform scope).

## Phase 2 progress
- **RT-ON anomaly (RTX 3070 28→17, PortWatchVI) FIXED** (77f5457f): root cause = the RT-ON working set (~10 GiB) spills an 8 GiB card into shared memory. The advisor now says "turn off ray tracing" pre-emptively (≤9 GiB card + RT on + near-full share), with tests, before the collapse instead of after it.
- **DRS controller LANDED** (625e15ed): opt-in LARP_DRS=1 — GPU-busy EMA (α=0.25), 5 s @95%+ while impaired steps the internal scale down, 10 s @75% climbs back, user's scale the ceiling, ultra-perf the floor, every step logged.
- **Percentile lows (1%/0.1%)**: already fully landed by a lane (frame_lows + F9 wiring + tests) — verified, no work needed.
- **Not finished** (next session): the DRS diagnostics-report line (state() was deferred), the ambient GTX-16 stub re-evaluation, and on-hardware validation of both new features (they compile + pass unit tests; real-GPU numbers come from the Windows CI/testers).

## Incidents handled honestly
The lanes pushed overlapping ports twice mid-session (b3fd722+db5079b+bf7b00e; then f71bf6b as faa8c20; then 154beccb racing my 1c0235c) — each race was reconciled by content-token verification, dropping my duplicate or taking the lane's CI-validated files whole (the settings.rs dedup in 625e15ed documents the last one). One sandbox-wipe mid-session took the mingw toolchain again (restored). One clippy slip (the barrier-test underscores) went to remote and was fixed in a follow-up commit (95aa57c2), not history-rewritten.

## Continuation (send a follow-up message)
1. DRS diagnostics line: wire state() into sysreport + on-hardware A/B (LARP_DRS on/off).
2. Ambient GTX-16 stub re-evaluation (the queued item).
3. The parked branch upstream-sync-3f1f5ef can now be deleted (everything valuable from it landed).
4. Rotate the GitHub token as planned.
