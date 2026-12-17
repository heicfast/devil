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
