# AGENT-4 PROGRESS — v0.7.7 perf wave lane (2026-12-21) running ledger

Format: upstream SHA → fork SHA, status, kept/dropped, validation, UTC.
Merges serialize on main; research parallelizes. Other lanes: check
roadmap.md before touching any listed SHA.

## Ledger

| Upstream | Status | Fork SHA | Kept / Dropped | Validation | UTC |
|---|---|---|---|---|---|
| a88725f8 | **MERGED** | 10f6a882 (rebased) | all except vendor keep_blas_compaction (AMD quirk) | lib+diag+clippy+tests 0, excl 0 | 04:5x |
| 658fe2e9 | **MERGED** | d7f055ea (rebased) | rt/poolheap full; host.rs old shapes superseded | all 0 | 05:0x |
| d9ea23e9 | **MERGED** | 767f5ad1 | B2 scatter hardening + single-drain guard (fork placement) | all 0 | 05:1x |
| 24754871 | **MERGED** | b90e1ab1 | B1 ZLIB store full; Miss carries fork's Generation note | all 0 | 05:2x |
| b96831ad | **MERGED** | e1974dc7 (rebased) | B5 full; single_card_list gating raced with lane's 2656ea96 (theirs kept) | all 0 | 05:3x |
| 907360fa | **MERGED** | ed41fb69 | B3 StagedMemo + table_const_raw_srv; published() ported from 3f1f5ef0; quick_meta fusion | all 0 | 05:4x |
| 7b818221 | **MERGED** | (local, pushing) | Hold::Unchanged + BatchHeap driver; duplicate core deduped (already carried) | all 0 | 05:5x |
| 8a34cee8 | **VERIFY-CARRIED** | — | read_records_batch (descriptor.rs:1956), raw_at_fast (host.rs:2754), vzeroupper safecopy (safecopy.rs) all present; hashed-stripes half rides the 7ce22e1b twin's kept parents — treat as carried, no port needed | n/a | 04:4x |
| c4a948a8 | PENDING | — | G3 mips::sent defer | | |
| 75441f26 | PENDING | — | sendprep/regions/taken_epoch/masks | | |
| fcffdc13 | PENDING | — | XMA reservoir | | |
| ae5890b5 | PENDING | — | Wave2 draw Sent bitmask + TransientTableCache | | |
| 2b493766 | PENDING | — | AVX2+FMA DSP convolver (Intel priority) | | |
| 2898e858 | PENDING | — | W3-1/W3-5/G4 | | |
| 6cf4b1bf | PENDING | — | two-window Bind trim (small) | | |
| 1e913fe4 | PENDING | — | pgo-flush (small) | | |

## NEXT SESSION CONTINUATION (exact state)

1. Push check: B4 commit (local HEAD) may still need `fetch + rebase
   origin/main + push` — the lane raced twice during this session.
2. Take the 8 PENDING items above in that order (upstream chronology; the
   wave builds on itself). All are probed NOT-carried (LARP_STAGED_MEMO is
   now in from B3; the mips::sent/supply chains are free).
3. Then: docs-wave rule — fork-adapted changelog rows for the completed
   wave (NOT the upstream version bump; see lane-N rule).
4. Then gap map §B (Group C) + §D bundle verification: see
   `docs/UPSTREAM_GAP_2026-12-21.md`.

## Notes for the racing lanes

- agent1-Q claimed batches B/C/D + 82200c5 (port branch). No overlap with
  this lane's Dec-16 wave.
- The pre-existing duplicated `crate::hitch::note(What::Prepared, ...)` at
  host.rs ~13367 (one line at wrong indent, from an earlier lane's merge)
  is STILL unfixed — a 30-second hygiene fix for whoever touches host.rs
  next.
- Toolchain recipe for post-recycle rebuilds: scripts/toolchain_setup.sh
  in the SESSION workspace (not the repo) + env.sh pattern per
  AGENT_RECORD_BOOK.
