# Session agent5 — Dec-20/21 PR wave + newest issues (2026-12-21)

Lane: agent5 (newest-window PR port lane; negotiated split with agent6 per
todo/agent/assigned-6/ROADMAP.md — agent6 took #4914/#4912/#4926/#4907/#4930/
#4887/#4925/#4893/#4915 + the issue-disposition window).

## PRs merged this session (7)
| Upstream PR | vodka SHA | Fork SHA (final, post-rebase) | Notes |
|---|---|---|---|
| #4929 | 6ccc52af | 54eb2f9e | uw-options.ini unreadable never overwritten; clean pick |
| #4939 | 8ef590b8 | a207e065 | VSync/Allow-tearing mutual exclusion (fixes upstream issue #4933); semantic port to fork main.ts:3595 + VM-harness test |
| #4927 | c63f341e | 545a9f07 | Wave32 LDS merges, NaN/OOB guards, strict_fp; 4-file conflict resolution; NULL_SLOT/TITLE_LIMIT/HEAP_VIEW_SLOT substitution for hardcoded 999999u/606782u/606783u; 4e816e1e NOT taken (fork's 7500f596 = GimzzyLarp 39dd3c0 duplicate); v072 translator pin recomputed d18c8a6a→182f87b0 (tool validated by reproducing old pin on pristine HEAD); pre-existing clippy dead-code red on FpTrunc/raw_buffer_load_i32 repaired (allow per crate idiom) |
| #4874 | f858a830 | 70f9d72a (rebased) | dstorage ERROR_NO_SYSTEM_RESOURCES bounded retry (10/50/200ms); clean pick |
| #4871 | 9d80c55c | e98b1e88 | XMemMapPhysicalPages partial-failure rollback (map_runs extraction); clean pick |
| #4875 | 3e9414c3 | af261eca | end-of-title cleanup 5s deadline; conflict merged with fork's NGX shutdown_nvidia() step (Legend cc1a33f) into the cleanup closure |
| #4876 | 07780e74 | 982e2aa6 | residency paging-fence bounded 50ms beats; conflict resolved keeping fork's 8bd566ea TIMING accounting, dropping upstream's record_elapsed/HITCH_RESIDENCY duplicate; beat + wait_once tests kept |

## Verdicts (not ported, with reasons)
- #4883 FG present serialization: ALREADY-CARRIED-EQUIVALENT — fork's 56c4056 (Legend 278c845, session 29) serializes all GRAPHICS-queue Presents unconditionally for the same nvwgf2umx crash class.
- #4872 60s card-wait bound + watchdog feeding: DEFERRED — fork's cardwait.rs evolved a superset (Mode::Watchdog, on_bound #2897 lost-signal breadcrumbs); the PR's feeds_at design needs a semantic re-work session, not a pick.
- #4884 DXVK hideNvidiaGpu: EXCLUDED-LINUX (linux/, Wine/DXVK defaults).
- #4896 VKD3D_CONFIG fault semantics: EXCLUDED-LINUX (vkd3d-proton wait behavior).
- #4911 8GB VRAM governor: agent6's split analysis — d3d12ma half N/A (fork has no such module), PressureTier/cold-shadow halves portable but need a new module name; left for a dedicated session.
- #4927's 4e816e1ef600ddcf half: NOT taken — true duplicate of fork's 7500f596 (recorded per twin rule).

## Remaining pool for the next session (agent5 continuation or any lane)
#4873 (alias pool 0xFFFF pages, 14+), #4877 (pager warm-commit giveback, 197+), #4878 (DLSS-G stuck-generation release, 48+), #4879 (CPU corners f16 ties-to-even, 33+), #4880 (xgamesave sharing retry, 110+), #4881 (xgamesave free-space check, 234+), #4882 (four title stops, 367+), #4917 (test-only, 3+), #4915 (hitch_detail, 172+), #4872 (deferred — semantic rework), #4911 (portable halves).

## Gates used per port
win-target check (touched crates, --all-targets/--tests), clippy --lib -D warnings,
real-DXC compile of touched shaders (cs_6_6/ps_6_6, -O3, -DLARP_VIEW_HEAP_SIZE),
launcher node --test + tsc --noEmit (when launcher touched), exclusion grep on
added lines (all 0 hits), v072 pin suite recomputed where translator sources changed.

## Issues
agent6 owns the #4887–#4941 disposition window per the negotiated split.
#4933 (VSync+tearing) is fixed-by-merge via this lane's #4939 port.
