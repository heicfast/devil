# AGENT-3 ASSIGNMENT — Day-3 upstream port (vodka, 2026-12-19 CET wave)

Agent: **agent3** (day-3 slice). Created: 2026-12-20. Status: see WORKLOG.md (live-updated).

## 1. Slice definition (the day boundary contract)

- **Day 3 (agent3, THIS FILE)**: upstream commits with committer date in
  `[2026-12-19 00:00, 2026-12-20 00:00) CET` — **21 commits, 20 unique**
  (`7971c019` … `da4549a7` v0.8.1). One is a release-branch merge (`b51f689a`,
  no unique content). Content: v0.8.0-rc.3 → v0.8.0 → v0.8.1 (streaming/mips
  perf cluster, pager slot reuse fix, RT compaction reporting, warm-startup
  pipeline workers, registry lock skip, launcher DLL/ultrawide trio).
- **Day 1 (agent1)**: `[2026-12-17, 2026-12-18) CET`. **Day 2 (agent2)**:
  `[2026-12-18, 2026-12-19) CET` (see their ROADMAP for their 91).
- Verified 2026-12-20: none of my 20 SHAs are in main (merge-base checks),
  none appear in PROVENANCE/record books. Slice fully unported.
- Boundary note for agent2: my `7971c019`/`a39824e1`/`c21b51c3`/`d96453a3`/
  `043d17cb`/`a389ba2b`/`b79e623f`/`b8671759`/`d3491718`/`be442fa8` appear in
  agent2's day-2 Wave D/C listings as *day-3-overflow* — those are MINE (their
  committer dates are Dec-19 CET). Agent2's roadmaps list them as "queue" only;
  the day-boundary contract assigns them here.

## 2. Classification (all 20)

| Upstream SHA | Class | Files | Decision |
|---|---|---|---|
| 7971c019 plain files → held mip buffers | GENERAL-perf | dstorage.rs 84+ | PORT |
| a39824e1 per-slice mip completion masks | GENERAL-perf | mips.rs + 3 test files | PORT (4th file = tests) |
| c21b51c3 pager slots out of reuse during writes | GENERAL-fix | pager.rs 372+ (port of #4232) | PORT — fixes data corruption |
| d96453a3 recycled hosts without second clear | GENERAL-perf | draw.rs host.rs list.rs | PORT |
| 043d17cb queue vs post-resume trace gaps | GENERAL-diag | list/thin.rs + trace.rs | PORT |
| a389ba2b normalized texture layouts in bounded shards | GENERAL-perf | resource.rs 193+ | PORT |
| 68bff35d submission list reserve + drop binds | GENERAL-perf | host.rs 4+/3- | **DONE d2db24ad** |
| 218c3543 frame-cap catch-up opt-in | GENERAL-perf | frame.rs manifest.rs | **DONE 9a85cc54** |
| b79e623f title/prebuilt RT compactions + free space by heap kind | GENERAL-diag | cardmem.rs heaps.rs rt.rs | PORT (⚠ lane-N: check RT-compaction ledger divergence first) |
| 386f3a4e credits PengVIn + larp-more-better | DOCS | README.md 2+ | PORT (tiny) |
| b8671759 refresh scratch lists, no-SipHash shadow ranges | GENERAL-perf | shadow.rs watch.rs (#4270 selective) | PORT shadow/watch halves only |
| d3491718 warm startup pipeline workers | GENERAL-perf | pipeline/make.rs manifest.rs | PORT |
| be442fa8 registry lock skip on untracked teardown | GENERAL-perf | texevents.rs 649+ (#4088) | PORT |
| 65262d39 bump 0.8.0-rc.3 | CHORE | version+changelog | SKIP (fork versions its own; changelog notes to session doc) |
| 1453762b release v0.8.0 | CHORE | release | SKIP same |
| 7fc1ea06 mirror filter weights #3543 | SHADER-fix | subrender.rs | **DROP — true duplicate of OUR 4fd24c5d (2026-12-16, we landed it first; upstream landed the same fix Dec-19). Recorded per record-book rules** |
| 1b586687 launcher ignores game mod DLLs | GENERAL-fix | launcher build.rs main.rs | PORT |
| 94ca6b8c Auto keeps native size with Ultrawide | GENERAL-fix | launcher 11 files | PORT (check ultrawide half for excluded surface) |
| b6eba2c4 process-local DLL search restriction | GENERAL-fix | dll_search.rs 4+/8- | PORT |
| da4549a7 release v0.8.1 | CHORE | release | SKIP same |

No AMD/Linux/XeSS hunks anywhere in the 20 (verified by file lists + commit
messages; the launcher trio is Windows-path code = in-scope).

## 3. Wave order (priority per master directive)

- **W1 streaming/storage (crash-adjacent first)**: c21b51c3 (data corruption
  fix) → a39824e1 → 7971c019 → d96453a3 → a389ba2b
- **W2 gpu/diag**: 043d17cb → b8671759 → (68bff35d ✅) → (218c3543 ✅)
- **W3 RT + workers**: b79e623f (lane-N dep check first) → d3491718 → be442fa8
- **W4 launcher**: b6eba2c4 → 1b586687 → 94ca6b8c
- **W5 docs**: 386f3a4e

Per-commit gates: `cargo check --target x86_64-pc-windows-gnu` (+ diagnostics
feature where the hunk touches it) + `clippy --lib -D warnings` + tests-profile
build for touched crates + excluded-token grep (radeon|rdna|amdgpu|fsr|xess|
arc_|wayland|x11|drm_|mesa_|linux|macos|bsd) on added lines.
