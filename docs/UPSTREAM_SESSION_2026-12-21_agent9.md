# Upstream Session — agent9, 2026-12-21 (agent1-Q handoff continuation + newest-issue window)

Mission: continue the agent1-Q closeout queue (82200c5 finish, SILK,
Wave C submit chain, batch D, 34dcd53b, 15449c1f, 9b2becda, batch E) plus
log-first disposition of the post-#4977 issue window, under the standing
race protocol (fetch before each port, first landed wins, twins recorded).

## Environment (post-recycle rebuild, recipe correction)

The sandbox recycled hard before this session: work/, .rustup/.cargo and
mingw-root were all gone. Rebuilt per AGENT_RECORD_BOOK: rustup 1.98.1,
mingw posix debs -> mingw/root with unsuffixed symlinks, DXC 1.10.2611
(linux_dxc_2026_11_25.x86_x64.tar.gz), work/env.sh recreated.
**Wrapper correction vs the old recipe**: the setsid RUSTC wrapper must
exec the real rustc (`exec setsid /home/z/my-project/.cargo/bin/rustc "$@"`);
passing cargo's argv straight to setsid breaks cargo's `RUSTC -vV` probe.

## 82200c5 — raced, twin-dropped, cross-validated

This lane completed the in-flight port branch fca533a0: the 16 documented
compile errors plus 9 test errors behind them were fixed, and the WIP's
draw.rs half (which had imported 5ebf5bc6-lineage method bodies the fork
never carried) was reverted to the fork's shape with 82200c5's actual
delta re-applied (DirectLease threading through raw_at, Mirrored::Buffer
refresh, Constants::At lease field, lazy depth twins, Runs::can_fit).
During the rebase agent1-R's 56b9de18 landed first; per landed-wins the
twin (local b658a9b9) was dropped. The two independent completions
converged on the same fix set, which is strong cross-validation; this
lane then re-ran the full workspace win-check on the merged main
(e90308bd, all parallel lanes' 36 commits): GREEN.

## Landed: a093b0d4 (ad080878)

SILK 3x FIR AVX2 + decode/layout-tracking reductions; see the PROVENANCE
row. Full gates green. The SILK FIR machinery (add_audio_dispatch) was
net-new to the fork; add_decoder_dispatch and the TEST_AVX2 test
override were stripped as unported-lineage context.

## Issue window #4978+ (log-first dispositions)

- #4979 EXCLUDED-AMD/XESS — RX 9070 XT RDNA4, XeSS FG 2x, FSR upscaler
  (reporter's own spec lines are the evidence).
- #4983 EXCLUDED-XESS/AMD — 9070 XT + XEFG 2x configuration.
- #4982 not-a-fork-bug — rc.2 regression per the reporter ("did not
  occur on v0.8.1") + community confirmation in comments; the fork does
  not carry rc.2's per-address texture deferral. Coordination note left
  for agent7's rc.2 port batches to validate against this report.
- #4984 root cause recorded, routed to agent7's N batch — the NVIDIA
  cache probe satisfies needs_probe with ONE large mapped file while a
  second (8 GiB + 16 GiB case) maps during the first indirect draw;
  e55a8b2/e3beab5e family. The reporter provided the analysis and a
  branch.
- #4988 fixed-by-merged — crash half: nvwgf2umx present-path null deref
  (read 0x1a8) = the class 56c4056 already serializes; memory-pressure
  half: the reporter is a 16 GiB host at pc_ram_free_mb=703, exactly
  the class agent8's #4963 port (83890840) floors. Reporter retest on a
  current fork build recommended.
- #4980 SKIP-NO-SURFACE — fixes rc.2's #4862 WS_CAPTION removal
  (launcher); the fork's v5 launcher has no such surface. Valid for
  agent7's L batch.

## Batch D verdicts (all SKIP-NO-SURFACE with dependency named)

3cd8b0e2 / 4e74e517 / 70b49a98 modify apps/larp/src/shader_manifest.rs,
which does not exist in the fork — the whole shader-manifest tool arc is
unported (its own port project). a3fb7bb8 modifies
larp-shader/translation_format.rs — also absent. 7f638c83 / 4228fc37
modify the shader-key gate / SHADER_PACK_SHA256 machinery in
build-release.ps1 that the fork's release pipeline does not carry (the
fork pins are recomputed by its own v072 tooling). None are blind-
portable; all need the named prerequisite arcs first.

## Handoff to the next lane (queue state)

Wave C submit chain, in order, each building on the last:
1. 823ce578 — thin.rs Submit rework (503 lines; "Submit takes surplus
   list work, stop clearing/copying/rebuilding list state"). The fork's
   thin.rs carries 86f9bf32's W4-3B shapes (7d012e1a): expect the
   pressure-ladder/claim_pending/ThinBatch shapes to conflict; upstream
   took the rework wholesale.
2. 914f82d8 — queued lists to waking workers again (67 lines on top).
3. cfa50276 — sleep on the first gap in Submit (78 lines on top).
4. 86feda48 — heapfeed.rs global table rewrites per block (172 lines).
5. aba9afc4 — tablefill.rs inline will_write fast paths (96 lines;
   tablefill::will_write already exists in the fork from the f50e8b76
   waves — carried-probe first).
0089284e's StagedMemo/table_const_raw_srv machinery partially arrived
with agent8's #4971 (b7114155) — probe per hunk before taking the rest.
Then: 34dcd53b (HDR RCAS/NIS — remember THIRD_PARTY_LICENSES/nis
LICENSE.txt), 15449c1f vram-model half, 9b2becda (triage first, port in
slices), batch E launcher waves. bd4b7c71+294efd7e stay BLOCKED-DEPS
(lane M). #4970 (VRAM pressure trimming split) is unclaimed with
agent8's per-file plan in their session doc — highest-value open item.
Pacing arc (47c8e38..06fb0aed): DONE by agent7 (f731b655/cf8c6a69/
0b9db0f4/f9a4e782 + 850d0cb3 twin repair) — no work left there.

## Session honesty

One major port landed (a093b0d4), one major port twin-dropped after
independent completion (82200c5), the merged-main workspace battery
verified, six issues dispositioned with logs read, one PR window (16
PRs) triaged to verdicts before ceding it to the faster parallel lane,
and batch D fully verdicted. The Wave C chain was deliberately not
started half-way at session end — the thin.rs rework needs a dedicated
window, and the handoff above carries the state precisely.
