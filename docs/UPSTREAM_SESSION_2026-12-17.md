# Upstream Session — 2026-12-17 (Session 21, PR & issue lane)

Protocol: upstream PR & issue triage/fix/merge per the integration brief.
Upstream: skuza-oss/vodka (no new upstream commits after the 2026-12-16T17:45Z
PR wave). Base: dab02fa; this session rebases onto the parallel lanes'
head e0cc98b (sessions 19/20/I — see the race resolution below).

## Environment (rebuilt from a full recycle)

The sandbox was recycled: the fork clone, cargo/rustup and the mingw
sysroot were gone. Rebuilt — this time everything persists under
/home/z/my-project: rustup 1.98.1 + x86_64-pc-windows-gnu std at
/home/z/my-project/rust, the mingw-w64 12.0.0-5 headers at
/home/z/my-project/mingw/debs (1,525 headers; /usr is not writable after
this recycle, so win-check runs with CPATH pointing there), launcher
npm ci (node 24) + a real `npm run build` dist. The gate recipe:
win-check.sh with CPATH + the posix CC/CXX from the repo's own script.

## The race and its resolution (read this before counting anything)

This lane ran the newest-PRs-first directive in parallel with the lane
that recorded itself as sessions 19/20/I. Both lanes merged overlapping
sets of the 2026-12-16 15:00-17:50 vodka PR wave. The rebase onto
e0cc98b resolved it:

- **8 of this session's merges were duplicates of their landings and
  were dropped at rebase** (git-verified, substance checked by marker
  on origin before each drop): #3547, #3548, #3567, #3555, #3556,
  #3543, #3565, #3540 — their SHAs stand: 5227824, 543caf8, 13b102c,
  f881abc, 498ae1d, 4fd24c5+ebed982, f0d497b, d7557ea (theirs is the
  more complete #3540: it includes the frame-level zero-width test this
  lane had dropped).
- **5 merges are unique to this session** (below).
- The **#3028 five-call-site test repair** (apps/larp unit tests could
  not compile under --tests on any target — the session-16B-documented
  blind spot) was re-landed independently by BOTH lanes; the parallel
  lane's ae23e8d stands, this lane's duplicate was dropped at rebase.
- **#3542 correction**: this lane had triaged it EXCLUDED-AMD on the
  FSR framing; the parallel lane landed it vendor-neutrally (e52ae67 —
  fall back to the title's presents when the frame pacer cannot
  start). The original verdict is corrected in the triage doc.
- Session 16B's OTHER seven lost commits are still un-recovered
  (content markers verified absent on origin): preload card ceiling,
  warm-manifest knob audit, frame_report.py, launcher safe start,
  launcher clippy baseline, DSP denormal flush, launcher crash-dump
  activation. The recovery plan is preserved (with a header saying
  exactly that) in docs/OPTIMIZATION_SESSION_2026-12-16B.md — the
  optimization lane's queue.

## Phase 2 — PRs merged here (5 unique)

| PR | Landing | Mode | Kept / dropped / adapted |
|---|---|---|---|
| #3521 stream-pool budget down past target | 84aacf9 | port | whole; fork base identical; AMD reporters, vendor-neutral policy |
| #3535 launcher PostCSS isolation | c8a4e3f | port | new vite.config.ts; closes vodka #3515 |
| #3449 car windows squares fix | 9784ef0 | port | both upstream commits onto byte-identical by_hash blobs; ALPHA patches 15->24 |
| #3493 zero-byte startup files | a081940 | adapt | pcsetup+backend-text+13 locales+test loop; #3314 CI prereqs + linux/tests dropped |
| #3495 HDR10 fallback reasons in F10 | 99f23cc | port | hdr.rs whole + .gitattributes eol=lf; TEMP-fixture hunks dropped |

Plus two session-owned corrections (not PR-counted):
- **be61cc6** — aligns the 12 locale values of #3565 to the PR's
  verbatim translated strings (the parallel lane's adapted landing
  f0d497b stood first; this is a wording alignment, not a merge).
- **3a4f607** — MSRV declaration corrected 1.88 -> 1.89: apps/larp/
  build.rs's std::fs::File::lock (stable 1.89) predates this session,
  so the declared 1.88 was unbuildable and clippy 1.98's
  incompatible_msrv failed -D warnings.

Every merge passed: manual diff review, the excluded-token gate on all
added lines (one hit: `0x110-0x138` hex-address comment in #3449 —
documented false positive on the x11 token), and the validation battery
below.

### Skipped / not merged (with reasons; port plans in the triage doc)

- Queued with concrete port plans, in priority order: #3533
  (XMemVirtualAlloc own-memory give-back), #3402 (frame_batch_take SEH
  guard for the empty context pool), #3569 (NR retry under VRAM
  pressure), #3512 (WHEA-Logger PC Setup + crash hints — fixes the
  #3505/#3414 ask), #3445 (DXC-change DXIL rebuild stamp; needs both
  split digests recomputed), #3461 (watch.rs watchable_pages core),
  #3492/#3438 (crash-note surfacing). #3546 is no longer queued — the
  parallel lane landed it (06645fd).
- #3539 ALREADY-CARRIED; #3560 BLOCKED (depends on the unported Perf
  Advisor f71bf6b/0f331e0; FSR/XeSS arms excluded regardless); #3568
  deferred to a dedicated per-key RU locale session (16% key overlap).

## Phase 3 — issues dispositioned (25)

See docs/UPSTREAM_TRIAGE_2026-12-17.md for the per-item evidence
(platform spec lines, log offsets, fix mappings). Summary: 5
EXCLUDED-AMD/LINUX/XESS (reporter's own hardware), 2 NOT-A-CODE-BUG,
1 ALREADY-FIXED (#485-class), 3 FIXED-BY-MERGE (← #3567/#3535/#3543,
landed across the two lanes), 1 DEFERRED-WITH-MAP (#3505 → #3512), 13
IN-DIAGNOSIS with named missing data and the downloaded logs cached
under /home/z/my-project/upstream-work/diffs/. No issue was closed to
hit a number; every verdict carries its evidence line.

## Validation

Pre-race gates on this session's own tree: workspace win-target
`--tests` check green (18.66s); launcher crate `--tests` check green
after building the real dist; host larp-formats suite 104/104 (incl.
the new XMA assertion); `tsc --noEmit` clean; launcher `node --test`
87/87; `npm run build` (tsc+vite) regenerates dist green; scoped
clippy `-D warnings --tests` green on larp-formats and larp-shader.

Clippy position, stated precisely: the full-crate `--tests -D warnings`
pass on larp-gpu/apps/larp and the launcher surfaces a PRE-EXISTING
legacy baseline (49 + 13 sites) accumulated on origin/main since the
last full pass (the launcher's are the very lints the lost session-16B
commit 1214a30 had cleared). An added-line ownership check proves none
of the flagged sites are in this session's code. The baseline is
catalogued for the next lane (upstream-work/final_{workspace,launcher}.log).

Post-rebase combined-tree gates: re-run before pushing (win-target
--tests, launcher check, node suites) — results in the pushed state;
Windows CI runs the full battery on the pushed head.

## Running totals

PRs: 55 (prior) + 12 (the parallel lane's vodka PR set, reconciled
into this table by session 21) + 5 (this session) = **72 / 200**.
Issues dispositioned: 305 + 5 (parallel lane's deep verdicts: #3464,
#989 fixed-by-graft; #2486/#2699/#3038 already-covered) + 25 (this
session) = **335 / 100**. The parallel lane's W1-W4 / larp #1955-
/#6861/#6869/#6889 grafts are harvest-class and not counted toward
200 (their PROVENANCE session-20 row records them).

## Backlog for the next session (this lane)

1. The queued grafts above, in the stated order (port plans in the
   triage doc; diffs cached under /home/z/my-project/upstream-work/diffs/).
2. DRED-based retests on the fork build for the in-diagnosis crash
   cluster (#3554/#3552/#3534/#3530/#3509/#3489/#3387).
3. #3568 RU overlay locale session (~164 fork menu strings).
4. The wider new pool: 325 needs-read eligible issues, ~327
   title-classified PRs.
5. Optimization lane: re-land session 16B's lost seven from
   docs/OPTIMIZATION_SESSION_2026-12-16B.md; clear the pre-existing
   clippy baseline catalogued above.
6. Coordination: pull origin immediately before merging and record the
   claimed-PR set in the triage doc BEFORE starting work — this race
   cost both lanes eight duplicated merges.
