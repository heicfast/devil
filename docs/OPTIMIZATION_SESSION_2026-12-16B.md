# Optimization Session Report — 2026-12-16, second lane (Session 15, warm-manifest and card-memory class)

> RECOVERY NOTE (session 19, 2026-12-17): the eight commits this report
> describes landed only in that lane's local clone and were lost to a
> sandbox recycle before the push (verified: none of their content markers
> exist on origin). This text is therefore the RECOVERY PLAN for the
> optimization lane, not a record of landed work — re-land them from these
> descriptions. The one piece that blocked the developer gate (the #3028
> test completion) was re-landed by session 19 as 60e65c3.

# Optimization Session Report — 2026-12-16, second lane (Session 15, warm-manifest and card-memory class)

**Fork:** heicfast/devil · **Landed:** eight commits on main (local;
push blocked by the rotated token, see the end):
`2377988` (the #3028 test completion), `164cbb0` (warm-start preload
card ceiling), `a7da2b4` (the runtime-only manifest registration),
`3ec1d08`+`c9f7700` (frame_report.py), `db849fe` (the launcher safe start),
`1214a30` (launcher clippy baseline), `6086998` (DSP denormal flush),
`b33a54d` (the launcher crash-dump activation).
**Mandate:** optimization / memory / FPS / advanced NVIDIA graphics /
stability only — PR and issue triage stays with the parallel agents.

## Environment note (the sandbox was recycled, fully rebuilt)

The runtime was recycled harder than usual: the working tree, the family
clones and the rust toolchain were all gone. Rebuilt from scratch: rustup
1.98.1 + x86_64-pc-windows-gnu, the mingw sysroot include tree (the
partial `/usr/x86_64-w64-mingw32/include` replaced with the full 1,525-
header tree after the `rpc.h` hole broke D3D12MemAlloc), the dxc on PATH,
the launcher frontend build (`npm ci && npm run build`) for the tauri
build script. Two of the reference repos are **gone from GitHub** since
the last session (ByBogdy/victory-bogdy and iceboerg00/larp-amd, both
404, the same disappearing act as larpcity/larp itself); their content
had already been harvested, and the corpus was rebuilt from the three
survivors (vodka-rdna, DarlingLucia, Revive) plus fresh shallow clones of
xenia, xenia-canary, xemu and Cxbx-Reloaded.

## Landed (each provenance-headed, each gate-validated)

| Commit | Graft | Effect |
|---|---|---|
| `164cbb0` | **Warm-start preload card ceiling** — drawn-pipelines keep-list stops keeping at six tenths of the card's budget; the rest load on demand. Their evidence: 12 `drawn_preloads` one start, 3,804 after 2.5 h; the kept pipelines took the copies' room (may_place, under four fifths), the copies went to the PC's memory, and the FG context on top removed the card (0x887A0006) on the warm start alone. Adapted from VGLALALA/vodka-rdna f48ed06 onto this tree's PreloadChecks state machine: held per-frame cardmem figures gate after the RAM floors, the once-log names the ceiling, both progress lines carry `preload_card_stopped`, and the 6/10-vs-4/5 headroom algebra is pinned by test | No-quality memory control: warm starts no longer evict the world's copies to system RAM or lose the card; the remaining preloads are made on demand, first use |
| `a7da2b4` | **Warm-manifest stability, this tree's own audit** — `affects_blobs` hashes every `LARP_*` var not registered, so any runtime knob landed without registration wiped the warm manifest when touched (a full pipeline recompile plus a second full cache copy, to A/B one pacing flag). Fifty-seven knobs registered, every one verified by its read site first — never by its name. The class is DarlingLucia a969fd3's v2.4.16 audit; the knob set is ours: present chain (EVEN_PACING, FG_PACE_MADE, FRAME_GENERATION/FRAME_GENERATOR, MFG_STREAMLINE_MOST, MVFG_OFF, DEFER_UPSCALER_RESET, REFLEX, HDR), scheduling (JOIN_WAKE, DSTORAGE_*, STAGING_IDLE_MS, CARD_WAIT*, XMA_HOLD_MS, XMA_REFILL, AUDIO_*), cache management (CACHE_DIR/PRUNE/MAX_AGE_DAYS, *_CACHE_MAX_GB, CRASH_DUMP_DIR), diagnostics (PIX, NAME_OBJECTS, GPU_TIMING, VRAM_TRACE, AUDIT_*, LOG_FENCE_WAITS, LOG_STREAM_PRESSURE, LOG_TICKS, DUMP_*, HAPTICS_LOG, PAD_EFFECTS_LOG, SHADER_NAMES) and pass recording (RECORD*). Also removed the two duplicate entries the list carried (PIPELINE_SKIP_NEW_MS, PIECES_WHOLE_MB) and pinned fifteen names in the reuse test | Toggling any runtime knob no longer costs a full shader-recompile cycle — the A/B measurements the FPS work depends on are now cheap |
| `3ec1d08` | **frame_report.py** — the frametimes analysis side frametimes.rs's header promised and nothing computed: real fps (frame-weighted), 1%/0.1% lows as the average fps over the worst frames with a ten-frame bucket floor (n/a below it, never a guess), nearest-rank median/d95/max, and hitches and stalls by fgcadence's own definitions (2× the last step + 40 ms; 250 ms) so the report names the same frames the runtime refuses to generate to. `--compare BEFORE AFTER` prints the Markdown A/B table Session 14 deferred its decisions to (the staging knob 5 s vs 60 s, the FG pace anchor, even pacing). Two-log shape and the no-guess discipline from VictoryX-dev/Revive #149 6372f99 (GPL-3.0-or-later, same lineage), adapted from its run-log schema to our seconds,ms csv. 12 unittest cases | The measuring stick for every pacing/retention default decision; closes the FrameSummary (1%/0.1% lows) PROVENANCE candidate without its DRS half (excluded: quality-trimming) |
| `db849fe` | **Launcher safe start** — a Play that ends in a device removal (0x887A0005-07) writes a `safe-next-start` marker; the next Play takes it at read and runs frame generation off for that one start (`LARP_FRAME_GENERATION=off`, the runtime's own one-run override — no settings.ini is rewritten), telling the player; the start after is the player's settings again. vodka-rdna f48ed06's launcher half, adapted: their first design removed the marker only on a clean exit, so a stopped safe start kept FG off on every later start and halved the FPS — the port consumes at read like their fix. The Anti-Lag half is AMD-only and stays out. Exit-code table with near misses (0x887A0004, 1, 101), the once-only take, and the one-run env pinned by tests; check.ps1's `cargo test --locked` runs them on CI Windows | A device reset no longer leaves the player in a settings loop they can only escape by hand; the recovery is one click and self-removing |
| `6086998` | **DSP workers flush denormals** — the convolution's tail decays through the denormal range, where every multiply-accumulate is microcode-handled; the DSP pool was the one float-heavy audio thread without the console's MXCSR FTZ\|DAZ (XMA decoder, APU workers and every title thread already had it). The class and the 1.17x/1.29x benchmark shape from VictoryX-dev/Revive #158 8e77947 (GPL-3.0-or-later); this fork already carried that commit's other half | The mixer's filter tails stop paying the microcode tax; inaudible (denormals are past -300 dB), zero quality change |
| `2377988` | **The #3028 test completion** — the parallel lane's e5f3d12 gave `scan`/`scan_with_interval` a cache parameter and left five test call sites on the old arity: the app crate's unit tests could not compile on any target, which no CI job ever noticed (nothing compiles `apps/larp` with `--tests`). All five now pass `None` | The developer gate is whole again |
| `b33a54d` | **The launcher crash-dump activation** — the runtime's minidump (landed for the CLI path in session 5) sat dead on the path every player takes: the launcher pipes stdout and set no `LARP_LOG_FILE`, so the dump had no home and never fired. Every Play and Shaders run now mirrors into `<data>/logs/{play,shaders}.log` (the runtime truncates per start; the kinds keep separate names so neither erases the other's evidence), which homes the minidump beside it; the folder keeps the newest five `.dmp`, pruned before each run; and a failed run that wrote one names it in the launcher's notes, "attach it to any report". `LARP_LOG_FILE`/`LARP_CRASH_DUMP_DIR` join the managed keys. The gap was this fork's own sessions-1-2 diagnosis-export row, still open | Crashes in the field finally leave minidumps and per-run log files a report can carry; disk bounded at five dumps |
| `1214a30` | **Launcher clippy baseline cleared** — fourteen baseline lints the crate carried since the fork (never a CI gate: the workspace clippy run excludes the launcher): collapsed if/let-chains, then_some, !is_empty, &str serde helper (deref keeps callers), sort_by_key, needless borrows/clones, and the four `cloned_ref_to_slice_refs` asserts that compare `Vec<PathBuf>` by value — now `vec![]` literals the lint cannot misread. `cargo clippy --tests -D warnings`: zero for the first time | Production-grade hygiene in the crate the player actually touches |

## Research verdicts (the honest column)

- **vodka-rdna f48ed06's second half** (the safe-start marker): landed above,
  adapted; its AMD Anti-Lag companion excluded.
- **DarlingLucia a969fd3**: the launcher half (async cache-size scan in
  preflight) is NOT APPLICABLE — our launcher's preflight has no cache-size
  walk to block on. The manifest half landed as this session's `a7da2b4`,
  with our own knob inventory instead of theirs (none of their 15 names
  and 19 prefixes exist in our tree — the audit had to be redone here).
- **DarlingLucia b72889c** (pooled-texture barrier fix): already absorbed —
  our barriers.rs carries the whole Taken::Cleared/Copied zero-initial
  machinery and is 4,407 lines to their 3,675.
- **DarlingLucia 20e050b** (XMA voice-lock test race): NOT APPLICABLE — our
  apu test mode runs the decoder through the synchronous fallback
  (`!cfg!(test)`), so the worker race cannot happen in our tests.
- **Revive #154/#158 waves, item by item**: mimalloc option tuning ✓,
  dstorage write batching ✓ (WRITE_BATCH_MAX=32 in our store.rs), TLS
  scratch ✓, xma PacketCursor ✓, MMCSS ✓, audio HEAP RwLock ✓,
  MOVNTDQA tight_upload ✓, AtClose ✓, BLAS compaction ✓, LiveSlab ✓,
  FastSet live-parts dedup ✓ — all previously absorbed by our lineage. The
  two genuine gaps landed (DSP float mode above; FxHashMap in
  inflate_cache assessed micro and left). Their RT FAST_TRACE auto-enable
  is **rejected with cause**: our tree's TLAS-only default is the fix for
  issue #66 — forcing FAST_TRACE on static BLASes inflates them 1.47× on
  NVIDIA and refuses the copies into the title's fixed pool slots, leaving
  holes in RT shadows; their auto-enable would regress it (their RDNA4
  half is excluded anyway).
- **xenia / xenia-canary / xemu / Cxbx-Reloaded** (the wider emulator
  corpus, freshly cloned and swept): their recent waves are generation- and
  platform-specific (memexport sync points, VGA fallback leaks, nv2a
  constant batching — our PROMOTE_CBVS line covers that class), or covered
  by our design (arena growth-to-fit: our scratch arenas have explicit
  large-allocation admission; pipeline cache recreation race: our launcher
  is single-instance by design). This confirms the earlier sessions'
  verdict: the GPL-family forks, sharing our exact format, remain the only
  harvest source whose ports land without redesign.
- **The deferred diagnostics batch** (hitch/sysreport/vramtrace from the
  Session-8 notes): already landed by a later lane — hitch.rs,
  sessionwatch.rs, sysreport.rs and vramtrace.rs all exist in-tree.

## Validation (final tree)

- Workspace windows-target check (`--lib --tests`, all crates): **zero errors**.
- Clippy `-D warnings` on every touched crate incl. the launcher with
  `--tests` (a first): **0 errors**.
- Host suites: larp-core **44/44**, larp-formats **104/104**, larp-game
  **74/74**, larp-pipeline **18/18**, larp-deflate 1/1, larp-opus 2/2.
- Launcher `node --test`: **87/87**; Python scripts suite: **35/35**
  (23 existing + the 12 new frame_report cases).
- Windows CI: not yet — see below.

## The push blocker (the one thing this session could not finish)

The GitHub token in the brief was rotated dead before this session's
first API call (401 on every form; git push rejected; anonymous reads
work — the repo is public). All seven commits sit validated on local
main; nothing is lost. **A fresh token (fine-grained, contents+workflows)
is all that is needed to push and light the Windows CI.** Every gate
that can run here already has.

## Next-session candidates (this lane)

- Run the Windows CI on this batch as soon as a token exists.
- The A/B decisions Session 14 deferred now have their tool: take a
  streaming-heavy scene, compare `LARP_STAGING_IDLE_MS` 5 s vs 60 s and
  `LARP_FG_PACE_MADE` =0 vs on with `scripts/frame_report.py --compare`,
  and read the defaults from the tables.
- `LARP_JOIN_WAKE=report` on the retail build remains the hardware item.
