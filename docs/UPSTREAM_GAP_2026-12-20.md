# Upstream Gap Map — 2026-12-20 (session agent1-P, all-days continuation)

Scope: skuza-oss/vodka commits landed 2026-12-17 → 2026-12-19 (v0.7.7 era →
v0.8.1). Fork: heicfast/devil @ `d037c8e6`. Method: `git cherry` patch-id +
full-text cross-reference of every fork commit message, PROVENANCE.md, the
agent record books and `todo/agent/*` ledgers, then manual verification of
every ambiguous verdict (script: `scripts/gapmap.py`, raw table:
`gapmap.tsv` in the session workspace; keyword hits alone were NOT trusted —
e.g. `d6d5bbf9` appears in fork commit *messages* only because its abort was
documented there).

## Totals (154 upstream commits in window)

| Verdict | Count | Meaning |
|---|---|---|
| PORTED | ~45 | landed on fork main (incl. adapted/split grafts) |
| ALREADY-CARRIED | 9 | fork independently carries the same mechanism |
| QUEUE | ~30 | classified in an agent roadmap, port not yet landed |
| DEFERRED | 7 | blocked on a named prerequisite (documented) |
| BLOCKED | 2 | depends on excluded or unported machinery |
| EXCLUDED | 19 | AMD/Linux/XeSS/BSD/chore per hard scope |
| TWIN/NET-ZERO | 7 | merge twins & reverted pairs (agent2 §2) |
| SKIPPED | 15 | release chores, forks own versioning |

Day split (committer dates): Dec-17: 42 · Dec-18: 92 · Dec-19: 20.

## The actionable continuation queues (verified against ledger notes)

### P0 — Reflex arc (day-1/day-2; unblocks the largest chain)
1. `d6d5bbf9` — Streamline Reflex marker alignment, markers_opt default off,
   per-kind flip-clock rebase. **NOT ported** (prior session's cherry-pick
   aborted on 7+9+3+1+1+1 conflicts; full marker-API map in
   `todo/agent/assigned-1.md` §session-O). reflex.rs is now aligned (431d21fb),
   so the intended shape is: Frames{paced/presenting/present_marked/present_done}
   five-stage presentation replacing the fork's PHASE-bitmask API.
2. Reflex CPU-bound series (agent2 Wave B, all deferred on #1 + 12b43975 ✅):
   `b19a8878` → `7186ecb3` → `3a56f63f` → `6dfbe0a3` → `fd6dff4a` →
   `e81d5d4` → `1d39bf6` (7 commits, upstream order).
3. `2f8e90c2` — slReflexSleep on native DLSS-G (needs #1's marker machinery).

### P1 — wave4b / W4-1B pair (day-1, agent1's own queue)
4. `bd4b7c71` + `294efd7e` **paired** (StagedMemo/StagedScope machinery +
   its test rows; both carry monster host.rs conflicts — dedicated session,
   port together, the dropped CI-red test rows return with them).
5. `fcdd0d9e` (stage::quick_meta wiring) → `8bd566ea` (W4-2B) → `86f9bf32`
   (W4-3B) → `ab4dbab6` (W4-6B).

### P2 — crash/diag (agent2 continuation queue)
6. DRED trio: `166e0677` (collect once on device removal + FG fence loss) →
   `03bb7da0` (concurrent failures don't cut off logging) → `28398694`
   (removal reason last for launcher diagnostics).
7. `82200c5` directslab VRAM (large; + a88725f divergence map in record book).
8. `a093b0d4` SILK 3x FIR (merge twin `6be7fb58` collapsed).

### P3 — agent3 continuation
9. `b79e623f` counter splits WITHOUT the prebuilt_tests mod (the 628-line
   a88725f machinery we don't carry).
10. `d3491718` warm-startup pipeline workers (after wave4b settles — builds
    on agent1's Pending shapes).
11. Launcher trio `b6eba2c4`/`1b586687`/`94ca6b8c` — semantic port vs our
    v5-divergent layout.

### P4 — Wave C perf chain remainder (after f50e8b76 waves 1–2.5)
12. `823ce578`/`914f82d8`/`cfa50276` (Submit list economics),
    `86feda48` (table rewrites per block), `aba9afc4` (inline will_write),
    `0089284e` (descriptor batch reads), `d0456a4f` (22-hunk sendprep
    divergence — revisit after Wave C), `61a735b9` (after f50e8b76).
    M2b/M6 stay behind unported `5ebf5bc6` (channel lanes' Dec-16 queue).

### P5 — batches B–E (day-1)
13. Batch B Tequila: `613d1d92`, `8df4d246`, `136d72fe`, `dd7dc806`.
14. Batch C: `e4c14452`, `34dcd53b`, `15449c1f` (vram-model half mapped),
    `599d6c41`, `27b881a4`.
15. Batch D manifest/build: `3cd8b0e2`, `4e74e517`, `a3fb7bb8`, `70b49a98`,
    `7f638c83`, `4228fc37`.
16. Batch E launcher UI wave (13-locale surface, large).

### Parked behind external prerequisites
17. Overlay-v2 chain: `fff9d818` branch is 90% spliced; blocked on
    `75aada96` (Dec-16, channel lanes' queue) + `8792e784` default_scale.
    FG-readiness cluster (`c558d3d9`/`b4e1bf85`/`e58ef5a5`) sequenced behind
    it. XeSS hunks in `6c9ab454` excluded; DLSS-G analogue only if the same
    stale-observation hole exists here.

## Verified non-actions (do not re-port)
- Merge twins collapsed by agent2 §2: `3dc3ecb1`, `7ce22e1b`, `43f37dc1`,
  `6be7fb58`, `2f5b0885`+`66c336a`+`eb0b597` (net zero).
- `7fc1ea06` — true duplicate of OUR `4fd24c5d` (landed first).
- `f202b48e`/`e3ff0e09`/`c1df27c6`/`2ac33ca8` — already-carried equivalents.
- `8f400a64` — BLOCKED on `5ebf5bc6` bundle_slots (Dec-16 queue).
- Release chores (`da4549a7`, `1453762b`, `65262d39`, `1dae0e0`, `15f05d0`,
  `b97bb4d`, `f1bada4`, `b51f689a`) — fork versions its own releases.
- Excluded: `6c804306` (AMD shaders), `1d967d6`+`2fb41e8` (Linux health/
  bus), `acfd47a`+`9010af4` (Wine recording policy) per hard scope.

## Fork cut point / sync point
- Fork main carries upstream through the v0.7.7 wave (Dec-16 era) plus
  adapted grafts; the 3-day window above was never merged wholesale.
- Last upstream tags in window: v0.8.0-rc.1 → v0.8.1 (fork stays on its own
  version line; release chores skipped, changelogs mined for content only).
