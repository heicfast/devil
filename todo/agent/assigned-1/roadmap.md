# AGENT-1 ROADMAP — session P (all-days continuation, 2026-12-20)

Owner: agent1, session P (post-O continuation; this lane owns the day-1 slice
plus all-days continuation). Status: live — see `progress.md` (running
ledger) and `todo/agent/assigned-1.md` (prior sessions' hand-offs).
Priority order: crash/stability → NVIDIA/Intel features → VRAM/RAM → shader
fidelity → launcher/UX → perf.

Day split (upstream committer dates): Day1 Dec-17: 42 · Day2 Dec-18: 92 ·
Day3 Dec-19: 20. Full per-commit verdicts:
`docs/UPSTREAM_GAP_2026-12-20.md` (built by `scripts/gapmap.py` against
fork commit messages, PROVENANCE and all agent ledgers).

## Backlog table (tags: status / class)

### Day 1 (Dec-17 CET)
| Upstream | Tag | Subject (short) |
|---|---|---|
| `d6d5bbf9` | **P0-CLAIM (this session)** | Reflex marker alignment, markers_opt off, flip-clock rebase |
| `12b43975` | DONE 5b3b296d | SlSleep::Auto |
| `0e53bc9` | DONE 431d21fb+10ca4f9 | fence-safety split (5/5 files landed) |
| `b9378de9` | DONE (already-carried) | Reflex serialization + DS empty-queue skip |
| `8af762a1` | DONE 95adbec7 | W4-6A hot_flags_cache |
| `ed4d78be` | DONE d51a5a57 | W4-1A seqlock quick_meta |
| `bd4b7c71` | P1-QUEUE | W4-1B CompactTransientTableCache/StagedMemo (paired with 294efd7e) |
| `294efd7e` | P1-QUEUE | W2-2C single-flush CopyBatch (paired; monster conflicts) |
| `fcdd0d9e` | P1-QUEUE | W4 quick_meta wire into draw.rs |
| `86f9bf32` | P1-QUEUE | W4-3B decoupled boost_cap |
| `8bd566ea` | P1-QUEUE | W4-2B worker-side parallel Close |
| `ab4dbab6` | P1-QUEUE | W4-6B grouped HostList recording |
| `613d1d92` | P2-QUEUE-BatchB | Tequila Format 26 protected_bytes |
| `8df4d246` | P2-QUEUE-BatchB | Tequila two-phase slotfree/linger |
| `136d72fe` | P2-QUEUE-BatchB | Tequila PLACED_TEXTURES unmap eviction |
| `dd7dc806` | P2-QUEUE-BatchB | batch placed eviction + stage SEQ invalidation |
| `e4c14452` | P3-QUEUE-BatchC | 120 FPS cap + PS5 Pro preset |
| `34dcd53b` | P3-QUEUE-BatchC | HDR RCAS/CAS ceiling + NIS sharpening |
| `15449c1f` | P3-QUEUE-BatchC | VRAM estimator + RTX 40 native 2x (vram.rs half mapped) |
| `599d6c41` | P3-QUEUE-BatchC | 12-shader shortlist (DXIL gate needed) |
| `27b881a4` | P3-QUEUE-BatchC | heap scatter/fullest-first opt-in |
| `3cd8b0e2` | P4-QUEUE-BatchD | manifest two-pass determinism |
| `4e74e517` | P4-QUEUE-BatchD | manifest jobs-1 pass 2 |
| `a3fb7bb8` | P4-QUEUE-BatchD | Cargo.lock closure hashing |
| `70b49a98` | P4-QUEUE-BatchD | skip warmed pipelines + DXIL dedupe |
| `7f638c83` | P4-QUEUE-BatchD | fail-closed shader-key gate |
| `4228fc37` | P4-QUEUE-BatchD | SHADER_PACK_SHA256 enforcement |
| `29b0d8ca`+`bfece5d8`+`8e4c8dda`+`adf04119`+`bea06dc3`+`5a8270a1`+`670612c6`+`cf79bf35`+`6919f8fc` | P5-QUEUE-BatchE | launcher UI wave (merge into 1-2 ports) |
| `bc67404c` | P5-QUEUE-BatchE | orthogonal Play tab (13 locales, large) |
| `d5cc6bdd` | P5-QUEUE-BatchE | BOM resilience + mirror tags |
| `9b2becda` | P3-QUEUE-BatchC | Hotz DXR/NVAPI repair (NVAPI=eligible) |
| `59ffdd61`+`3bb061a7` | P3-QUEUE-BatchC | VODKA_EVIDENCE telemetry |
| `6a4f304a`/`332055f0`/`0a7ec03a`/`72f9772a`/`f1bada4`/`6867063f`/`e7692f71`/`1784923b` | EXCLUDED-CHORE | version bumps/manifests (fork versions own) |
| `212e3ae7` | UNCLAIMED-REVIEW | GTAHub mirror redirect (#2490) — check vs our c00f5ed mirror work |

### Day 2 (Dec-18 CET) — remainder after agent2's 11 + prior lanes
| Upstream | Tag | Subject (short) |
|---|---|---|
| `b19a8878` | **P0-CHAIN** | skip Reflex sleep while CPU-bound |
| `7186ecb3` | P0-CHAIN | trust only confirmed GPU idle time |
| `3a56f63f` | P0-CHAIN | CPU-bound verdict from driver GPU times |
| `6dfbe0a3` | P0-CHAIN | tie verdict to one mode generation |
| `fd6dff4a` | P0-CHAIN | tune thresholds from telemetry |
| `e81d5d4` | P0-CHAIN | pause low latency mode while CPU-limited |
| `1d39bf6` | P0-CHAIN | 88/96% resume hysteresis |
| `2f8e90c2` | P0-CHAIN-TAIL | slReflexSleep native DLSS-G |
| `166e0677` | P2-QUEUE | DRED collect once |
| `03bb7da0` | P2-QUEUE | concurrent failures vs DRED logging |
| `28398694` | P2-QUEUE | removal reason last |
| `82200c5` | P2-QUEUE | directslab VRAM packing |
| `a093b0d4` | P2-QUEUE | SILK 3x FIR (twin 6be7fb58 collapsed) |
| `823ce578`/`914f82d8`/`cfa50276` | P4-QUEUE | Submit list economics chain |
| `86feda48` | P4-QUEUE | global table rewrites per block |
| `aba9afc4` | P4-QUEUE | inline will_write |
| `0089284e` | P4-QUEUE | descriptor batch reads |
| `d0456a4f` | P4-REVISIT | sendprep (after Wave C) |
| `61a735b9` | P4-QUEUE | clear indirect pins (after f50e8b76) |
| `6405195e` | P3-QUEUE | SHADER_PACK_SHA256 for 13 shaders (rides d6710c42 — VERIFY) |
| `fe17e006`/`781a3c44` | DONE 3f1fd375/99a7ff86 | overlay crate + manifest |
| `47fa12ac` | PARKED (branch fff9d818) | overlay redraw (75aada96 dep) |
| `b2741024`/`fb5447f3`/`c2095d47`/`678d3eda`/`e3ab17b5`/`c9935a4c`/`6ef33e42`/`70ea88aa` | QUEUE-overlay | F9 v3 chain (parked with 47fa12ac) |
| `c558d3d9`/`b4e1bf85`/`e58ef5a5`/`6c9ab454` | QUEUE-FG-readiness | behind overlay; XeSS halves excluded |
| `9d732b4`/`65c272d`/`e4cf540`/`8824de0`/`0ed001f`/`f0f9529`/`a2442c8`/`6a1802`/`d6710c4`/`3377e4e`/`7971c01`/`a39824e` | DONE (agent2 batch) | day-2 Wave A/D ports |
| `f50e8b76` waves | DONE f998771f/088d81ef/32f88126 | Lists rework 1-2.5 (M2b/M6/M4b/M7 remainder mapped) |
| `f226c2b9`/`ffcd228f`/`dc3bdc3d`/`f202b48e`/`e3ff0e09`/`c1df27c6`/`2ac33ca8` | DONE/ALREADY | bulk-mode + equivalents |
| `6c804306` | EXCLUDED-AMD | AMD shader pass |
| `1d967d6`+`2fb41e8` | EXCLUDED-LINUX | Linux health/PCIe bus |
| `acfd47a`+`9010af4` | EXCLUDED-LINUX | Wine recording policy + RTAS under Wine |
| `2f5b088`+`66c336a`+`eb0b597` | NET-ZERO | WaitOnAddress family |
| `3dc3ecb1`/`7ce22e1b`/`43f37dc1`/`6be7fb58` | TWIN | merge twins (content via kept parents) |
| `5be1e92b`/`f1540324`/`a093b0d4` | P2/P4-QUEUE | heap snapshots / piece spans / SILK |
| `2f8e90c2` | see P0-CHAIN-TAIL | |
| `820c502` | P2-QUEUE | offline pipeline worker recovery (#576 family) |
| `25d7d2c4`/`441e627`/`656819d`/`892df53`/`8059e78`/`7e8bece`/`678d3ed`... | MIXED-LAUNCHER | v5-layout work — semantic ports only where our launcher carries the surface |
| `b58628c`/`c2349cc`/`15dd2e9`/`47fa12a` | MIXED-LAUNCHER | QA/preset waves |
| `b97bb4d`/`1dae0e0`/`15f05d0`/`a9e04702` | CHORE / P4-QUEUE | version bumps / PGO+manifest autodiscovery |

### Day 3 (Dec-19 CET)
| Upstream | Tag | Subject (short) |
|---|---|---|
| `c21b51c3`...`b8671759` (9) | DONE (agent3) | streaming/pager/trace/layout/reserve/frame-cap/scratch |
| `b79e623f` | P2-QUEUE | RT compaction counter splits (NO prebuilt_tests mod) |
| `d3491718` | P2-QUEUE | warm-startup pipeline workers (after wave4b) |
| `b6eba2c4` | P2-QUEUE | launcher DLL search process-local |
| `1b586687` | P2-QUEUE | launcher ignores mod DLLs |
| `94ca6b8c` | P2-QUEUE | Auto native size with Ultrawide |
| `386f3a4e` | DONE (agent3) | credits |
| `7fc1ea06` | ALREADY-CARRIED | mirror filter weights (our 4fd24c5d first) |
| `da4549a7`/`1453762b`/`65262d3`/`b51f689a` | EXCLUDED-CHORE | releases |

## Session P claims (execution order)

1. **`d6d5bbf9`** — the aborted cherry-pick from session O; marker-API map
   in `todo/agent/assigned-1.md` §session-O. Takes priority over everything.
2. **Reflex CPU-bound series** `b19a8878` → `1d39bf6` (7 commits, upstream order).
3. **`bd4b7c71`+`294efd7e`** paired W4-1B session.
4. wave4b tail: `fcdd0d9e` → `8bd566ea` → `86f9bf32` → `ab4dbab6`.
5. DRED trio + agent3 tail + directslab/SILK.
6. Wave C chain + batches B–E as horizon allows.
7. `2f8e90c2` once marker machinery is in.

Race protocol: fetch origin + grep this roadmap before every port; the
landed commit wins; twin-drops recorded in progress.md with evidence.

## Session Q claims (agent1-Q context, 2026-12-21 — lanes coordinate via this file)

DONE by the P2 context since the last table update (do not re-port):
fcdd0d9e→8922e5b7, 8bd566ea→06cdd32d, 86f9bf32→7d012e1a, d3491718→bfd4156a,
a88725f→10f6a882, 658fe2e-core→d7f055ea, DRED trio→cc5790fd, b79e623f→67d48a46,
launcher DLL pair→b445b356. Unique from session Q: 61a735b9→6a705a4e.
94ca6b8c: SKIP (no surface). 82200c5's prerequisite now LANDED.

**agent1-Q takes, in order**: Batch B Tequila (613d1d92, 8df4d246, 136d72fe,
dd7dc806) → Batch C (e4c14452, 34dcd53b, 15449c1f-vram-half, 27b881a4,
9b2becda, 59ffdd61+3bb061a7, 599d6c41, 6405195e) → Batch D (3cd8b0e2,
4e74e517, a3fb7bb8, 70b49a98, 7f638c83, 4228fc37). P2 keeps ab4dbab6,
82200c5, a093b0d4, Wave C Submit chain, batch E.
