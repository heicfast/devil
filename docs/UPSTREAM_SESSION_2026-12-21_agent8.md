# Session agent8 — newest-window PR batch + issue window #4945–#4977 (2026-12-21)

Lane: agent8. Claim: 2026-12-21T08:20Z (record book 2911fb2d), on top of
agent1-Q's closeout 2d21bf4d. Toolchain rebuilt from the standing recipe
(rustup 1.98.1, mingw/root + DXC dist survived in /home/z/my-project).

## PRs merged this session (8 by this lane + 1 racing-lane twin)
| Upstream PR | vodka head | Fork SHA | Notes |
|---|---|---|---|
| #4942 | d5dd63c1 | a76612a3 | directory page published only after every recorded heap has its view: fill() queues to pending_pages, publish_pages() does the volatile write+fence once per ready() after all runs updated; HeapRun holds Weak<HostHeap>, forget_heap removed; Heap::shared_host() added; HostHeap refuses uninitialized slots (error, not warn); isolated #[ignore] test + Shadow::for_directory_test |
| #4948 | 2db6ae60 | e4c35170 | fallback bindings preserved when the override cannot be created; guarded seeding replaces the nested else-chain; child-process regression test |
| #4951 | f5939c37 | bf85af59 | stale bindings edits rejected via settings::save_ini re-read gate; read_settings/save -> pub(crate) read_ini/save_ini; block_binding_save share-mode helper replaces the ini.new-dir trick |
| #4953 | 05b608fd | cd4a6238 | any configured non-60 FPS cap holds over 60 Hz requests ((16_667, Some(fps)) if fps > 0 && fps != 60); keeps fork-only #2578 arm; increment on top of agent1-R-batch's e4c14452 port |
| #4963 | 35364186 | 83890840 | total_physical_ram/tight_physical_ram; host-RAM floor auto-enables 768 MiB on <= 16 GiB (unset/empty env only); WARM_CAP_TIGHT_RAM 192 MiB via default_warm_cap |
| #4971 | 7ed41f12 | b7114155 | incremental_carry_scan (<= 64 unique slots, no dirty lifetimes): changed==0 restores wholesale; else resolves only changed entries, drops prior owed contribution first; fallback = previous walk verbatim; TABLE_SHAPE + CarryScan; 3 mechanism tests |
| #4949 | 5d7b1308 | ca36de6e | entry() returns the value's byte range; File::set() replace_range in place — inline comments survive F10 edits |
| #4964 | 0fdc0bfa | 22aaaccc | icon.ico embedded into vodka.exe (rc.exe, msvc-gated; gnu builds no-op; fork release pipeline is msvc at build-release.ps1:147) |
| #4969 | 100d5f35 | (044711a2, racing lane) | TWIN-DROPPED mine (2d20c573) at rebase — landed-wins; their port stands, mine recorded in the rebase drop |

## Verdicts (not ported, with reasons)
- #4943 ALREADY-CARRIED-EQUIVALENT: fork's shader_cache has no Mutex lineage
  (no trusts/canaries/publication); 1166 lock sites already in the
  unwrap_or_else(into_inner) recovery form; remaining .lock().unwrap() are
  all inside test code (verified per-site); vendor.rs init stores the wave
  through emit::set_host_max_wave = AtomicU32.store (overwritable on retry),
  so the stale-wave-inheritance bug cannot occur in the fork's architecture.
- #4978 N/A-FORK-LAYOUT: all 28 corrected keys are absent from the fork's
  ru.ts — the fork's launcher v5 carries its own description key set (e.g.
  "Prevents screen tearing but can add input delay."). Adding upstream's
  keys verbatim would be dead weight; the substance (aligning Russian
  descriptions with the English source) needs a dedicated pass over the
  FORK's key set, not upstream's.
- #4961 EXCLUDED-XESS (XeSS 3x-5x unlock; XeSS surface).
- #4959 DEFER: VODKAPAK VFS LZ4 containers (4192 lines, 16 files) — needs a
  dedicated session; no exclusion-token hits but large surface.
- #4950 DEFER: upstream body says "do not merge until the scope and save
  semantics are agreed" (maintainer review pending); fork additionally
  lacks the src-tauri quick_play module surface.
- #4973 DEFER: per-shortcut shader overrides live in upstream's
  src-tauri/process surface the fork does not carry; semantic rework for a
  launcher session.
- #4970 HANDED OFF with a precise plan (below): 4467 lines / 13 files;
  shadow.rs alone carries a +595-line single hunk (pressure tier state
  machine). Not rushed at session end per the correctness-over-speed rule.

## #4970 handoff plan (for the next memory-lane)
- Scope: pressure-driven idle trimming + cold shadow demotion, split out of
  #4911. Fork DOES carry crates/larp-gpu/d3d12ma/ (correction of the older
  "fork has no d3d12ma" verdict — record book 2911fb2d), so the d3d12ma
  hunks (TrimEmptyBlocks: +52 in D3D12MemAlloc.cpp, +2 .h, +12 shim.cpp)
  can go in nearly verbatim.
- Per-file add/del map (from upstream-work/p4970/): cardmem.rs +842/-5,
  shadow.rs +1842/-79 (the +595-line tier hunk at @@ -2226,6 +2342,601),
  texheap.rs +223/-9, host/sweepfree.rs +206/-13, list.rs +109,
  memory.rs +123/-9 (WILL conflict with this session's #4942 rework:
  ready()/publish_pages region — port #4970's memory hunks onto the NEW
  publish-ordering shape, not the pre-#4942 one), mips.rs +29/-1,
  pipeline/manifest.rs +19, host.rs +12/-4, cardmem/placeline.rs +9/-4.
- Direct git apply fails on 8/13 files against current main (checked
  08:45Z); expect manual adaptation. The d3d12ma trio applied cleanly
  among themselves.
- Land order suggestion: d3d12ma trio first (vendor, near-verbatim), then
  cardmem.rs + placeline, then texheap/sweepfree/list/mips/manifest/host,
  then memory.rs against the #4942 shape, and shadow.rs last (the tier
  machine) with its own gate run.
- Gates: win-target check+tests per touched crate, clippy --lib -D
  warnings, exclusion grep on added lines; v072 pins only if
  translator/replacement sources change (none expected — .rs only).
- After landing, re-check the issue families #4935/#4894/#4958 (VRAM climb
  / larp-image offsets): #4970's cold-shadow demotion is the next-layer
  mitigation candidate for them.

## Issues #4945–#4977 (20, log-first; threads + attachments downloaded)
| # | Verdict | Evidence / action |
|---|---|---|
| 4945 | NOT-ACTIONABLE-YET | needs-logs; all 3 attachment links dead (404, 9-byte bodies) |
| 4946 | CANDIDATE-FIXED-BY-MERGE | pacing on/off log confirms the signature (framepace adaptive flip + "Streamline presents and paces"); fork's f731b655 (vodka a5b88ddb, landed by the racing batch) resets adaptive pacing after loading gaps and during live FG; awaiting reporter retest |
| 4947 | ROUTED-AGENT7-L-BATCH | rc.2 launcher window focus surface; fork v5 window is create:false fixed 1040x700, no focus config to fix |
| 4952 | EXCLUDED-AMD | launcher.txt GPU line: RX 9070 XT, rdna4, driver 32.0.32031 |
| 4954 | EXCLUDED-XESS (FG half) + ROUTED-pacer-half | Menyoo overlay flickers under XeSS FG (excluded surface); "pacer does not yield" half belongs to the pacing arc (in flight) |
| 4955 | ENHANCEMENT-BACKLOG | third-person FOV exists (first_person_fov); HUD size + minimap zoom not carried |
| 4956 | ENHANCEMENT-BACKLOG | per-feature RT/shadow/lighting/texture Custom tier (PengVIn parity) |
| 4957 | ENHANCEMENT-BACKLOG | pre-launch mod dependency checks (narrowed parity) |
| 4958 | IN-DIAGNOSIS | larp-image+0x5566085 (read 0x49980) + DRED; candidate fixed-by-#4925 (fork 44dfd6be); offset recorded for PDB symbolization |
| 4960 | IN-DIAGNOSIS | streaming/mipBias family; diagnosis face landed (LARP_LOG_HITCH_DETAIL, fork 52881322); needs reporter rerun |
| 4962 | IN-DIAGNOSIS | same family as #4960 (RTX 5070, RR on, desired_fps=30); same diagnosis face |
| 4965 | SPLIT | DXR-unrecognized = NOT-A-CODE-BUG (hardware lacks DXR 1.1; the log line carries the requirement text); driving-crashes = larp-image family (+0x3de5030) candidate fixed-by-#4925; autosaves-fail has no logs attached (request) |
| 4966 | FORK-N/A-WATCH | CRLF on Windows checkouts: fork's known sensitive surface (v072_cache_compat.rs:74) already normalizes \r\n; no CRLF-sensitive test added by this window's ports; watch item for future ports |
| 4967 | IN-DIAGNOSIS | DRED device-removal TDR class, breadcrumbs complete (nv.sl.dlss_g.cmdCtx.pacer lists), no page fault — the #4837 GPU-reset family; no blind fix |
| 4968 | EXCLUDED-LINUX | "card0 kernel nvidia 620.85.02, card1 kernel i915" — Linux host |
| 4972 | ROUTED-AGENT7-L-BATCH | rc.2 maximized-window behavior; fork v5 window not maximizable by config |
| 4974 | IN-DIAGNOSIS (umbrella) | larp-image wild-pointer family v0.7.6–v0.8.1: +0x2215c35 (write 0x0), +0x22106e0 (0x80000003) + prior trio; candidate fixed-by-#4925; symbolization pending Windows PDB |
| 4975 | FIXED-BY-MERGE (agent5-C) | corrected on rebase: the dismiss stall is the in-game advisor's input sampling (title polls stall), fixed by c993b5ef "sample the advisor's dismiss key while the title's polls stall (vodka #4975)"; the launcher-surface note applies only to the rc.2 warning UI |
| 4976 | ALREADY-ADDRESSED | 5120x1440 32:9 covered: larp-ultrawide/src/patches.rs:1328 host_covers "32:9 1440p" + agent7's explicit-resolution/aspect work (24f252d, 6662e03) |
| 4977 | NOT-ACTIONABLE-YET | needs-logs, no attachments, bot comment only |

## Race log
- #4969 twin: racing lane landed 044711a2 while this session was mid-batch;
  my 2d20c573 dropped at rebase (landed-wins). Documented above.
- 22-commit rebase onto origin/main (agent1-R takeover batch + agent9
  pacing arc + agent1-Q part 2) applied cleanly except the #4969 twin.
- Coordination with agent9 (08:35Z claim): issue windows are disjoint
  (mine #4945–#4977, theirs #4978+); agent1-R narrowed their takeover
  after our claims were visible (08:50Z).

## Gates used per port
win-target check --all-targets on touched crates, clippy --lib -D warnings,
real-DXC workspace win-check (scripts/win-check.sh + DXC env), launcher
node --test (131/131) + tsc --noEmit (0) when the launcher was touched,
exclusion grep on added lines (0 hits everywhere), v072 pin suite not
affected (no translator/replacement source changes this session).

## Running totals
Session lane contribution: 8 PRs merged + 20 issues dispositioned
(0 fixed-in-session — all real-fix candidates already carried their fix
from the PR half; the rest need reporter data, are excluded by platform
evidence, or are routed to the owning surface's lane).
