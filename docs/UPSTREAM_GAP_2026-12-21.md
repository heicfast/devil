# Upstream Gap Map — 2026-12-21 (session agent4, all-days continuation)

Scope: every vodka commit since the fork cut (merge-base `0585b408`, VODKA
v0.7.1, 2026-12-14). Method: `git cherry` patch-id + SHA-prefix cross-reference
(7..40 chars, fixing the 8-char-only blind spot of the Dec-20 map that hid all
short-form references) against every fork commit message, CHANGELOG.md, every
`docs/*.md` and `todo/agent/**` ledger, followed by tree-level carried probes
for each actionable. Script: `scripts/gapmap_refresh.py` (upstream-side);
raw table `work/gapmap_2026-12-21.tsv` (session workspace, not in repo).

## Deep ancestry check (the "previous 1000" pass, structural)

Upstream main holds 515 total commits; the fork cut shares 194 of the last
1000 as true ancestors (`git merge-base --is-ancestor` over the full set:
**0 missing pre-cut**). The entire port surface is therefore the 321-commit
post-cut window (Dec-14 → Dec-19, v0.7.1 → v0.8.1), which this map covers
per commit.

## Totals (321 post-cut commits)

| Verdict | Count | Notes |
|---|---|---|
| LANDED on fork main | 91 | port commits referencing the SHA, or CHANGELOG "(vodka …)" rows |
| DOC-VERDICT (excluded/skip) | 47 | twins, net-zero, release chores, Linux/AMD scope, prior explicit verdicts |
| DOC-REF (queued/named in a lane queue) | 113 | includes the whole agent1-P2 remainder queue + Dec-14 launcher verdicts below |
| REVIEW → resolved below | 70 | 61 launcher redesign + 2 release chores + 7 v0.7.8 bundles |

## REVIEW resolution (this session)

- **61 × Dec-14 `launcher-ux-*` wave (i18n merges, shell-os, qa-pages,
  firstrun, saves/logs/diag/system/play/settings pages, brand logos,
  Linux launcher packaging)** → EXCLUDED-LAUNCHER-REDESIGN. Upstream's
  page/rail re-architecture was never adopted; the fork launcher is
  v5-divergent (established verdict: e.g. record-book "v5-layout work —
  semantic ports only where our launcher carries the surface"). File-level
  scan: all 61 touch only `launcher/` + `linux/` (3 commits touch
  `linux/*.sh|yml` → EXCLUDED-LINUX as well). The 13-locale fork surface
  gets its semantic ports via Batch E, not via the redesign.
- **`18b1fcf3` + `60c7070b`** → EXCLUDED-CHORE (v0.7.4 release; fork
  versions its own releases).
- **7 × Dec-17 v0.7.8 release-prep bundles** (`16e2d10a`, `74d9a046`,
  `da49dd64`, `5be17c67`, `25f7ef92`, `07bf934d`, `a9d7e41c`) →
  VERIFY-CARRIED queue: these are upstream squashes of the wave commits the
  fork tracked individually (wave4a/4b, RT, VRAM c1, PR bundles). Assigned-4
  verifies content per bundle after the wave ports land.

## The actionable continuation queue (beyond agent1-P2's live queue)

### A. v0.7.7 perf wave (Dec-16, 16 commits — CLAIMED by assigned-4)
Upstream chronological order; B4/B7 already carried (verified in tree:
`remake_batch`/`RemakeBatch` in descriptor.rs+host.rs, `read_records_batch`
in host.rs):
1. `a88725f8` RT BLAS compaction + ledger + 4 MiB RT slabs (divergence map:
   5-arg `resolved_build_flags`, `retire` tuple, `live()` split, test helpers)
2. `658fe2e9` stale RT retirement #2892 + AliasPool #1532 (AFTER a88725f8)
3. `d9ea23e9` B2 prelude HeapScatter + zero-gap heapfeed
4. `24754871` B1 plain-ZLIB dstorage store (8 GiB cap, free-space floor)
5. `b96831ad` B5 empty state-only thin lists short-circuit
6. `907360fa` B3 8 KiB L1 StagedMemo + table_const_raw_srv cache
7. `7b818221` B4 remake batch — VERIFY carried, record verdict
8. `8a34cee8` B7 safecopy/striped reads — VERIFY carried, record verdict
9. `c4a948a8` G3 mips::sent defer
10. `75441f26` adaptive sendprep splitting + regions::taken_epoch + static/RTAS masks
11. `fcffdc13` XMA 64-bit reservoir + SIMD to_i16
12. `ae5890b5` #3350 Sent bitmask + W2-1 batched stand/read_entry + TransientTableCache
13. `2b493766` AVX2+FMA DSP convolver/FFT + larp-opus RTCD (Intel priority)
14. `2898e858` W3-1 spare_list recycling + W3-5 COM retain + G4 mixed barriers
15. `6cf4b1bf` two-window cold Bind trim (small)
16. `1e913fe4` pgo-flush opt-in feature (small)
Docs-wave rule (lane N): the fork-adapted changelog rows for this wave land
together with the wave (NOT the upstream version bump).

### B. Mixed bundles needing splits (queued by prior lanes, unresolved)
- `0baee1c6` Photo Mode PNG export #1756 (eligible) / RDNA #118 pitch (out)
- `75aada96` per-stick sensitivity #2812 + swapped buttons #1994 (eligible;
  also unblocks the overlay-v2 chain parked on it)
- `8792e784` Series S upscaler default→Quality (record-book unfinished #1)
- `e3882f86` launcher settings profiles #521 (13 locales)
- `cac12de8` adaptive mip-limit scaling #1296
- `e3f08bd3` shader-manifest --check parallel workers
- `b487da39` shader bundle: AMD glass/Wave32 out; #2512/#2810/#2585 case-by-case
- `fca2777`+`66cc429b` TranslatorPolicy + digest tables — NVIDIA-profile-only
  keying; cross-check vs our pin tools (45c7c7b8)
- `41441a0`+`f6426ea6`+`7132b81e` Lane-M claimed VRAM items (unclaimed by
  any landed work; A1/F1/A2/A3 in, AMD tiled alias B2 out per divergence map)
- `f87f5a6` nr.rs: carried retry evolution; missing = Run/session marker,
  DIRECT pause (#3756/#3766 family), 300-frame Recovery, driver_labels

### C. Infrastructure / chores — EXCLUDED verdicts
`c94351c8`, `bd171951`, `f927bdf6` (upstream's own evidence/VIrage/agent
harness — the fork runs its own gates), `af43e433`/`f9fbdc7a` (docs-wave rule
above), `fba7fab2`/`3e27ded2`/`389813d8` (upstream CI/docs), release chores
(`a99e7d95`, `8ae22b02`, `d4885670`, `d2a8e8bd` merge + others per Dec-20 map).

## Fork cut point / sync point
Fork main = upstream v0.7.1 wave (merge-base `0585b408`, Dec-14) + 682 fork
commits (selective ports + own work). Upstream tip `da4549a7` (v0.8.1).
The Dec-20 map (154-commit window) remains authoritative for Day1-3; this
map adds the Dec-14→17 tail the earlier maps did not cover per-commit.
