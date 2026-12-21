# agent8 roadmap (2026-12-21T08:20Z, newest-window lane)

Claim (record book entry of the same timestamp):
- PORT (10): #4942 #4953 #4963 #4971 #4951 #4948 #4949 #4969 #4978 #4970
- VERDICT-ONLY: #4943 (already-carried-equiv, fork architecture), #4961 (EXCLUDED-XESS),
  #4959 (DEFER large VODKAPAK VFS), #4950 (DEFER upstream maintainer review pending +
  fork lacks quick_play module surface), #4973 (DEFER fork lacks src-tauri/process surface,
  needs semantic rework in a launcher session), #4964 (verify-only: msvc-gated icon embed)
- ISSUES: newest window #4945-#4977 log-first disposition (20).

Work order: crash/input first (#4942 #4951 #4948), then frame (#4953), memory (#4963),
carry-scan (#4971), settings (#4949), launcher UX (#4969 #4978), then the big #4970,
then the issue window. Gates per port: win-target check+tests on touched crates, clippy
-D warnings, launcher node --test + tsc when launcher touched, exclusion grep on added
lines, v072 pin suite only when translator/replacement sources change (none here).
Race protocol as usual: fetch origin before each port, first to land wins, twin-drop
recorded.
