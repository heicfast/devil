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
