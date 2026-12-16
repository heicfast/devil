# Upstream Triage — 2026-12-17 (Session 21, PR & issue lane)

Scope of this pass: items created in upstream `skuza-oss/vodka` since
2026-12-15T00:00Z — 347 new open PRs and 492 new open issues pulled
(newest-first per the lane directive). The newest cluster
(2026-12-16 15:00–17:50) was triaged item-by-item with full
diff/log/attachment review; the remainder is classified by title/spec-line
evidence and joins the session-6 queue.

New-pool headline counts (title/spec-line classifier, the session-13
standard — exclusion requires the reporter's OWN hardware):

- Issues: 70 title-excluded on sight (48 AMD, 19 Linux/Proton, 3 XeSS),
  97 crash-class candidates, 325 other eligible (needs-read).
- PRs: 347 open (62 gpu-scoped, 22 linux-flagged, 10 amd-flagged,
  2 xess-flagged, 15 launcher, 9 shader, 8 memory, 8 hle, 7 gameinput
  and more by title prefix).

COORDINATION NOTE: this classification was produced in parallel with
the lane that recorded itself as sessions 19/20/I, which merged the
same 12-16 cluster PR set first. The FINAL STATE column records the
reconciled outcome; do not re-merge the carried rows. Pull origin and
check this table before claiming a PR.

## PR verdicts — the reviewed 20 (newest cluster)

| PR | Verdict | Final state after the race |
|---|---|---|
| #3521 | ELIGIBLE-GENERAL | MERGED here (84aacf9) |
| #3547 | ELIGIBLE-GENERAL | carried by the parallel lane (5227824); my duplicate dropped at rebase |
| #3556 | ELIGIBLE-GENERAL | carried by the parallel lane (498ae1d) |
| #3535 | ELIGIBLE-GENERAL | MERGED here (c8a4e3f); closes #3515 |
| #3540 | ELIGIBLE-GENERAL | carried by the parallel lane (d7557ea, incl. the frame test this lane had dropped) |
| #3555 | ELIGIBLE-GENERAL | carried by the parallel lane (f881abc) |
| #3543 | ELIGIBLE-SHADER | carried by the parallel lane (4fd24c5 + ebed982 test follow-up); fixes the #3528 class |
| #3449 | ELIGIBLE-SHADER | MERGED here (9784ef0) |
| #3565 | ELIGIBLE-GENERAL | carried by the parallel lane (f0d497b); my be61cc6 aligns the 12 locale values to the PR's verbatim text |
| #3493 | ELIGIBLE-GENERAL | MERGED here (a081940) |
| #3567 | ELIGIBLE-GENERAL | carried by the parallel lane (13b102c); closes #3514 |
| #3548 | ELIGIBLE-NVIDIA | carried by the parallel lane (543caf8) |
| #3495 | ELIGIBLE-GENERAL | MERGED here (99f23cc) |
| #3546 | ELIGIBLE-GENERAL | carried by the parallel lane (06645fd) — no longer this lane's queue item |
| #3542 | EXCLUDED-AMD (CORRECTED) | carried vendor-neutrally by the parallel lane (e52ae67): base-presents fallback for the frame pacer, no FSR path. Original verdict corrected — the class is vendor-neutral even though the PR's reporters used FSR |
| #3569 | ELIGIBLE-NVIDIA | QUEUED with port plan. NR retry under VRAM pressure; 5 anchor sites in the fork's reworked dlss/nr.rs + the fork-only fits_budget test at ~1951 to rewrite |
| #3533 | ELIGIBLE-GENERAL | QUEUED with port plan. own_memory give-back for XMemVirtualAlloc; 3-file graft, install anchor at apps/larp/src/mips.rs:2682, larp-game Calls entry |
| #3402 | ELIGIBLE-GENERAL | QUEUED with port plan. frame_batch_take SEH guard (empty context pool int3 at +0x8f67e7, title-hash gated); frame_batch_take.rs verbatim + crash.rs/run.rs hunks env-gated |
| #3461 | ELIGIBLE-GENERAL (SPLIT) | QUEUED. take the watch.rs watchable_pages core; drop the #3314 CI prereqs + linux/tests |
| #3445 | ELIGIBLE-GENERAL | QUEUED with port plan. DXC-change DXIL rebuild stamp; pin split needs both digests recomputed; the fork's compile_pending carries an extra heap field |
| #3512 | ELIGIBLE-GENERAL | QUEUED with port plan. WHEA-Logger PC Setup + 0xC0000005/1D hint (fixes the #3505/#3414 ask); fork-flat pcsetup.rs/process.rs re-home; drop the linux stub |
| #3492 | ELIGIBLE-GENERAL | QUEUED. structured Play-crash reporting; host.rs removal header ports, card semantics need re-implementation on the fork's message-string surface |
| #3438 | ELIGIBLE-GENERAL | QUEUED. preparation_checkpoint note; needs primary_exception diagnosis carried too |
| #3539 | ALREADY-CARRIED | fork's fresh_sample has the min(asked, system) clamp inline (cardmem.rs:231-240); the advisor.rs half targets the unported Perf Advisor |
| #3560 | MIXED→BLOCKED | DLSS half eligible, but the whole feature depends on the unported Perf Advisor (upstream f71bf6b + 0f331e0); FSR/XeSS arms excluded regardless |
| #3568 | MIXED→SPLIT-DEFERRED | RU overlay scaffolding (font/flag/perf) portable, but only 16% of the menu/ru.rs keys match the fork's menu; needs the #366-style per-key locale session |

## Issue verdicts — 25 dispositioned (B-lane deep reads + merge pairs)

EXCLUDED (reporter's own hardware/spec line): #3571 (RX 6600, FSR-only
session, 0x887A0005/06 hang — the open upstream #3140 AMD class),
#3522 (RX 6650 XT, same class), #3501 (RX 6750 + "fsr 2"), #3354 (RX
9060XT, v0.6.3), #3532 (CachyOS + GE-Proton/vkd3d-proton MFG pacing).

NOT-A-CODE-BUG: #3414 (0xC000001D with Zen4-legal instruction bytes plus
10 unrelated signatures across sessions — machine/overlay instability,
the #308 class; the fork carries the #815 x86-64-v3 startup gate and
would surface the fault via the #3512 WHEA check), #3228 (98%-truncated
user audio.rpf at +0x4ffd8b8 — reporter fixed it by re-copying; fork
launcher already prints the corrupted-RPF guidance).

ALREADY-FIXED: #3536 (breakpoint at +0x22106e0 with the
+0x2219650 frame — the fork's #485-class render-size/DLAA gating in
hooks.rs; the report loaded mods, so a mod-free fork retest would
confirm).

FIXED-BY-MERGE (landed across the two racing lanes): #3514 (← #3567),
#3515 (← #3535), #3528 (← #3543; visual retest welcome).

DEFERRED-WITH-MAP: #3505 (WHEA-Logger PC Setup check — implemented by
upstream PR #3512, full port plan queued above).

IN-DIAGNOSIS (root-cause notes recorded, missing data named):
#3554 (55-min 0xC0000374, no faulting module in crashes.log — needs a
WER record + the queued Frame Warp/FG/driver A/Bs), #3552 (residual
graphics_no_depth PSO stall survives upstream v0.7.6's own fixes;
needs the two-pass PSO-key retest; BSOD 0x9F is driver-power class),
#3534 (deterministic +0x4da6315 archive assert — #551's valid-stream
subclass, no dstorage precursor in 64 lines before either break; needs
an all-FG-off session log), #3530 (0x887A0006 send-ahead device hang;
audio dropout is the symptom — the #416 audio class is already fixed
here; needs DRED), #3509 (3/3 device-hung at the same scene, 2x FG on
Ampere, user shader-replace packs — DRED now user-enablable on the
fork), #3489 (6/6 nvwgf2umx+0xa43ab2 near-null read on sl.dlss_g, 8 GB
laptop, FG-off stable — fork carries the class guidance + FG
hardening), #3387 (reserved-never-committed read in nvwgf2umx on the
MFG-unlocked 4x path + the #485-class assert half), #3551 (v0.7.5→7.6
hitch regression; the two runs are not comparable per upstream
comments; #3521's latent latch fixed here regardless), #3519 (stale
v0.6.x cache amplification + residual Copies/Geometry growth; the
"Streamed leak" claim refuted), #3545 (DWM occlusion present stall;
LARP_BORDERLESS_COMPOSED=1 already on the fork as the workaround),
#3269 (NR-disable teardown hang vs LOD flicker — two symptoms, needs
DRED + stationary-camera sample), #3256 (9 crashes at 9 sites —
memory-corruption/race class; b3fd722/19c68e6 named as the closest
unabsorbed delta grafts), #3166 (best-evidenced cluster crash: host
call leaves null, 13 title workers write through +0x10 during SRL
prestream — needs symbolication of the vodka.exe+0x5c405 thunk).

Full evidence (bodies, comments, downloaded logs and extracted
offsets) is cached under `/home/z/my-project/upstream-work/diffs/`
(issueNNNN_*.json/.md/.log/.zip) for the next lanes; the review
briefing that produced these verdicts is
`/home/z/my-project/upstream-work/REVIEW_CONTEXT.md`.
