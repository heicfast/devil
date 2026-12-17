# Upstream Issue Triage — Session 28 (2026-12-17F, issue lane continuation)

The operator's directive: logs first, 200+ issues this session, important
ones first. Executed: 209 dispositions with quoted evidence (38 new + 59
refreshed-comment issues re-adjudicated with their new data, 112
never-verdicted backlog issues first-passed), eight parallel review agents
(W23A-D, W23E1-E4) over the cached bodies, comment threads and downloaded
logs, reconciled against the session-22 master ledger with platform
evidence overriding family verdicts.

## Where everything lives

- Machine ledger (1,155 verdicted issues, evidence quotes per record):
  `upstream-work/master_ledger23.json` (copy:
  `download/ISSUE_LEDGER_SESSION_28.json`).
- Wave verdicts with per-issue evidence: `upstream-work/review23/W23*.json`.
- The 97-issue mini-ledger + signatures for this session's new/refreshed
  set: `upstream-work/ledger23_new.json` + `sigs23_new.json`.
- Raw materials: `upstream-work/logs/` (text attachments), `diffs/` (comment
  threads, refreshed where they moved).
- Method + briefing: `upstream-work/REVIEW23_BRIEFING.md`.

## Outcome (209 dispositions)

| Verdict | Count | Notes |
|---|---|---|
| in-diagnosis | 71 | each with the named missing datum (crashes.log offsets, A/B logs, DRED runs) |
| excluded-amd | 23 | reporter's own hardware quoted in every record |
| not-a-code-bug | 23 | BIOS/RAM/packaging/user evidence — #1739, #346, #1200/#2362 among them |
| needs-new-fix | 21 | root-caused, sketched; P0/P1 queue in the session doc |
| duplicate | 19 | named the tracked issue they duplicate (e.g. #3661→#2527, #329→#3573, #1640→#1406, #2362→#1200) |
| already-fixed | 19 | verified in-tree with file:line (e.g. #3712's display-keep-awake, #2420, #841) |
| excluded-linux | 15 | incl. NVIDIA-on-Linux (the OS is the scope); three waves caught the canned-OS bot-template false positives |
| fixed-by-merge | 11 | absorbed commits verified per issue (#3627/#3569, #3515/#3535, #2798, #2363...) |
| excluded-arc | 5 | XeSS/Arc asks, not carried by rule |
| fixed-here | 6 | a12774a (#3262/#2845/#3669), 279d01b (#3641, #3464-class), 116e15b (#2652) |

## This session's P0 work

1. **#3262/#2845 RT-tier blown lighting — fixed both halves.** The walkers
   half landed here (a12774a: title-made structure blocks zeroed; the walks
   answer empty). The replacement-shader half was landed by the racing
   session-27 lane (0875eca: .rtq sidecars refuse the 59 RayQuery
   replacements below tier 1.1; the stubbed translations run instead). The
   two mechanisms are complementary — one covers the title's own console-
   structure walkers, the other the prebuilt replacement shaders — and the
   combined tree carries both.
2. **#3641 FG present-chain cold-boot crash** — 279d01b: the background
   re-optimization pool stands down automatically under FG (#3464's measured
   interference in the exact window the cold-boot crashes lived).
3. **#2652 over-limit indirect dispatches** — 116e15b: the three measured
   programs join the OVER split list; DRED breadcrumbs named them, the
   community's own A/B proved splitting (not clamping) is the answer.

## Corrections to prior records

- #3623 is excluded-linux (Bazzite host, Titan X Pascal — reporter's own
  lines; the 22B triage doc's P0 queue row named it as the family head; the
  family's eligible members are #3262/#2845, both now fixed).
- #2766's "fixed-here" attribution (bc773f7) is a session-27-wave commit —
  normalized to already-fixed in the ledger.
- #3519's creep half stays in-diagnosis (the session-23 addendum governs;
  the new comment confirms the RayTracing-pool growth datum).

## The 21 needs-new-fix items (with their wave evidence)

P0: #3573 (walk family; cutscene register shape now known), #3250 (Reflex
PCL deadlock), the plain-Dispatch DRED family (2652's sub-family b).
P1: #3544, #3255, #3111 (+#3666), #794, #2782 (PR #2365), #3662, #2711
(PR #2808), #764 (PR #1123), #1339, #2068, #2580, #2762, #2185 (default
flip needs the visual retest), #2254, #2445.
P2: #3712's pad-cursor toggle surface (the keep-awake half is already
in-tree), #2982's sessionUiScale port (bug verified in main.ts:4809-4813),
#2955's repeated-offset datum.

## Platform-scope notes for the next issue lane

The E-wave classifiers found the exact noise session 22 warned about: Ryzen
CPU spec lines tagged "amd", and the needs-logs bot template carries
Linux/Proton tokens that do not belong to the reporters — #1448/#1995/
#2729/#3179/#3700/#3711 among this session's set were corrected to their
reporters' true Windows/NVIDIA evidence before verdicting. The canned
"OS: Windows 11" diagnostics line remains untrustworthy for exclusion;
RADV/vkd3d-proton/Z:\ tokens remain the OS tell. Comments were never cached
for 3054/3073/3087/3157/3179/3191/3196/3198 (outside session 22's deep-dive
set) — their waves verdicted from bodies + logs and the gap is recorded.

## Session 29 addendum: the 0.7.7-issue window (04:15–05:00)

- **#3756 (openNR + DLSS-FG device removal, RTX 4080)** — forensics from
  previous-run.log: the run is healthy at 60 fps until the openNR feature is
  made and its first frame evaluated; ~5 s later Streamline's own logs show
  GPU fence timeouts (waitCPUFence 500 ms, values 3466/20797+), the DLSS-G CPU
  pacer skips frames and its pacer worker times out; 20 s wedged with 11
  submissions in flight (list 24 of submission 14723 holds compute pipelines
  ce684a9201818f3f, 8bb272e763f76148, 02384a60fda6f2d0, 339d476c267c03c7),
  then DEVICE_HUNG removal while checking relay fences. The reporter's fork
  carrying OUR 0.7.6-era nr.rs + nr/runtime* ran the same combo 2h40 clean —
  our tree is the validated pre-guard baseline. Do not port upstream 0.7.7's
  NR changes without the in-flight suspect list above; the four compute
  pipelines are the named suspects for the wedge.
- **#3755 FIXED here** (build-time shader-pack digest, 4d3a760) — the
  hand-pinned SHADER_PACK_SHA256 went stale whenever shaders changed without
  the manual "regenerate" step; clean installs of v0.7.7 read a false "Fix
  needed" on every Recheck. The launcher's build script now derives the
  fingerprint from the same tree the release zip is cut from.
- **#3754 (map 5 fps after 0.7.7)** — a 0.7.7 perf regression on RTX 4090;
  no logs attached yet, needs the 0.7.6→0.7.7 delta + a repro before any
  action; recorded for the perf lane.
- **#3753/#3752/#3750 (CPU 100%, stutter, low fps)** — no logs, no
  versions, no repro steps; not actionable beyond the standing P1 queue's
  CPU-submission-bound item (#488 family). Requested logs; not counted as
  dispositions.

## Session 30 addendum — the P1 queue's second wave

- **#2445 FIXED** (1c15e63): `LARP_UNPROMOTED_HASHES` per-shader promotion
  opt-out — RenoDX's three swapped shaders (7c649c422f6208e4,
  6c948c6e56430fb7, 886e627be0526323) translate through the stock-ABI path by
  16-hex BLAKE3 prefix, everything else keeps promoted bindings. Test row
  pins the matcher.
- **#3662 FIXED** (02836f1): rotation minigames (fishing right-axis,
  rotate-right-stick) follow the mouse's direction — any size of circle turns
  the stick one full revolution; hold-type minigames keep the accumulated
  positional stick. native_actions publishes the matched hash; mnk picks the
  variant in mode 3. Root cause per the maintainer's analysis: ~370 counts
  for full deflection made circles hug the edge.
- **#764 FIXED** (1528ce8): PR #1123 port — GI low/medium/high get ultra's
  lighting grid (title+0x6B4D760 rows' first two words), stopping the
  indirect-shadow flicker; 840466e already carried the LARP_FILLED_LEVELS half.
- **#2711 FIXED** (fbbf1fe): PR #2808 port — the 4K UI overlay plane stays on
  at 4K (settings + budget pair), and single-plane presents drain inputs and
  skip the warp with the new WarpState::NoUiPlane.
- **#2782 FIXED** (653b227): the first_person toggle going off between
  selector runs restores the title's mode at once through the retained mode
  address. PR #2365's 700-line view_state::Update rework remains the
  upstream fix direction; its RVAs need on-hardware validation against this
  fork before grafting.
- **#794 FIXED** (4353cc2): the fast path no longer routes persistent binds
  away from their constcheck in diagnostics builds (the reporter's validated
  gate removal); our diagnostics build compiles clean, the E0308s do not
  reproduce here.
- **#3111/#3666 FIXED** (c3a1184): PR #3666's signal/wait half — A1 signals
  at its 0x15b5120 handoff, A2 waits before recording, the exec_task safety
  net gains a task-exit backup; LARP_LIGHTING_A1_SYNC=0 restores the old
  behaviour. The PR's LightingOrder scheduler hunks build on machinery this
  fork does not carry.
- **#3255 FIXED** (ed485ff + 5559d7f): the signed unattributed card-memory
  gap in the summary (PR #3308's half), plus Pool::NeuralRendering and
  Pool::FrameWarp rows with the four attribution sites re-pointed — NR's and
  Frame Warp's card bytes are named at last.

### Dispositions (no code; recorded for the owning lanes)

- **#1339 (binocular/safe zoom frame drops)** — the maintainer's own
  LARP_CARD_TIMES trace attributes the extra time to the game's LOD
  selection drawing more geometry at narrow FOV (mesh+pixel 5.3→17.1 ms,
  draws 10.7k→14.5k), no VRAM pressure, no pipeline creation; the open
  vodka-side question is the command-list gap, for which the three-knob A/B
  (LARP_VIEW_STRIPES=0 / LARP_ASYNC_COMPUTE=0 / LARP_SEND_AS_PREPARED=0)
  still has no data. Needs that on-hardware A/B before any code; routed to
  the perf lane.
- **#2580 (Meet the Heders reverse softlock)** — reproduces across 0.7.2→
  0.7.5 and input devices (keyboard, wired DualSense); the bugreport zip
  (36361762) is downloaded in the triage cache. Needs the title-side
  sequence diagnosis from the dump; queued with the zip named.
- **#2762 (road detail pop-in, Vice City)** — the reporter's own fix is
  LARP_DEFER_LISTS=0 + LARP_IN_WORLD_PIPELINE_WORKERS=16, i.e. the deferred-
  lists latency the perf work trades; the family (#1869/#3236/#3320/#3408)
  wants a defaults decision with on-hardware A/B, not a blind change.
- **#2254 (no sound without Windows Spatial sound)** — read; the audio path
  requires the spatial component. A code-side fallback is a feature port
  (the audio stack's own rendering path), deferred to the audio lane with
  the issue named.
