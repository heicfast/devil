# Upstream Issue Triage — Session 22 (2026-12-17, issue lane)

Log-first full pass over **1,692 open upstream issues** (fetched 19:45–19:52Z,
newest first, per the operator's directive). All comment threads (1,377 issue
files, 4,262 comments) and all text attachments (≈700 logs, large ones kept as
head+tail evidence) are cached under `/home/z/my-project/upstream-work/`
(logs/, diffs/issueNNNN_comments.json) for the next lanes.

## Method

1. Every issue's body, comments and downloaded logs were signature-extracted
   (exception codes, module+offset, panic lines, GPU/OS evidence, versions,
   LARP_* switches) into `sigs22.json`; clusters keyed on exception+module.
2. Ten parallel review agents (W1–W10, briefing
   `upstream-work/REVIEW22_BRIEFING.md`, verdicts in `upstream-work/review22/`)
   deep-read the families: W1 0x887A0005 device-removed (138), W2 0x80000003
   breakpoints (123), W3 0xC0000005 access violations (79), W4 DXGI/misc (104),
   W5 exit-code-1 (84), W6 fail-fast/stack/heap/OOM (27), W7 platform-exclusion
   verification (344), W8 the 21 newest (deep), W9 KB title-families (69),
   W10 prior-mentioned upgrades (150). Every verdict carries a quoted evidence
   line; zero-speculation rule enforced.
3. Reconciliation (`scripts/reconcile22.py`): platform evidence overrides
   family verdicts; my landed commits upgrade their covered members; results in
   `upstream-work/master_ledger22.json` (992 issues verdicted).

## Outcome (992 verdicted; 684 resolved-class)

| Verdict | Count |
|---|---|
| excluded-amd (reporter's own hardware quoted) | 238 |
| already-fixed (fix verified in this tree + doc cite) | 122 |
| excluded-linux (incl. NVIDIA-on-Linux: OS is the scope) | 119 |
| not-a-code-bug (packaging/user/machine evidence) | 76 |
| needs-new-fix → this lane's P0/P1 queue (below) | 50 |
| fixed-by-merge (absorbed commits, verified per issue) | 47 |
| excluded-arc | 14 |
| duplicate (of a tracked issue, named) | 12 |
| fixed-here (this session's 6 commits) | 6 |
| in-diagnosis (missing datum named — stays open) | 308 |

484 of the resolved-class are brand-new dispositions; 200 re-verify prior
verdicts with the newly cached logs (mostly prior in-diagnosis upgraded or
prior skips confirmed). 700 smaller non-crash clusters remain unassigned for
the next issue lane.

## Fixes landed this session (the P0 tail of the needs-new-fix queue)

| Commit | What | Upstream anchor |
|---|---|---|
| 60d24fa | instance-list guard stops the #2700 overflow before the list's end is overwritten | vodka PR #3217, ported |
| b43b603 | frame-batch take waits for a pool context instead of its fatal int3 | vodka PR #3402, ported |
| 1bdc385 | 512 MB floor for explicit budgets kills the 8-as-GB thrash-to-DEVICE_HUNG | vodka PR #2557, ported |
| 944c306 | BDD corrupted-chain walk fails its program, not the worker | vodka #2067 (fork hardening) |
| 07e281e (parallel lane; my identical e642bf5 dropped at the race rebase) | LARP_THIN_STREAM_YIELD is opt-in again — our 19c68e6 adaptation had silently reverted vodka bf7b00e's decision; upstream/main verified | drift repair |
| b91d114 | the mirror's 302 asset host (lucia.st) passes the release-host check | vodka #2490 (fork fix) |

## The P0/P1 queue for the next lanes (needs-new-fix, 50 members)

P0 crash clusters (root-caused, not yet fixed):
- **#3573 family (SRL-prestream null-child walk)** — recursive walk at
  larp-image +0x3de5cea read 0x0 / +0x3de5030 read 0x2c; `script program: 0x0`;
  members: 3573, 2972, 1454, 733, 1406, 289, 3013, 463, 68 (+#3594/#3166 the
  write-0x10 variant at +0x4f3fc13/+0x5c405 — W3/W8 both P0). Needs
  symbolication of the +0x3de walk + a hash-gated guard (the #3042
  language_guard pattern) or an HLE-side prestream fix.
- **#3623/#3262/#2845 RT tier≤1.1 dropped dispatches** — rt.rs `make_ready()`
  returns None below tier 1.1, the title's RT lighting passes still run, their
  compute pipelines are refused (identical hashes 32ed072b…), dispatches
  dropped → black/blown rendering. Safe path: present with console RT-off
  instead of dropping.
- **#3250 Reflex/PCL-path loading deadlock** — 7/7 repro,
  vodka.exe+0x8102d stall → watchdog write at +0x23cf683.
- **#2067's trigger class** (memory exhaustion under pipeline compile) is
  guarded by the absorbed wave; the residual sites W6 named (BOUNDED_SCALAR
  reads default path, replacement-DXIL bitcode validation) remain P1/P2.

P1: #2445 LARP_UNPROMOTED_SHADERS, #2185/#2222/#2264 LARP_PINGPONG_EXCHANGE
default (three reporter A/Bs prove the class — visual retest needed before a
default flip), #2254 WASAPI non-spatial fallback (PR #1264 design, cached),
#3512 WHEA PC-Setup check port (queued since session 21), #2704/#2655
lighting-split safe default, #3634 RB-key regression A/B (upstream 0f3cfc6's
eval_pad — the fork carries the old form and is likely clean; verify + record).

## Platform-scope note

The launcher prints a canned `OS: Windows 11` diagnostics line even on Linux
runs (#2537 evidence) — that line is untrustworthy for exclusion; RADV/vkd3d/Z:\
tokens betray the real OS. Classifier noise (Ryzen CPUs tagged "amd", hybrid
iGPUs, "fsr/xess: missing" DLL inventory) was corrected by W7's per-issue
verification; 56 mis-flagged NVIDIA+Windows reporters were retained for the
crash families (#1731/#2348 wrongly-EXCLUDED rows in
UPSTREAM_TRIAGE_2026-12-15.md are corrected here).


## Session 26 addendum: #3250 log forensics (vodka-logs.zip, 17 MB launcher.log)

The failing run's timeline: 60 fps loading-screen frames through 02:31:53
(101541 pipelines being made); 02:32:08 hitch dt=492 ms draws=2 making=0
(the frame that never completes); load-side setup continues (audio APU
workers at priority 2, native actions, LPT dep_sem wave 1: count=62
dep_total=36 ready=36 — the LPT semaphores are all ready); 02:32:28
"DLSS: first frame evaluated" — the run's first DLSS evaluation — then
20 s of nothing, the stall report, and the title's own hang check
writes 0x0 at +0x23cf683 (its deliberate crash on a failed hang check).

Stack chain: title-main waits INSIDE the ingame_tick body (its internal
wait at +0x23cf735, called from +0x8126a7 inside the tick at rva
0x812620) for the render thread; a render worker waits at a phase
dependency +0x43c3d6e (from +0x23cf4f2) that never completes; every
host thread idle. The placement line says nothing was bound ("all
alike"), so the v0.7.4 priority/placement work is NOT the trigger on
this run. The reporter already bisected every split/LPT/boost/audio
knob off — still hangs — and it reproduces with FG and MFG off.

What the logs point at: the first DLSS evaluation's present path (the
present hook + the tick's internal wait interplay). The definitive
next step for the owning lane: the upstream v0.7.3→v0.7.4 delta
(sendprep / framewarp / residency changes landed in that window) and a
live A/B of the present path with LARP_SEND_AS_PREPARED=0 first — the
log shows sendprep active every 5 s on this run. Not fixed here: a
blind knob-flip is not a root cause; the forensics above are the
deliverable.
