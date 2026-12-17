# Upstream Port & Issue Record Book — 2026-12-18 (session L)

The single coordination file for parallel lanes. Rules: read this before taking an item, add your lane's claim with a timestamp + the commit you are porting, and never re-take a landed item. Verification is content-based (signature grep), not SHA-based — upstream and fork SHAs are listed separately.

## LANDED (do not redo)

| Upstream | Fork SHA | What | Lane |
|---|---|---|---|
| 7fc23cf | f931508 | v0.7.7 wave 1: release_back/owned borrows, #2612 ordered drain, DXCache warm-map, 0xC0000374 capture, spatial-fallback backoff, LARP_SDL passthrough | L |
| bf5d8e6 | ec8c501 | vendor::HostPolicy split (NVIDIA quirks + Wine rules + NR workstation cards; AMD feature fields dropped); Recording-drop repair; #2571's NVIDIA path byte-identical so no change needed | L |
| f95c0ab | 719b8cd | SplitMix64 texture-reader sharding (RDNA #99's vendor-neutral mechanism; NO RDNA gating taken) + lock-free paged RangeSet for WC/coherent heaps; 466+/68- byte-equivalent; full test set (shard spread, drain fallback, worker panic; six RangeSet tests) | N |
| (earlier waves) | see docs/UPSTREAM_PROGRESS.md sessions 1–28 | the pre-Dec-16 history: ~200 PRs, 1,155+ issue dispositions | many |

## IN FLIGHT / CLAIMED

Lane N (graphics/stutter lane, 2026-12-18) — CLAIMS RELEASED: the four graphics-priority items I claimed for this lane were re-assessed against our tree's actual divergence and are RELEASED back to the queue with divergence maps below (nothing hidden mid-flight; the only landed item is f95c0ab above):

Lane M (engine/memory lane, 2026-12-17 05:45Z) — landed on main at 77ff6e7 (pushed; CI running):
- **7132b81 → a424131**: Geometry tile heaps (Kind::CardGeometryTiles, 16/32 MiB), SMALL_CARD_HEAP 64→32, elastic over-budget sparse unmap adapted onto our two-lane idle (normal lane elastic via idle_timeout_for, hot-geometry lane kept; pop_due exact per-entry deadlines replace upstream's batch cutoff), texheap 2-blocks-past-budget compaction, pager ceiling-hold (our 84aacf9 elastic fix already carried the #3521 root cause).
- **d0ac26f → 7c4d8df**: PENDING lock split (STATE→PENDING nesting; drains take PENDING alone; our fence-tracked arenas marked under STATE after), holds: Arc<Span> pins through first drain, PreparingGuard publish/cancel, landable()'s u64::MAX removal guard (relay worker names the removal), CardBudget owns its placed range (Bind-charge leak), pieces_send warm vectors.
- **9ae1b88 → 5de9299**: #2886 generation-published shader-heap registry (boxed AtomicPtr snapshots gone); startup banner (ProgressText/ProgressCounts/Activity; source derived from our CachedBlob variant); mip footprint queries gated to diagnostics. #2855 verified already-carried (our larpcity-#6885 Weak sweep; upstream's sweep_mines variant not taken).
- **5a6bac6**: CI-red repair — the e6ab125 xasync port's dead `retiring` helper (was going to fail -D warnings on both jobs).

Lane M claims NEXT (do not take): **d494eb0** (dstorage grouped scans #2826 + OOM retry), then **976bcc1** (defer heap-pass wait, bound entry lock, placed SRVs), then the copy-slab family **f5377c8 → f6426ea → 41441a0** (B2 AMD tiled alias stays out), then **f226c2b**. Launcher-side items (a635166, c00f5ed, 84a687d, e3882f8, d024011) free for any launcher lane.

## DIVERGENCE MAPS for the graphics-priority items (lane N, 2026-12-18 — read before taking any of these)

These four were claimed by lane N under the "visual/stutter/FPS/textures first" directive and deferred with cause after deep-diffing our tree against each commit's base:

1. **a88725f (RT BLAS compaction + ledger + 4 MiB RT slabs, 899 lines)** — the vendor.rs half grafts cleanly (compact_prebuilt_rt defaults native_nvidia — the field+test were landed and then REVERTED to avoid a lying knob without the engine). The rt.rs half needs: (a) our `resolved_build_flags` is 4-arg (job.flags, source, top, geom_sig) vs upstream's 5-arg (+ keep_compaction) — that param arrived in an upstream commit we haven't ported; trace it upstream-side before adapting; (b) `host::retire` overloads: upstream calls `retire((resource, Option<CountedBytes>))` — our host.rs retire surface needs that tuple form added; (c) `live()` must split into `live_with(cache, upload)`; (d) cpu_overhaul_tests helpers need pub(super) + warp_buffer_of. ~15 sites total, all mapped in the session report.
2. **0e53bc9 (frame-cap deadlines + DLSS-G fence safety #2918 + Reflex recovery, split)** — split rule: DLSS-G fence safety + Reflex recovery + fenced Frame Warp hunks IN; FSR hunks OUT; the whole **xess.rs half (152 lines) and the XeSS/XeFG parts of xefg.rs are excluded (XeSS-FG)**. Our xefg.rs/f framewarp.rs/reflex.rs bases diverged heavily (our FG is Streamline-transport; trap 6: no `crate::xefg` here — re-shape to `needs_streamline()`).
3. **658fe2e (stale RT retirement #2892 + AliasPool retention #1532 + aligned geometry release #2844)** — rt.rs 259 lines on the same diverged base as a88725f; land AFTER a88725f to avoid double-conflict.
4. **f87f5a6 (NR session/VRAM/direct guardrails #3123, 527 nr.rs lines)** — our nr.rs already carries its own VRAM-retry evolution (fits_budget is 2-arg (Figures, required) vs upstream's 3-arg (memory, size, work); STATE is still Mutex<Option<State>> but our retry lives elsewhere). The genuinely-absent, genuinely-needed pieces: the Run/session-marker crash evidence, the **DIRECT pause (openNR+FG+MFG conflict = the #3756/#3766 fix family)**, and the 300-stable-frame Recovery window. The vendor.rs half's `journal_startup_psos` is `amd && wine` = EXCLUDED (drop); `driver_labels()` is vendor-neutral and pairs with a635166.
5. **a635166 (launcher driver versions)** — RESOLVED at this session's rebase: the racing launcher lane landed it whole (2c5d686) while this session ran; the map below is retained for provenance only. Our launcher Hardware struct has its own evolution (cpu_brand/hybrid/avx2; no `driver`/`driver_version`/`additional_adapters` in the pre-merge base); the linux/hardware.rs hunks were test-literal completions, not excluded content.

Docs-wave rule confirmed by lane N: f9fbdc7 (v0.7.7 version bump + changelog) and af43e43 (3070 benchmark) must land WITH the completed wave (a v0.7.7 section describing an un-ported wave would misrepresent the fork's state).

## THE QUEUE (upstream order, split notes) — full detail in UPSTREAM_TRIAGE_2026-12-18.md

Next lane should take `a635166` (launcher driver versions, clean) and work up the list. The heavy splits for experienced lanes: `b487da3` (AMD glass/Wave32 out, neutral shader passes need case-by-case review), `fca2777`+`66cc429` (NVIDIA-profile-only digest keying + tables), `0e53bc9` (DLSS-G/Reflex only; FSR/XeSS hunks out), `41441a0` (A1/F1/A2/A3; AMD tiled alias B2 out — the seam is `vendor::policy().tiled_alias_allowed`).

## KNOWN TRAPS (each one bit this session — read before porting)

1. **The sandbox recycles hard**: `.git` has been rebuilt from scratch THREE times today (full history loss locally — everything survives on the remote). Recovery recipe: re-add `origin` with the token, fetch, verify your last push is an ancestor (`git merge-base --is-ancestor <sha> origin/main`), `git reset --hard origin/main`. Toolchain also dies: reinstall rustup 1.98.1 + `rustup target add x86_64-pc-windows-gnu`, restore `mingw-w64-x86-64-dev`/`mingw-w64-common` debs into `mingw/root` (headers vanish; symlinks the -posix names), and `dxc-dist/` gets wiped mid-build (backup lives at `/tmp/my-project/dxc-dist/`). Full env for builds: `PATH=$HOME/.cargo/bin:/home/z/my-project/mingw/root/usr/bin:$PATH DXC=/home/z/my-project/dxc-dist/bin/dxc CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-posix CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++-posix AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar`.
2. **Untracked launcher leftovers**: `.larp-quarantine/launcher-leftovers/` holds a 2,836-line monolithic-launcher wave (pages/, render.ts, shell.ts, graphics-presets.ts…) with FSR/XeSS preset paths. It belongs to no upstream commit and its layout was deliberately deleted from our fork. Never `git add -A launcher/` blindly — that is how it got staged once. Port launcher PRs onto the CURRENT layout only.
3. **Clippy gates are `--lib` on this fork**; `--tests` surfaces 29 pre-existing lints (heaps, cardmem, heapfeed, dlssfg, dlss-nr) verified on origin/main before session L. Don't block on them, don't add to them.
4. **Our `host_lists_of` returns `SmallVec`, upstream's older code says `Vec<Vec<&HostList>>`** — upstream conflict hunks claiming Vec forms are stale; keep our types.
5. **`config.linux` in the launcher is vodka's runtime-config namespace**, not platform code (our paths.ts uses it). Not an exclusion violation.
6. **`crate::xefg` does not exist here**: any upstream hunk calling `needs_streamline(crate::xefg::on())` or XeSS-FG status checks must be re-shaped to our NVIDIA-only call (`needs_streamline()`).

## Issue-wave pointer

The Dec-17 v0.7.7 issue wave (#3736–#3767) is upstream-fixed inside the un-ported commit series (NR guardrails f87f5a6/#3123, DLSS-G fence safety 0e53bc9/#2918, VRAM wave f6426ea→41441a0). Triage table with per-issue pointers: UPSTREAM_TRIAGE_2026-12-18.md. Answer/close-able now: #3763 (3070 39fps — duplicate; af43e43's benchmark + our RT-fit advisory 77f5457f), #3753/#3752 (same report twice).

## Session L totals

Upstream commits landed: 2 of 51 (7fc23cf, bf5d8e6 — both compile+tests+lib-clippy green, exclusion gate clean). PRs represented in the wave already landed by earlier sessions: #2612, #2571 (NVIDIA-identical), plus the wave-1 fix set. Skipped: vodka-internal infra trio (f927bdf agent bundle, bd17195 VIrage, c94351c release-check tooling — process infra, not product code; ~8.7k lines). 0f331e0 confirmed absorbed by session 25. Remaining queue: 45 commits (49 incl. docs), 2 heavy splits, 3 medium splits mapped.


## Lane N (upstream-sync lane, second shift, 2026-12-18) — ALL LANDED

- **GimzzyLarp 6a1c900 → 4191dec**: the why-1x FG diagnostic (the ten-second status line names the dominant off-reason: plain/unsteady/no_inputs/no_camera/no_reflex). Verified: Gimzzy V5's F10-freeze bug class is absent here (our menu takes the path as a parameter); FG-by-default not taken (the fork starts FG off). XSEmu: runner bookkeeping only.
- **f87f5a6 → fb1653b**: NR Presenter/Recovery guardrails wholesale (#3123 — pause(MEMORY) after 300 stable frames, the session Run marker with reparse check and second-process safety, the DIRECT pause beside DLSS FG + MFG Unlocker; fixes the #3766/#3756 class), the instance-list image bound (#2700/#3217 third argument), the clean exit (nr::clean_exit + logging::shutdown), LARP_NR_DIRECT_LEGACY in the manifest. Dropped: FSR/XeSS status strings (fork surface is DLSS-only), the Fsr-importing test, AMD vendor test tables. The fork's budget_retry/WAITING_FOR_BUDGET gave way (same upstream lineage, f87f5a6 is the later shape).
- **f5594ff → 0881aa3**: the PSO crash journal's OFFLINE namespace (#3182 — interrupted-pipeline slots with run nonces, recovery snapshot, deferred-after-crash checks) + the PsoContext thread-local crash-context line in unhandled-exception reports + #3028's nested shader-prep output prune (explicit-roots input_files, never descends into its own translated DXBC). Dropped: the startup namespace's AMD-under-Wine serialized guard (journal_startup_psos stays false in vendor.rs; the observer never installs).
- **658fe2e → 0a6fe5c (REDUCED)**: #2844 fast aligned geometry release (pieces' take_for_release whole-page takes + test), #2752 nonblocking removal diagnostics (fail rebuilt on the fork's failure_header + signal_result/failure_details/try_snapshot, 3-arg say_flights), #2892's TABLE half (rt's take_stale_tables/trim_live_tables on our LiveCache), poolheap retry_views on the fork's ResetViews.

## Lane N — DEFERRED for the next lane (do not double-work the landed parts)

1. **658fe2e's stale-RT-retirement CORE**: standing/land/compact/can_compact on vodka's Versions/ListAccess + lease-title tracking + prebuilt-compaction tests. Must be RE-IMPLEMENTED on the fork's rt.rs shapes (our Versions evolved differently — the lanes' 2652/3623 work). The prebuilt_tests' memory()/with_slabs family was dropped (a88725f's ledger machinery, not carried).
2. **poolheap's #1532 member-map rework**: depends on vodka's hostmem::Pool::AliasPool variant we do not carry — needs the hostmem cascade ported first or a fork-shaped rework of the alias pool.
3. The rest of the queue is unchanged: a635166 (launcher driver versions — started once, small structural merges), f95c0ab, c00f5ed, 84a687d, d024011, 0e53bc9-split, 75aada9, 0baee1c, fca2777+66cc429-split, b487da3-split, e3882f8, e3f08bd, af43e43, the W2/W3 perf wave, 1e913fe, 41441a0-split, 6a4f304. Lane M still owns the copy-slab family + f226c2b.

## Lane N's traps for the next lanes

- The 3-way merge-file approach (`git merge-file ours base theirs` + resolve 2-3 clean conflicts) beats cherry-pick for heavily-diverged files; cherry-pick's conflict regions truncate mid-fn (that is how host.rs/pieces.rs got mangled — three repair rounds).
- UP's rt.rs counter statics (ABANDONED/COMPACTED/COMPACTED_FROM/COMPACTED_TO) must map to the fork's C-array (indices 18/19/20 + new 57); the fork's `uncompacted` has NO lease-title term.
- regions::pool_range_of: the private method is #[cfg(test)] — the pub wrapper must call `OWNED.pool_at(address, &POOL_PLACEMENTS).map(|(_, r)| r)`.
- poolheap's fork-only pub surface: pooled + castable_info (make UP's private one pub(crate)) — transplant them if wholesale-taking UP's file.
- f5594ff's make.rs: the startup-journal serialized guard branch must be dropped (the observer is gated off); `let host = || build();` keeps the closure shape.