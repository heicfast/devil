# Session agent2-day2 — the Dec-18 CET wave port (2026-12-20)

The 3-day holiday backlog was split by committer-date CET: agent1 = Dec 17,
**agent2 = Dec 18 (this session)**, agent3 = Dec 19. The day-2 slice: 91
upstream commits (`adf04119`…`3377e4e9`), the v0.7.8-beta.4 → v0.8.0-rc.2
wave — the perf overhaul, the Reflex CPU-bound series, the F9/F10
overlay-v2, the launcher v5 and the VRAM directslab work.

## Baseline first (a red baseline ports nothing)

- The FP16 CI-red **repair chain** (`session/wide-heap-fixes`, 9 commits
  `6a5d5722`…`2d023151`) was validated and absorbed into main; my
  independent hlsli double-define fix was dropped as a duplicate of its
  `8890422d` (theirs also fixes the wide-heap 999999u hardcodes).
- `7411aef3`: the Linux-host lib build repaired — `near_limit` carried an
  orphaned `cfg(any(windows, test))` from a long-gone constructor while
  the portable no-heap crash note read it (CI's windows-2025 never saw
  this; the local test gate needs it).
- **Translator-pin tooling**: the v072_cache_compat pin was recomputed
  with a validated replication (the last-good pair 66cc429b → `84489667…`
  reproduced byte-identically). This found the stale v0.7.3-era pin red on
  main since the FP16 `sources()` additions — fixed with the port of
  6a180282. Tool kept at `scripts/pin_recompute.py` for all lanes.
- Environment notes for every lane: the Linux HOST cannot compile the
  windows-crate libs (windows-future 0.3.2 ↔ windows-core 0.62.2 non-windows
  gap, lockfile-pinned, pre-existing); host-test portable crates only;
  the full test gate is CI's windows-2025 check.ps1.

## Landed (11 upstream ports, every one gated: win-check with real DXC
shader compiles, workspace clippy `--lib -D warnings` win-gnu, windows-target
test compile, exclusion-token grep, portable host tests)

| vodka | fork | what | note |
|---|---|---|---|
| 0ed001f0 | `4a34f478` | flush pending barriers before indirect clamps | crash-class; our flush machinery already in-tree |
| 65c272da | `46810ff3` | #4020 streamed-texture repair | the `!r.shown_whole` disjunct + 2 tests |
| e4cf5402 | `d997562b` | #4160 comparison samplers by reduction bits | fork's #3698 NaN test kept beside upstream's two |
| 9d732b47 | `5f038b94` | title window preference for the swap chain | mod-overlay windows (#3989) lose the race |
| 8824de09 | `8d0b89bc` | dstorage zlib retry without the file cache | #2878 read-failure family |
| 6a180282 | `4fbbd496` | DXR committed getters behind the hit branch | adapted: stub path kept, pin recomputed, fixture NVIDIA-only |
| 3377e4e9 | `137c7448` | cpu_mip0 detile once per slice | MSRV-adapted (1.89 vs vodka's 1.93 API) |
| 7971c019 | `a0a9777c` | plain files into held mip buffers | boundary-adjacent (Dec-19 00:01), landed + documented for agent3 |
| a39824e1 | `b4fa0828` | per-slice mip completion masks | boundary-adjacent (Dec-19 00:02), same |
| f0f9529b | `df4804d2` | RR conversion root signature host-serialized | removes the HLSL-attribute dependency |
| a2442c89 | `9888dc20` | map navigation returns to the keyboard | #3754 5fps-map class's interaction half |

## Already-carried-equivalent (verified in-tree, NOT re-ported)

- `9eaebdc8` (#4224 trail/scattering split) — session 28's `116e15b`
  carries all three hashes.
- `f202b48e` + `e3ff0e09` — the lighting-viewport isolation and P11
  machinery: our lmb-lineage subrender already binds the per-worker
  viewport at `0x0500_3EE0` and tracks P11 part A/B list state
  (`P11_B_PHASE`/`P11_IN_FLIGHT`); upstream's commit is their variant of
  the same community sources.
- `c1df27c6` (mirror-update retry) — session 31's `c00f5ed` adaptation
  already carries the same-tag mirror fallback with checksum
  verification (verified at updater.rs:900 region).

## Deferred with cause (the continuation queue, in value order)

1. **Reflex CPU-bound series** (`b19a8878` → `7186ecb3` → `3a56f63f` →
   `6dfbe0aa` → `fd6dff4a` → `e81d5d48` → `1d39bf68`) + `2f8e90c2`:
   builds on day-1's `SlSleep` machinery (`d6d5bbf9`, `12b43975` —
   agent1's slice) and the Dec-16 `0e53bc9` reflex half (lane N's split
   note: DLSS-G fence safety + Reflex recovery in). After agent1's
   day-1 Reflex work lands, the series ports upstream-order. This is the
   highest-value NVIDIA perf item of the wave (the driver's own GPU times
   decide CPU-bound, pausing slReflexSleep and the low-latency mode).
2. **Wave C GPU/CPU perf cluster** (`f50e8b76` + `61a735b9` +
   `0089284e` → `823ce578` → `914f82d8` → `cfa50276` → `aba9afc4` →
   `5be1e92b` → `86feda48` → `f1540324`): the Lists/Bind/ExecuteIndirect
   rework; `61a735b9` clears the pins `f50e8b76` introduces. Port
   upstream-order, one batch, 3-way merges expected on draw.rs/host.rs.
3. `d0456a4f` (submission planning reduction): 22 conflict hunks against
   our FastSet sendprep evolution; take AFTER Wave C.
4. **Overlay crate cluster** (`fe17e006`, `781a3c44`, `b2741024`,
   `fb5447f3`, `c2095d47`, `678d3eda`, `6ef33e42`, `e3ab17b5`): the
   F9 v3 perf overlay + translucent F10 engine — the FG-readiness trio
   (`c558d3d9`, `b4e1bf85`, `e58ef5a5`) depends on it (plus their
   launcher-v5 halves stay out per the fork-divergence rule).
5. `82200c57` (VRAM directslab) — check against `a88725f` (Dec-16, freed
   by lane N): if the RT-slab machinery is a real prerequisite, take
   `a88725f` with its divergence map as documented prerequisite.
6. `d6710c42` + `6405195e` (triangle-only ray-query shader guards +
   SHA256 rotation) — shader-replace pack work; the SHA256SUMS rotation
   must be recomputed for the fork tree (session 30's
   bundled_shader_fingerprint tool).
7. DRED pair `166e0677` + `03bb7da0` — host.rs 3-way (our #2897
   discriminator and #3492 failure_header shapes are the merge anchors).
8. `8f400a64` (#4007) — blocked on the Dec-16 queue's `5ebf5bc6`
   (bundle_slots), owned by the channel lanes.

## Excluded (documented, never to port)

- `6c804306` — AMD plain-branch pass over AMD shaders (PR #3969).
- `1d967d6f` + `2fb41e8b` — the Linux Health BAR/PCIe module
  (platform/linux/bus.rs); the roadmap had 2fb41e8b mislabeled as
  vendor-neutral — corrected to EXCLUDED-LINUX.
- `2f5b0885` + `66c336ae` + `eb0b597f` — the WaitOnAddress fast path and
  its revert: net zero.
- `15dd2e94`, `47fa12ac` (v5 restyle half), `adf04119`, `670612c6`,
  `cf79bf35`, `19c24b24`, `65a3bc76`, `6919f8fc`, `8059e787` (branding
  half) — the launcher v5 shell and cosmetics; the fork's launcher is a
  different (NVIDIA-only, tsc-clean) evolution. Individual functional
  fixes get cherry-picked onto our layout instead (this session's
  survey: only `c1df27c6` mapped, and it was already carried).
- `15f05d0b`, `1dae0e04`, `b97bb4de` — version bumps / changelog /
  manifest regen: land with the completed waves (agent3 owns the
  v0.8.0/v0.8.1 release commits).

## Coordination records

- Roadmap: `todo/agent/assigned-2/ROADMAP.md` (the 91-commit
  classification, corrected boundaries); live log:
  `todo/agent/assigned-2/WORKLOG.md`.
- Boundary corrections for the other day-agents: the Dec-19
  00:01–00:31 CET cluster (`7971c019`, `a39824e1`, `c21b51c3`,
  `a389ba2b`, `043d17cb`, `d96453a3`, `b79e623f`, `218c3543`,
  `b8671759`, `be442fa8`) belongs to agent3; the first two landed here
  before the re-verification and are marked for content-based skip.

## Continuation (2026-12-20, session S2C — same day-2 lane)

Sandbox was recycled; environment fully rebuilt (token store, rustup on the
repo-pinned 1.98.1 + windows-gnu std, mingw root, DXC). Upstream unchanged at
v0.8.1. Main had absorbed agent1's W4-1A/6A + repairs, agent3's day-3 wrap,
and agent2 context-B's overlay arc (Reflex series still deferred behind
agent1's day-1 SlSleep; Wave F overlay chain claimed by context-B).

### Landed this session (all gates green; push pending at write time)
1. **d6710c42** (RT rayquery guards, 13 shaders) -> c1f5b499, with the
   sources pin recomputed (3ef499b5) — and the discovery that the pin
   constant had been red-from-birth (never matched any tree; dual-implementation
   proof on the 4bf8d9e4 tree).
2. **v072_cache_compat pin-suite repair** -> baccb200: 7-of-9 pins were red
   (1 red-from-birth + 6 staled by later lanes' work, each attributed);
   all recomputed with the suite's own algorithm; 9/9 green. Tooling:
   scripts/replace_pin.py + a standalone harness (pincheck/, scratch).
   The repo's only CI workflow on main is skipped — local gates stand in.
3. **f50e8b76** (Lists bottleneck rework) waves 1-2.5 -> f998771f/088d81ef/
   32f88126 + the 45c7c7b8 clippy/MSRV repairs: epoch gating, DrawFlags,
   one-call copy_bundle, indirect Shadow Arc pins, PromotedStageCache
   decoupling (MaybeUninit, SETS 128, table-only survival test),
   PromotedTake boxing, Constant-direct, AtomicPtr stage table.
   Deferred halves + symbol translations: todo/agent/assigned-2/f50e8b76-mechanism-map.md.
4. Gate repairs found on main while gating: 3591dca6's duplicated
   allow-attributes; a stale unused test-module import (d51a5a57 era).

### Deferred with reasons (queue for the next lane)
- shipped_replacements full-table refresh: pre-existing red since the
  8890422d wide-heap shader wave (96 moved rows, 98 never-pinned rows:
  heap-2097152/ + nvidia-od/ variants + one new shader); the table's
  provenance is Windows SDK DXC 1.8.2502.11 (ci-dxc.ps1 contract) — a
  Linux rebuild cannot faithfully produce it; needs the Windows release
  pipeline or a lane-level compiler-contract decision. d6710c42's 13 rows
  ride the same refresh.
- f50e8b76 remaining: M4b fused probe_or_take (highest remaining perf),
  M7 Sent SOA, M2b/M6 behind 5ebf5bc6.
- DRED host.rs trio (166e0677 -> 03bb7da0 -> 28398694): deep 3-way against
  our failure_header/signal_result machinery; not started this session.
- Wave E 82200c57 (+ a88725f divergence map), SILK a093b0d4, PGO a9e04702.

### Running totals (this lane, day-2 slice)
Ports landed this continuation: 2 upstream commits (d6710c42 + the
f50e8b76 wave set as 4 adapted commits counting as one port) + 4 gate
repairs. Session S2C combined with the earlier day-2 session: 13 ports,
7 gate repairs, 12 verdicts (already-carried/blocked/excluded) recorded.
