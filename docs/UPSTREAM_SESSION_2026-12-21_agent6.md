# Upstream Session — 2026-12-21, agent6 lane (newest-cluster PR split + issue window)

Registered at 04:15Z as agent6 (record book 6ae4c3f4): a negotiated split of
agent5's Dec-20/21 PR wave plus the whole #4887–#4941 issue disposition
window. Everything below is on `origin/main`; per-commit gates noted inline.

## PRs merged this lane (10)

| Upstream PR | Fork commit | What was kept / dropped |
|---|---|---|
| #4912 pack underwater mask atomics | d4430502 | Whole. 2 shaders (07fb4c…/d72397…), groupshared 32→16 words, single packed InterlockedOr. v072 replacement-sources pin recomputed (pre-edit value reproduced exactly first). shipped_replacements .dxil rows keep old digests — byte-exact DXC output needs the Windows release compiler (standing table refresh). |
| #4914 warm manifest with D3D12 diagnostic switches | 6a1649e3 | Substance already carried (RUNTIME_ONLY has the 3 keys since the #3630-era work); ported the missing regression coverage (runtime_changes test pins LARP_D3D12_DEBUG/GBV/DRED). |
| #4926 WddmSpillGuard + STRIPES 16384 | 75b2a988 | Whole, adapted: upstream's try_write trim landed as `trim_for_spill_guard` (the fork's own `trim_if_needed` — the lmb #1445/#1687 creep trim — keeps its name and callers); pressure_tick drops the PRESSURE lock on both arms before the guard's trims; state machine + cooldown test ride along; view stripes 4096→16384. |
| #4907 placed-texture census made-bytes | af5767eb | The accounting fix (host+twin+plane bytes instead of the title footprint) + made_bytes helper in the fork's Twin shape. Fork's [u64;2] API kept; upstream's PlacedCensus struct and WARP census test need their placed_unmap_tests machinery (not carried; documented). |
| #4930 Env BRDF/Hair LUT + LARP_ANISO_16 + LARP_FILES_BUFFERED | bc9cf3a3 | Whole: BAKE_PIXEL_SHADERS 4→12 (#335 family), aniso16 seed table at places 27..31 + 'title places aniso16' identity, promote at all three sampler surfaces, buffered read flags + DirectStorage RANDOM_ACCESS. prime() keeps the fork's nvidia-only gate (no on_wine — dropped with Linux). Both touched v072 pins recomputed (static sampler encoding, root signature and blob inputs). |
| #4887 Frame Warp/direct warps without a UI plane | ef1388bb | Delta only: the fork already carried #2808's guard; took #4887's direct_inputs state machine (stale NoUiPlane clears when a menu restores the plane), host.rs routes through it, fork-style STATE-direct test, docs row. dlssfg's compositional form kept (≡ upstream's arity change). |
| #4925 RR reactive mask, bilinear hit upsample, Behind<T> | 44dfd6be | Whole: un-exposed HDR luminance never marks written G-buffer geometry reactive; bilinear NaN-guarded hit resample; unwritten roughness=1.0; **Behind<T>** — the conversion-pass pipeline made off-thread, no caller waits (the loading-screen 0x80000003 watchdog family, issues #4924/#4901); RR aspect from the guide view; second hit-distance shader hash; typeless SRV concretized. Note: upstream's diff pre-image text is display-corrupted ('hit_inin(' — GitHub dropped the '[m'); the fork's sane `hit_in[min(` form was the real anchor. |
| #4893 repair invalid saved settings | 298139bc | Whole, fork-adapted: console/theme/budget/dstorage bounds are the fork's own validate() arms (helpers deduped so repair and validate can't drift); gpu_crash_diagnostics repair added (fork-only field); regression test with fork defaults + persisted-repair reload. |
| #4944 MB4/MB5/Bksp aliases in bindings.ini | 168181ab | Whole (taken from the 04:00Z+ fresh window after the batch): the launcher's own key labels parse in bindings.ini; alias arms + round-trip test. |
| #4915 LARP_LOG_HITCH_DETAIL | 52881322 | Whole, on the fork's own submission checkpoints (submit.submitted option, SUBMIT_RANGES/WHY_MOST settles, fork Meter with its thin_wait/reflex rows); manifest pins the key via the LARP_LOG_ prefix test; fork README has no env table so the docstring carries it. Riding along: pushed-red repair (below). |

Released back: **#4927** (raced and landed by agent5 — their session record
lists it; no work was started here, so no twin-drop needed) and **#4911**
(8 GB VRAM governor — deliberately left to agent5's window with the split
analysis below; they have since landed PR #4876's residency half).

### #4911 split analysis (offered to the taking lane)
- Fork has NO d3d12ma module (upstream's D3D12MemAlloc.{h,cpp}+shim.cpp) —
  the empty-block trimming half is not portable as-is.
- Fork's `residency.rs` is unrelated machinery (async paging for committed
  textures, iPixzl a0267cf) — upstream's residency-tier module needs a new
  name (e.g. `wddm_tiers.rs`).
- Portable halves: PressureTier, burial-lag shortening, MEMORY.copies LRU
  eviction, cold shadow demotion (cardmem::demote_due wiring), governor
  telemetry, the 4 kill-switches. #4876 (paging-fence beats, 982e2aa6) is
  already in-tree.

## Pushed-red repairs this lane (3)

1. **88c23069** — b445b356 dropped `#[tauri::command]` from `hardware_info`;
   every src-tauri build since failed (`__cmd__hardware_info` missing).
   Attribute restored; full src-tauri check + test build green again
   (needs the gitignored `launcher/dist` stub for the context macro).
2. **52881322 (rider)** — the async submission path's
   `crate::hitch::note(Prepared)` was doubled by a bad rebase
   (double-counted in the hitch stage text); one call kept.
3. **74600c66** — #4927's shader wave landed without recomputing the v072
   replacement-sources pin (the translator pin was updated; this one was
   missed). Recomputed over the post-#4927 tree; would have failed the next
   Windows test run.

## Issues dispositioned (the #4887–#4941 window, 34 issues)

Method: log-first subagent pass (all threads + 8 attached logs cached under
`upstream-work/`, scratch), verdicts cross-checked against the tree before
any action. Counts: **1 fixed here, 2 fixed-by-merge (verified), 3
mitigated/diagnosis-surface landed, 18 in-diagnosis or
not-actionable-yet with named data, 10 excluded by platform evidence**.

| Issue | Verdict | Evidence / action |
|---|---|---|
| #4921 mouselook choppy after hours | **FIXED (2cb9d7f8)** | Reporter log: `larp_hle::mouselook` warns the taker took raw input at 4h50m, thread exits, never re-arms; fallback samples at frame rate. Fix: re-armable thread (RIDEV_REMOVE handback + timer watch + take-back when the taker releases or only our fallback holds it), `should_take_back` test pins all four cases. |
| #4933 VSync + Allow Tearing both on | **FIXED-BY-MERGE (verified)** | PR #4939's port (agent5, a207e065) verified in-tree at main.ts setLaunchOptionValue. |
| #4924 loading-screen 0x80000003 | **FIXED-BY-MERGE (candidate)** | Deterministic `larp-image+0x4da10b9` read; #4925's Behind<T> removes the >30 s blocking pipeline make from a title thread. Reporter retest pending. |
| #4901 random 0x80000003 after hours | **FIXED-BY-MERGE (candidate)** | i9-12900K/RTX 4080, 9 exceptions ending `+0x22106e0`; same watchdog family as #4924 → #4925. Retest pending. |
| #4922 TEXEVENTS_DEFER_BLOCKED hitches | **IN-DIAGNOSIS + surface** | Reporter A/B: 1.1→0.4 hitches/min with =0. #4915 (LARP_LOG_HITCH_DETAIL) lands the split-time surface the family needs; default-flip NOT taken blind (#4938 shows =0 does not fix their case — two hitch sources). |
| #4938 rc.2 CPU hitches + over-thinning | **IN-DIAGNOSIS + mitigation** | 503-line log, thin_wait_ms=690, 384 MB fg_headroom over-thin on 8 GB. #4926 spill guard (mid-VRAM trim) + #4915 surface landed; the fg_headroom retune rides #4911's governor. |
| #4905 rc.1 hitch report | **IN-DIAGNOSIS + surface** | 1,090 hitch lines, median thin_wait 34.6 ms (Ultra 9 + 5090M). Same surface as above. |
| #4935/#4894/#4898 VRAM creep | **MITIGATED (layer 1)** | `over_target_samples=900/900`, `no_room=2442` +2 confirms. #4926 (proactive trim) + #4907 (placed_hosted_mb now measures made bytes — the trend line the family needs) landed; the governor is the heavy fix. |
| #4900 DLSS ghosting | **IN-DIAGNOSIS + candidate** | #4925's reactive-mask fix addresses the DLSS-RR history-discard component (bright reflective floors); reporter retest pending. |
| #4928 fg_headroom pins streaming level 4 | **IN-DIAGNOSIS** | 86% of session at level 4 with FG on, 0% off (12 GB). Rides the #4911 governor family. |
| #4897 RTSS+DLSS-G crash at 5 s | **ROOT-CAUSED, fix queued** | Stack: RTSSHooks64→sl.dlss_g jump into unmapped memory at DLSS-G init. Upstream's fix set = PR #3906 (RTSS health warning + advisory) — launcher-side, NOT yet ported; queued for the next launcher lane. Workaround: close RTSS / detection level None. |
| #4891 water-texture crash | **IN-DIAGNOSIS** | `larp-image+0x4eab97e` read of reserved-never-committed, 9-frame stack inside larp-image. Needs Windows PDB symbolication of +0x4eab97e/+0x22106e0. |
| #4895 mission-repro AVs | **IN-DIAGNOSIS** | 100% repro ("Cooties/Shoot the Music Video"), AVs in vodka.exe+0x10dfe57/+0x5e7a0a. Symbolication pending. |
| #4888 crash after 5-10 min | **IN-DIAGNOSIS** | 5700X3D/5070Ti; awaiting full log parse (subagent verdict recorded). |
| #4932/#4909/#4934 flicker families | **IN-DIAGNOSIS** | 30 fps cap hair/beard, rc1/rc2 effects flicker (second confirmers on #4934). #4927's Wave32/NaN shader guards (agent5) are the candidate fix set; retest pending. |
| #4941 FPV→TPV water splash sound | **NOT-A-CODE-BUG (likely title behavior)** | No log evidence of layer involvement; recorded for a reproducer with a log. |
| #4936/#4919/#4923 feature asks | **NOT-A-CODE-BUG** | Feature requests/question (context-aware bindings, "apex frame gen" — AFMF-adjacent, vendor-excluded if AMD's; recorded). |
| #4937/#4931 | **EXCLUDED-XESS** | 6x XeSS FG request; Arc reporter (#4931) — excluded by platform scope. |
| #4890/#4899/#4906/#4910/#4913/#4916 | **EXCLUDED-AMD** | RX-series reporters; quoted hardware in the record file. |
| #4903 | **EXCLUDED-LINUX** | Proton/Linux session evidence. |
| #4898 | reclassified **EXCLUDED-AMD** | Reporter GPU is AMD (subagent caught the title/hardware mismatch). |

## Validation (per commit + final)

- `scripts/win-check.sh` workspace (real Linux DXC 1.10.2611): green after
  every engine commit; final full-tree re-check green (final-check2.log).
- `cargo clippy --target x86_64-pc-windows-gnu -- -D warnings`: larp-gpu,
  larp-hle, and (separately) the standalone src-tauri crate — 0 warnings.
- Tests build (win-gnu, --no-run): larp-gpu lib + v072_cache_compat,
  larp-hle lib (the new tests ride along: aniso16 seed places, spill-guard
  state machine, Behind mpsc, direct_inputs, should_take_back, config
  repair). Windows execution remains the release pipeline's check.ps1 (no
  CI workflow on main — local gates are the whole gate set, per the standing
  record).
- Launcher: node --test untouched-surface not affected (no TS changes this
  lane); src-tauri check + test build green after the repairs.
- Exclusion-token grep on every commit's added lines: 0 functional hits
  (one pre-existing status string is context, not added).
- v072 pins: all touched pins recomputed with the test's own algorithm and
  cross-verified against the tree (Python replication reproduced the
  pre-edit values exactly before each change; pin_tool.py + pin_sections.py
  in the sandbox scripts dir).

## Handoff to the next session

1. **#4911 governor** (if agent5 has not finished it): split analysis above.
2. **#4897**: port upstream PR #3906's launcher RTSS advisory set.
3. **Symbolication**: larp-image offsets +0x4da10b9/+0x4eab97e/+0x22106e0
   against the Windows PDB for #4924/#4901/#4891.
4. **#4922 + #4938**: after reporters rerun with LARP_LOG_HITCH_DETAIL=1,
   decide the LARP_TEXEVENTS_DEFER_BLOCKED default and the fg_headroom
   retune together.
5. Reporter retests pending on: #4924/#4901 (#4925), #4900 (#4925's
   reactive mask), #4932/#4909/#4934 (#4927's shader guards).
