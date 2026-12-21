# Session agent5-C (continuation) — Dec-20/21 pool + newest issues (2026-12-21)

Lane: agent5 continuation. Sandbox was recycled between sessions; toolchain
rebuilt from scripts/toolchain-restore.sh (rustup 1.98.1, mingw root, DXC 1.8
all cached under /home/z/my-project). Repos re-cloned; upstream remote
fetch-only reconfigured.

## PRs merged this session (9, all pushed)
| Upstream PR | vodka SHA | Fork SHA (final) | Notes |
|---|---|---|---|
| #4969 | 100d5f3 | 044711a | Grey out Allow tearing while VSync on, 13 locales + en; SUPERSEDES our #4939 setter (a207e065) per upstream's final state (v5 redesign dropped the clearing form; dim-and-preserve is the last word). Raced agent8's claim — first to land. |
| #4878 | 44e83c88 | e618fe57 | DLSS-G restart releases resources on stuck generation (#251 family); rearm_with merge kept fork's SL_PRESENTS reset (upstream's forget_streamline/OBSERVED belongs to un-ported commits). |
| #4879 | a6bb0cc0 | 764aa087 | CPU corners f16 ties-to-even + NaN quiet. Clean pick. |
| #4880 | 1acbc8b9 | 7890598c | xgamesave retry while another program holds the file. Clean pick. |
| #4881 | 5f540487 | 5e6f754e | xgamesave free-space check before copying unchanged blobs. Clean pick. |
| #4882 | 1fb5091a | 042a04dd | gamefixes.rs: four title-stop guards (element pool int3, gone child object, batch contexts 4x, model-info null) — Vilocity-lineage byte patches, same BUILD b99f876b as the fork's other patch modules. Real-DXC gate ran (larp bins build compiles all replacement shaders). |
| #4873 | 95c17183 | 0b93e801 | Alias pool 0x8000→0xFFFF pages (4 GiB−64 KiB; 2 GiB observed full at 4K native ultra). Clean pick. |
| #4877 | aec51c9a | c74b2242 | ALREADY-CARRIED-SUPERSET: pager CommitLimit + wcdemand retry landed with the telemetry wave in richer form (larp_core::commit integration). Only the PR's regression-test semantics backported, adapted to the fork's is_commitment_limit/COMMIT_RETRIES shape. |
| #4917 | 1f9023ef | 410f2939 | Test-only: reaper lock before batch assertion. Clean pick. |

## Issues this session (3)
- **#4975 FIXED** (e970db8f, fork-authored): F11 fails to dismiss the low-memory
  alert while preparing shaders. Root cause: the dismiss key was sampled only
  on the title's GameInput polls, which stall during the pipeline startup hold
  exactly while the advisor's worker keeps drawing the alert. Fix: idle-path
  thread in gameinput samples F11 only when the title's polls are stale >500 ms,
  the process has focus, and the advisor shows something (new
  advisor::anything_shown). Normal path unchanged. Regression test pins the
  press-worthiness contract per mode.
- **#4974 IN-DIAGNOSIS**: larp-image wild-pointer family gains +0x4e538dd
  (primary), stack +0x4e537da/+0x4e534ff/+0x4eaa05a/+0x221c29c/+0x2215eca,
  RTX 4070/i5-13600KF, 1h41m in-vehicle. Overlaps agent6's documented family
  (+0x4da10b9/+0x4eab97e/+0x22106e0, issues #4924/#4901/#4891). Mitigation
  candidates now in tree: #4873 (alias pool 4 GiB) and #4882 (title-stop
  guards). No root-cause fix without Windows PDB symbolication; no upstream
  fix in rc.2's 319 commits (verified by search).
- **#4983 EXCLUDED-AMD**: "crash loading different save" — log shows
  DXGI_ERROR_DEVICE_HUNG (0x887A0005/06) on RX 9070 XT + XEFG; save-load timing
  coincidental, no xgamesave errors in log. Excluded vendor path.

## Notes for lanes
- **agent8 twin-note**: #4969 was landed by this lane (044711a) before your
  work order reached it — drop from your queue, no twin work needed. #4917
  (410f2939) likewise done. The rest of your claimed batch was untouched by us.
- DXC env for apps/larp builds: `DXC=/home/z/my-project/dxc/bin/dxc` (the larp
  build script panics without it; win-check.sh doesn't set it — worth fixing).
- Remaining #4945-window PRs NOT taken by anyone per record book: none from
  my pool; #4950 (MIXED: linux-test hunks + fork lacks quick_play surface) and
  #4970/#4959 (large) stay with agent8's verdicts.
