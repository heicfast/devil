# AGENT-2 ASSIGNMENT — Day-2 upstream port (vodka, 2026-12-18 CET wave)

Agent: **agent2** (day-2 slice). Created: 2026-12-20. Status: see WORKLOG.md (live-updated).

## 1. Slice definition (the day boundary contract)

- **Day 1 (agent1)**: upstream commits with committer date in `[2026-12-17 00:00, 2026-12-18 00:00) CET` — 50 commits (`6a4f304` v0.7.7 release … `adf04119`'s parent).
- **Day 2 (agent2, THIS FILE)**: `[2026-12-18 00:00, 2026-12-19 00:00) CET` — **91 commits** (`adf04119` … `3377e4e9`). Content: the v0.7.8-beta.4 → v0.8.0-rc.2 wave (perf overhaul, Reflex CPU-bound series, F9/F10 overlay-v2, launcher v5, VRAM directslab).
- **Day 3 (agent3)**: `[2026-12-19 00:00, …] CET` — 21 commits (`d96453a3` … `da4549a7` v0.8.1). Content: v0.8.0-rc.3 → release.
- **Dec-16 wave** (v0.7.7 dev, 45-commit remainder) = **owned by channel lanes L/M/N** per `docs/UPSTREAM_RECORDBOOK_2026-12-18.md` — NOT the 3-day agents. Lane M's active claims (copy-slab family `f5377c8→f6426ea→41441a0`, `f226c2b`, `d494eb0`, `976bcc1`) must be respected by all day agents.
- Verified: **none of my 91 SHAs appear in PROVENANCE.md / record book / AGENT_RECORD_BOOK** (grep 2026-12-20) — slice is fully unported and unclaimed.

## 2. Merge-twin & net-zero collapses (do not double-port)

Upstream landed branch+merge pairs with identical diffs; one of each pair is ported:

| Keep | Collapse (twin) | Net-zero family (skip whole) |
|---|---|---|
| `f50e8b76` Lists bottleneck rework | `3dc3ecb1` (merge twin) | `2f5b0885` + `66c336ae` + `eb0b597f` (WaitOnAddress fast path + its revert = net zero) |
| `5be1e92b` heap snapshots/RT reads | `7ce22e1b` (merge twin) | |
| `f1540324` piece buffer/spans | `43f37dc1` (merge twin) | |
| `a093b0d4` SILK 3x FIR | `6be7fb58` (merge twin) | |
| `3930fe01` overlay-v2 merge | taken via its branch commits (fe17e006/47fa12ac/15dd2e94) | |

## 3. Classification & waves (84 distinct work items)

Priority per master directive: crash > NVIDIA > memory/VRAM > shader/visual > launcher/UX > perf-verify.

### Wave A — crash/stability (P0, port first)
| Upstream | Class | Note |
|---|---|---|
| `0ed001f0` barrier flush before indirect clamps | GENERAL | crash-class; pairs with `61a735b9` |
| `61a735b9` clear indirect_args_pin/count_pin in tables_done | GENERAL | state-corruption fix |
| `9eaebdc8` split oversized trail/scattering dispatches (#4224) | GENERAL | extends our #2652 DRED-named family |
| `8f400a64` preserve unused descriptor ranges across bundle refills (#4007) | GENERAL | |
| `65c272da` repair incomplete streamed textures on complete 2D read (#4020) | GENERAL | streaming correctness |
| `8824de09` dstorage zlib retry without Windows file cache | GENERAL | #2878-family read failures |
| `f202b48e` subrender isolate lighting viewports + phase 11 list state | SHADER | visual corruption; #3747 parity class |
| `9d732b47` prefer game window when creating swap chain | GENERAL | multi-window crash class |
| `6a180282` guard DXR committed triangle getters on traced hits | GENERAL | RT crash/correctness |
| `d6710c42` triangle-only ray query read guards (replacement shaders) | SHADER | + `6405195e` SHA256 update rides along |
| `e4cf5402` filter reduction bits for comparison samplers/mip bias (#4160) | SHADER | correctness vs our #3698 port |
| `166e0677` + `03bb7da0` DRED collect-once + concurrent-failure logging | GENERAL | our crash-family diagnostics |
| `28398694` device removal reason last (launcher diagnostics) | GENERAL | |

### Wave B — Reflex/FG/NVIDIA (P0-1)
`b19a8878`, `7186ecb3`, `3a56f63f`, `6dfbe0aa`, `fd6dff4a`, `e81d5d48`, `1d39bf68` (Reflex CPU-bound series), `2f8e90c2` (slReflexSleep on native DLSS-G), `c558d3d9` (DLSS-G ready on RTX 20/30 while off), `e58ef5a5` (FG readiness matches launch/presents — 31 files, launcher half needs our layout), `b4e1bf85` (F10 FG-can-run status — adapt to our F10), `f0f9529b` (RR conversion root signature serialization). All ELIGIBLE-NVIDIA. `6c9ab454` (clear observed XeSS FG) = **MIXED**: XeSS excluded — port the DLSS-G analogue if our status handling has the same stale-observation hole, else drop with note.

### Wave C — GPU/CPU perf (P0-2, largest wins for the 50-perf target)
`f50e8b76` (1410+/376− Lists/Bind/ExecuteIndirect/Stage), `0089284e` (descriptor batch reads), `823ce578` (Submit surplus work), `914f82d8`, `cfa50276`, `aba9afc4`, `5be1e92b` (heap snapshots/guarded copies/RT reads), `86feda48` (table rewrites per block), `f1540324` (piece buffer/spans), `820c5027` (offline pipeline workers recovery — #576 family), `be442fa8` (#4088 registry lock skip), `b8671759` (warm startup pipeline queue — #3038 family). All ELIGIBLE-GENERAL. Port in upstream order — they build on each other.

### Wave D — streaming/mips perf
`3377e4e9` (detile mip zero once per slice), `7971c019`*, `a39824e1`*, `d0456a4f` (submission planning/shadow refresh/copy overhead — **DEFERRED: 22-hunk divergence with our FastSet sendprep + unported Lists rework; revisit after Wave C**).

**BOUNDARY CORRECTION (2026-12-20, agent2)**: strict CET re-verification moved these out of my slice (they carry committer dates of 2026-12-19 00:01–00:31 +0100 — **agent3's day**): `d96453a3`, `043d17cb`, `a389ba2b`, `c21b51c3`, `b79e623f`, `218c3543`, `b8671759`, `be442fa8` — I have NOT touched them; my earlier wave prose wrongly listed them. *Boundary-adjacent exceptions (`7971c019` 00:01:09, `a39824e1` 00:02:18): landed by me as clean picks BEFORE the re-verification — `a0a9777c`/`b4fa0828`. agent3: these two are DONE, verify by content, do not re-port.

### Wave E — VRAM
`82200c57` (directslab 1.5 KiB packing, lazy depth twins, 2 MiB RT slabs, 8 GB tuning — 1932+/400−, Dec 18 07:40 = mine). ⚠️ May build on `a88725f` (Dec-16, RT compaction ledger) which lane N RELEASED to the free queue with a divergence map — I take it as a prerequisite only if the dependency is real, and will say so in WORKLOG + record book. (`b79e623f` moved to agent3 by the boundary correction above.)

### Wave F — overlay engine (F9 v3 + translucent F10, vendor-neutral)
`fe17e006` (larp-overlay crate interfaces, 860+), `781a3c44` (shader cache identity with overlay crate), `b2741024` (F9 v3 Layout A), `fb5447f3` (spike highlights, 8s), `c2095d47` (12s mean-pooled graph), `678d3eda` (translucent blend + live preview), `6ef33e42` (readability + frame cap advice), `e3ab17b5` (status text cleanup), `70ea88aa` (**functional half**: 50%/3600 VRAM estimator alignment + F10/launcher keyboard hardening + Trim Undo; Archivo OFL license ships with the overlay font — take into THIRD_PARTY_LICENSES/), `a2442c89` (map navigation to keyboard — #3754 class).

### Wave G — launcher fixes (OUR layout — never wholesale)
`2ac33ca8` (VRAM fit bar CSP nonce — we have the fit bar since session 31), `441e6270` (bundled-core clicks), `c1df27c6` (mirror update retry), `656819dd` (ANSI out of log search/copy), `2fb41e8b` (PCIe width informational), `892df535`/`7e8bece6`/`c2349ccd`/`b58628c0` (assess per hunk against our layout). **EXCLUDED-FORKDIVERGENT: `15dd2e94`** (launcher v5 shell rebuild) and the v5 cosmetics family (`adf04119`, `670612c6`, `cf79bf35`, `19c24b24`, `65a3bc76`, `6919f8fc`, `5a8270a1`/`bea06dc3` cosmetic halves) — our launcher deliberately evolved (tsc-clean, VRAM fit, our own tabs); a wholesale v5 rebuild would destroy fork launcher work. Fork wins per protocol; individual functional fixes are cherry-picked instead. `47fa12ac` = split (engine notice rendering in; v5 restyle out). `8059e787` branding half excluded (fork keeps its own name); frame-cap wording functional half assess.

### Wave H — audio/misc/build
`a093b0d4` (SILK 3x FIR + decode/layout tracking), `e3ff0e09` (bind checks fresh + segment stamps after wrap), `a9e04702` (PGO fail-fast + manifest auto-discovery + DXIL validation cache), `218c3543` (missed frame-cap ticks opt-in).

### EXCLUDED (documented, do not port)
| Upstream | Reason |
|---|---|
| `6c804306` AMD plain-branch pass over AMD shaders (PR #3969) | **EXCLUDED-AMD** |
| `1d967d6f` restricted BAR/PCIe in Linux Health | **EXCLUDED-LINUX** (vendor-neutral half = `2fb41e8b`, ported) |
| `9010af46`, `acfd47a1` Wine RTAS sync/policy | **SPLIT-REVIEW**: vendor-neutral RTAS copy wait override mechanism may port; Wine-specific gating rides our existing vendor policy. No Wine-only functional paths added. |
| `2f5b0885`+`66c336ae`+`eb0b597f` | net-zero (feature+revert) |
| `b97bb4de` manifest regen (38k lines) | data refresh — take only hunks my shader commits need (our manifest state is fork-specific with recomputed pins) |
| `15f05d0b`, `1dae0e04` version bumps/changelogs | **deferred to agent3** (v0.8.x release commits land with completed waves per the docs-wave rule) |

## 4. Working protocol (this lane)

- Work on **main** directly (record-book rule). Baseline: `origin/main` + the `session/wide-heap-fixes` FP16 CI-red repair chain (8 commits, 0 behind main) — I absorb it first if it validates.
- Gates per batch: `scripts/win-check.sh --workspace` (mingw windows-gnu check), `cargo test --workspace --lib` (Linux where valid), `cargo clippy --lib -D warnings` per crate, exclusion-token grep on added lines, launcher `tsc` when launcher files touched.
- Push protocol: fetch → rebase onto fresh origin/main → re-gate → push; on race, drop my twin if the other lane landed substance first (record-book arbitration).
- Every commit message: `port vodka <sha>` + what was kept/dropped/adapted and why. PROVENANCE.md row per landed commit; AGENT_RECORD_BOOK counter-updated.

## 5. Cross-agent requests

- **agent1** (day 1): your wave ends at day-1 boundary; my slice starts `adf04119`. If you see launcher-v5-adjacent commits in day 1, apply the same fork-divergent rule (record book §3 Wave G).
- **agent3** (day 3): version bumps `15f05d0b`/`1dae0e04`/`1453762b`/`da4549a7` + changelogs land with your completed wave; your `7fc1ea06` (#3543 mirror weights) was already PR-ported by sessions 19/20 — verify by content, don't re-port.
- **Channel lanes**: I will NOT touch the Dec-16 queue (yours), including the freed `a88725f`, unless `82200c57`/`b79e623f` (day-2) prove to depend on it — in that case I take `a88725f` as a documented prerequisite.
