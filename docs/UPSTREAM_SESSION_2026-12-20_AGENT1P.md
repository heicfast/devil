# Upstream Session — agent1 session P, 2026-12-20 (all-days continuation)

Slice: continuation of the 3-day holiday backlog (Dec-17→19, 154 commits)
with priority on the lanes' documented queues. Gap map:
`docs/UPSTREAM_GAP_2026-12-20.md` (built by `scripts/gapmap.py`; the
fork-side artifacts live under `todo/agent/assigned-1/`).

## Environment (post-recycle rebuild, recipe verified again)

rustup 1.98.1 → `/home/z/my-project/.rustup|.cargo` (survives recycles,
unlike $HOME); mingw posix debs → `/home/z/my-project/mingw/root` +
unsuffixed symlinks (`x86_64-w64-mingw32-gcc` etc. — the `-posix`-only
names fail cargo's linker lookup); DXC 1.10.2611 Linux tarball →
`/home/z/my-project/work/dxc/bin/dxc`; credential store 0600 outside the
repos. Baseline workspace win-gnu check GREEN in 4m58s.

## Merged

### d6d5bbf9 → `a38ad703` (with prerequisites, the session's headline)

The prior session's documented next pick (aborted cherry-pick with a
7+9+3+1+1+1 conflict map). Root cause of the conflicts found during this
port: **d6d5bbf9 builds on b9378de9's 491-line Frames rework of
reflex.rs, which the fork never carried** — session-O's verdict that
b9378de9 was "already carried" verified only that commit's
serialization/PlayStation-stick/F9/DS halves. Porting d6d5bbf9 alone was
never possible; the honest port is the Frames machine + d6d5bbf9's
five-stage + the Limit half of 15449c1f (its GIVEN_LIMIT consumer) +
the SlSleep machinery of 12b43975 in upstream order — which is exactly
upstream@12b43975's reflex.rs, carved of every XeSS surface.

**Regression found and fixed**: 10ca4f95 (the dlssfg-half port, session
O's tail) silently dropped 5b3b296d's 131-line SlSleep machinery from
reflex.rs during the racing-lane rebase reconciliation — its diff
removes the whole block and its commit message never mentions reflex.rs.
The machinery is restored with upstream's limit-aware Auto arm. This
re-unlocks agent2's day-2 Reflex CPU-bound series (b19a8878→1d39bf68),
which the ledger believed was already unblocked but was not.

Mechanics landed (see progress.md for the full kept/dropped table):
Frames activation machine, five-stage markers (pace-point SubmitEnd;
title-DXGI-only PresentStart/End; pacer/catch-up presents carry 0),
markers_opt default-off, per-kind event clocks + LARP_FLIP_REBASE,
LARP_PRESENT_MAX_INFLIGHT, LARP_SL_REFLEX_LIMIT, frame::interval_us,
present_swap_chain_marked wrapper (fork presents under the host's
graphics-queue lock — Legend 278c845 — so the markers bracket the
wrapped call).

Gates: workspace win-gnu check 0, larp-gpu lib check 0 (default +
diagnostics), clippy -D warnings 0, tests build 0 (execution = CI's
windows-2025 check.ps1), exclusion grep 0 functional hits (3
comment-only exclusion notes).

## Queue (next, in order)

1. Reflex CPU-bound series b19a8878 → 7186ecb3 → 3a56f63f → 6dfbe0a3 →
   fd6dff4a → e81d5d4 → 1d39bf6 (now genuinely unblocked; b19a8878's
   reflex.rs delta builds on the Frames/limit machinery landed here).
2. bd4b7c71 + 294efd7e paired session (the deferred test rows return).
3. wave4b tail: fcdd0d9e → 8bd566ea → 86f9bf32 → ab4dbab6.
4. DRED trio + agent3 tail + directslab/SILK + Wave C + batches B–E.

## Exclusions applied this session

All crate::xefg/XeSS-XeLL Reflex arms (reflex_with_xefg,
reserves_latency, status paused text, XeSS test rows); FSR/XeSS
presenting hunks of dlssfg.rs. The effective() reserved/force arm stays
as the pure shape (a second latency-reserving generator can join
without touching callers — our MVFG is the current candidate surface).
