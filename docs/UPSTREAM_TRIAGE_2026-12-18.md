# Upstream Triage — 2026-12-18 (session L, latest-wave-first per the operator's directive)

Source: GitHub API, `skuza-oss/vodka` open PRs + issues, sorted newest-first, fetched 2026-12-18.
Fork: `heicfast/devil` at `ec8c501`. Port state: 2 of the 51-commit v0.7.7 wave landed (7fc23cf→f931508, bf5d8e6→ec8c501).

**The wave-defining fact:** the newest issues and PRs are all against vodka's v0.7.7 runtime. Our fork has NOT ported v0.7.7 yet (49 commits of the wave remain). For most of the newest issues, the fix upstream shipped IS inside that un-ported commit series — so the fastest honest fix for our fork is finishing the port (each commit is pre-validated upstream), not patching our pre-port tree and then re-conflicting with the port.

## Open PRs (newest first, classification + action)

| PR | Title (short) | Class | Action for our fork |
|---|---|---|---|
| #3758 | copy-slab slots 64K→4K tight alignment | ELIGIBLE-GENERAL | Port after the VRAM wave (needs f6426ea/7132b81 context) |
| #3751 | PS5 Pro console profile + monitor-native preset | ELIGIBLE-GENERAL | Launcher port; verify vs our presets surface |
| #3748 | tighten <10GiB heaps, lazy depth-UAV twins | ELIGIBLE-GENERAL | VRAM wave tail; port after 7132b81 |
| #3744 | SAPI 5 Speak Screen narration | ELIGIBLE-GENERAL | Windows accessibility; self-contained |
| #3741 | retire sharpening + Frame Warp textures when disabled | ELIGIBLE-NVIDIA | Our sharpen/framewarp paths — port directly |
| #3738 | PS5 Pro quality profile script | ELIGIBLE-GENERAL | scripts/ only; trivial |
| #3734 | compare saved profiles before Linux fills automatic paths | ELIGIBLE-GENERAL | Careful: "Linux" here = vodka's linux-config namespace (we carry it as `config.linux` — runtime section, not platform code) |
| #3731 | Ham/v0.7.6 integration | INVESTIGATE | Branch integration PR; likely a v0.7.6 backport bundle — diff against what we already have before taking anything |
| #3730 | HAM Lite backup (v0.7.6) | INVESTIGATE | Same — likely duplicate content of #3731 |
| #3728 | recheck Frame Warp before Trim-to-fit downgrades | ELIGIBLE-GENERAL | We HAVE Trim-to-fit (b90fa72) — port the recheck onto ours |
| #3727 | reject 16-bit PNGs in visual comparison | ELIGIBLE-GENERAL | tools/; standalone |
| #3726 | DLSS-G status log: recent 1x counts + focus | ELIGIBLE-NVIDIA | dlssfg logging; port directly |
| #3724 | suppress SC_SCREENSAVE / SC_MONITORPOWER (#3712) | ELIGIBLE-GENERAL | HLE window_proc; standalone |
| #3723 | Hungarian (hu) launcher translation | ELIGIBLE-GENERAL | Locale add; 13→14 locales |
| #3720 | show what Auto resolves to (#3498) | ELIGIBLE-GENERAL | Launcher UX |
| #3717 | WorkoutTriggers = soft ramp (#3694) | ELIGIBLE-GENERAL | Input; standalone |
| #3716 | dispatch vs post-resume gaps in deferred-list traces | ELIGIBLE-GENERAL | Diagnostics; pairs with #3761 |
| #3715 | copy partial texture runs once per row | ELIGIBLE-GENERAL | formats perf; standalone |
| #3714 | pause UI animations while game runs unfocused | ELIGIBLE-GENERAL | Launcher |
| #3710 | driver shader caches' size in PC Setup | ELIGIBLE-GENERAL | Launcher; pairs with #3755/#3749 |
| #3707 | guest calls vs native queue batches metrics | ELIGIBLE-GENERAL | Opt-in diagnostics |
| #3706 | world-relative times in scripted gamepad input | ELIGIBLE-GENERAL | Input tooling |
| #3702 | keep two wheel notches apart after late poll | ELIGIBLE-GENERAL | Input |
| #3699 | pending bottom levels, hit instance read (Radeon…) | MIXED — LANDED | Our fork ported the split on 2026-12-17 (4bf8d9e); the Radeon-exclusive remainder stays out |
| #3698 | NaN title MipLODBias normalised | LANDED | Lanes' 1e7b731 + repair 0592487 |
| #3695 | full DualSense effects stack | ELIGIBLE-GENERAL | Input; large but self-contained |
| #3693 | GPU residency + allocator pool diagnostics | ELIGIBLE-GENERAL | Diagnostics |
| #3692 | mods: retry failed plugin host | ELIGIBLE-GENERAL | mods loader |
| #3691 | even FG pacing + LARP_RT_FORCE override | ELIGIBLE-NVIDIA | 387-line redesign; the deferred #3691 — port when the FG surface is stable |
| #3690 | Radeon RX 9000 cautious defaults | EXCLUDED-AMD | Skip |

## Open issues (newest first)

| Issue | Title (short) | Class | Root-cause pointer / action |
|---|---|---|---|
| #3767 | DLSS FG horizontal jitter (power lines, fences) | ELIGIBLE-NVIDIA | v0.7.7-tied: 0e53bc9's DLSS-G fence safety + deferred retirement is upstream's fix family — the port queue first; then verify on our FG path |
| #3766 | NR (DLSS 5) conflicts with DLSS FG | ELIGIBLE-NVIDIA | v0.7.7-tied: NR session/VRAM/direct guardrails (f87f5a6 #3123) — port queue |
| #3765 | dismiss MSI Afterburner warning | ELIGIBLE-GENERAL | Launcher UX option |
| #3764 | place-once views vs shadow copies (8 GB) | ELIGIBLE-GENERAL | Design discussion; ties to #3679/#3686 already landed |
| #3763 | 39 fps on RTX 3070? | DUPLICATE | Upstream's verified 3070 benchmark is af43e43; our RT-fit advisory landed (77f5457f) — answer + close with links |
| #3761 | streaming issues — expose Deferred Lists/Compaction | ELIGIBLE-GENERAL | v0.7.7-tied: the VRAM wave (f6426ea→41441a0) IS the upstream fix; knobs after port |
| #3760 | Fully Catered mission crash | ELIGIBLE-GENERAL | Needs logs; mission-scoped |
| #3759 | slow distant roads/objects | ELIGIBLE-GENERAL | Perf; ties to mip/LOD work |
| #3757 | indoor lighting: bloom, crushed blacks | ELIGIBLE-SHADER | Shader fidelity; needs frames |
| #3756 | openNR + FG 4x + MFG hang (0x887A0006) | ELIGIBLE-NVIDIA | v0.7.7-tied: NR guardrails + FG pacing (#3691) — port queue |
| #3755 | false-positive "shader replacements: fix needed" | ELIGIBLE-GENERAL | Launcher check; pairs with #3749/#3710 |
| #3754 | map open → 5 fps | ELIGIBLE-GENERAL | Perf; likely streaming/map-path |
| #3753 + #3752 | CPU 100% (×2, same report) | ELIGIBLE-GENERAL | Duplicate pair; one thread, both closed by one fix |
| #3750 | extreme stuttering | ELIGIBLE-GENERAL | Needs config + logs |
| #3749 | shader-replacement files differ from bundled | ELIGIBLE-GENERAL | Launcher packaging check |
| #3747 | RTX 5070 black blocks on chrome/mirror | ELIGIBLE-NVIDIA | Blackwell RT; may tie to shadow_od (landed in ec8c501) — verify |
| #3746 | VRAM grows gradually | ELIGIBLE-GENERAL | v0.7.7-tied: VRAM wave fixes this class |
| #3745 | ViceHook section on Mods page | QUESTION | Feature request; needs scoping |
| #3743 | stutter, audio too, 1% at 700 ms | ELIGIBLE-GENERAL | Needs logs |
| #3742 + #3740 | CTD 0x887A0005 / device hung 06 | ELIGIBLE-GENERAL | Crash pair; logs requested — download + symbolicate when attached |
| #3737 | Apex NR FG files for launcher | QUESTION | NVIDIA packaging question |
| #3736 | crash at end of Audacity questline | ELIGIBLE-GENERAL | Needs logs |

## The continuation queue (for the parallel lanes — do NOT double-work)

Landed this session: `7fc23cf`→`f931508`, `bf5d8e6`→`ec8c501`. The remaining 49 upstream commits in **upstream order** (oldest first), with the split each needs. Signatures tested against our tree on 2026-12-18 — all listed are absent (un-ported) unless noted:

1. `a635166` launcher per-adapter driver versions — ELIGIBLE, clean
2. `f95c0ab` SplitMix64 texture-reader sharding (RDNA #99) + lock-free paged RangeSet — MIXED-LIGHT: the fix is vendor-neutral (sharding + RangeSet); drop any RDNA-gated default, keep the mechanism
3. `84a687d` shader-prep wording 13 locales — ELIGIBLE, launcher locales
4. `c00f5ed` updater GET retry (#2283) + HAGS detection (#3192) — ELIGIBLE
5. `a88725f` wait-free prebuilt RT BLAS compaction + RT ledger + 4MiB RT slabs — ELIGIBLE
6. `9ae1b88` cache-aware startup banner, mip footprint gate, descriptor/staging leaks (#2886, #2855) — ELIGIBLE
7. `d024011` mip bias wording, budgets, 6GB guidance — ELIGIBLE
8. `0e53bc9` absolute frame-cap deadlines, FSR/DLSS-G fence safety (#2918), XeSS/XeFG/Reflex recovery, fenced Frame Warp — **SPLIT: DLSS-G fence safety + Reflex recovery + Frame Warp only; FSR + XeSS/XeFG hunks out**
9. `f5377c8` secondary sampler mip bias (#1099), texture watch, split upload reservations (#3009), copy-slab bins (#2008) — ELIGIBLE
10. `f226c2b` async close worker, CBV scratch revalidation (#2469), burst promotion (#2737), trims, driver logging — ELIGIBLE (vendor:: refs ×2 — land after ec8c501 ✓)
11. `75aada9` stick sensitivity/curves (#2812), swapped mouse buttons (#1994), XMA quant step (#1020) — ELIGIBLE
12. `658fe2e` stale RT retirement (#2892), AliasPool retention (#1532), aligned geometry release (#2844), nonblocking removal diagnostics (#2752) — ELIGIBLE
13. `f87f5a6` native 1440p crash (#2451), P11 splits opt-in (#2696/#2862), NR guardrails (#3123), LOD-2 guard — ELIGIBLE (vendor:: ×1 — resolves via ec8c501's policy)
14. `d494eb0` grouped DirectStorage scans, off-lock inflate eviction + OOM retry, XMem clear, write batching (#2826) — ELIGIBLE
15. `f5594ff` nested shader-prep skip (#3028), PSO crash journal (#3182) — ELIGIBLE (vendor:: ×1)
16. `0baee1c` Photo Mode PNG export (#1756), non-16:9 pitch (RDNA #118), barrier holds, saturating bounds — MIXED-LIGHT: keep PNG export + bounds; check the pitch fix is neutral
17. `fca2777` TranslatorPolicy + EffectiveSettings + per-profile digest keying — **SPLIT: NVIDIA profiles only** (vendor:: ×11)
18. `b487da3` Wave32 lane mask (#2573), AMD glass rule, join-edges, loop_exit/uniform_first_lane, pixel discard dedup (#2512), root overflow (#2810), water lighting (#2585) — **HEAVY SPLIT: Wave32 + glass out; the neutral shader passes (discard dedup, root overflow, join-edges if neutral, water lighting) need case-by-case review against our larp-shader**
19. `e3882f8` named & shareable settings profiles (#521) — ELIGIBLE; **NOTE: a stale monolithic-launcher copy of this surface is quarantined in `.larp-quarantine/launcher-leftovers/` (2,836 lines with FSR/XeSS paths — do NOT restore it; port onto our current launcher layout)**
20. `f9fbdc7` v0.7.7 version bump + CHANGELOG — ELIGIBLE (provenance)
21. `e3f08bd` shader-manifest --check parallel workers — ELIGIBLE
22. `66cc429` 5-profile v0.7.7 digest tables (25,904 programs) — **SPLIT: our NVIDIA-only profile subset; re-pin cache_compat tests to what we embed**
23. `af43e43` RTX 3070 verified benchmark in CHANGELOG — ELIGIBLE (docs)
24. `d0ac26f` indirect card budgets, u64::MAX fence sentinel, PENDING lock split — ELIGIBLE
25. `976bcc1` defer heap-pass wait, bound entry lock, bind streamline, placed SRVs — ELIGIBLE
26. `d9ea23e` HeapScatter harden, zero-gap heapfeed, single drain (B2) — ELIGIBLE
27. `2475487` plain-ZLIB dstorage store, 8GiB cap, libdeflate uninit, burst prio (B1) — ELIGIBLE
28. `b96831a` short-circuit empty state-only thin lists (B5) — ELIGIBLE
29. `907360f` 8KiB L1 StagedMemo + table_const_raw_srv cache (B3) — ELIGIBLE
30. `7b81822` descriptor remake batching + SRV dedup heap (B4) — ELIGIBLE
31. `8a34cee` B7 zero-vzeroupper safecopy, batched descriptor reads, hashed stripes (Wave 2 Lane 1) — ELIGIBLE (Intel CPU relevant: vzeroupper!)
32. `c4a948a` defer mips::sent lock-free (G3) — ELIGIBLE
33. `75441f2` adaptive sendprep splitting, taken_epoch, masks (Wave 2 Lane 3A) — ELIGIBLE
34. `fcffdc1` 64-bit XMA bit reservoir, SIMD to_i16, two-slice copy (W3-3) — ELIGIBLE (Intel CPU: SIMD)
35. `294efd7` async-compute overlap (G1), CopyBatch/CardClock (G2), Bind trim (G5), epochs (W2-2C) — ELIGIBLE
36. `ae5890b` #3350 Sent bitmask + batched stand/read_entry/TransientTableCache — ELIGIBLE
37. `2b49376` AVX2+FMA DSP convolver/FFT (W3-2) + larp-opus RTCD/AVX2 (W3-4) — ELIGIBLE-INTEL (one of the biggest Intel-CPU wins in the wave)
38. `2898e85` lazy spare_list recycling, COM retain dedup, barrier coalescing (G4) — ELIGIBLE
39. `5ebf5bc` raw_at_fast, held_raw_bufs, fed_table_srv_cache, FlatBundleCache, BundleRecordCache (W2 draw part 2) — ELIGIBLE
40. `6cf4b1b` two-window cold Bind trim during allocation cooldown — ELIGIBLE
41. `f6426ea` 4MiB producer-segregated copy slabs, GPU zero-fill, per-bin Bind cap — ELIGIBLE
42. `7132b81` 16MiB Geometry tile heaps, 32MiB small card heaps, sparse unmap, pager shrink (#3521) — ELIGIBLE
43. `1e913fe` opt-in pgo-flush feature — ELIGIBLE (build)
44. `41441a0` A1/F1/A2/A3 + AMD tiled alias (B2) — **SPLIT: A1/F1/A2/A3 only; B2 (AMD tiled alias) out — the `tiled_alias_allowed` policy field from ec8c501 is the seam**
45. `6a4f304` v0.7.7 changelog notes update — ELIGIBLE (docs, port after the wave)

Plus PRs newer than the wave (#3758…#3692 above) — port after the corresponding wave commits.

## Validation gates used (unchanged from the fork's standard)
`scripts/win-check.sh` (compile + tests, 0 errors), clippy `--lib -D warnings` (0), launcher suite (npm test), excluded-token grep on added lines (functional hits must be 0; classification/doc/test mentions allowed with rationale). Pre-existing test-surface lint debt in heaps/cardmem/heapfeed/dlssfg/dlss-nr (29 hits, verified present on origin/main before this session) is documented and out of scope unless a lane adopts it.
