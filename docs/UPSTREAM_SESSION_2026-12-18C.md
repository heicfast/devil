# Session 31 — 2026-12-18 (launcher-queue lane, post-recycle rebuild)

Sandbox recycled hard again (fourth time today per the record book). Full toolchain rebuilt from the record-book recipe: rustup 1.98.1 + x86_64-pc-windows-gnu target, mingw via Debian debs (gcc/g++-posix 12.2.0, binutils 2.44, mingw-w64-common/-dev 12.0.0-5) extracted to /home/z/my-project/mingw/root with -posix symlinks, Linux DXC 1.8.2502 (official tarball) at /home/z/my-project/dxc-dist. Baseline on remote HEAD d415d68: workspace windows-gnu --tests green in 4m36s.

## Landed (this lane)

1. **a635166 — per-adapter GPU driver versions (vodka feat)**: ported in full (6bed26b: Hardware driver/driver_version/additional_adapters, startup_gpu_lines, facts-bar chip, round-trip + driver_versions tests) — then RACED: the parallel launcher lane landed their own port (2c5d686) mid-session. My rebase dropped mine per the protocol; their implementation stands. **Their port was incomplete and defective — repaired in 4e060bd** (see below).
2. **c00f5ed — updater GET retry + live HAGS (#2283, #3192) → 7417710 (rebased)**: retry_interrupted_get (one 250 ms-backed-off retry for reset/aborted/broken-pipe connections, walking reqwest/hyper source chains) on the two idempotent GETs; HAGS asked of the driver itself (D3DKMTOpenAdapterFromLuid + QueryAdapterInfo WDDM 2.7 caps, closed after) — Enabled/Disabled/Unsupported/Unavailable with the registry fallback, the "enabled in settings but still inactive on this card, restart Windows" message class (the exact #3192 reporter confusion), 4 new keys in all 13 locales.
3. **84a687d — shader preparation wording (13 locales) → 9f3580e**: 'Translating shaders · {0} / {1}' → 'Preparing shaders · {0} / {1}' (translations preserved under the new key), hide-toggle label/description swapped, unused plain key dropped like upstream.
4. **d024011 — mip bias default + decoration shift + stream budget + 6 GB guidance → 9b56905**: 'Default (off)' placeholder + sharpening guidance; stream budget can-only-lower + 12–24 GB leave-blank; decoration_resolution_shift finally names its steps in the UI (0 (Full resolution)…3 (One eighth), restart note; engine setting existed since base); the below-8 GB minimum honest reason when every trim is exhausted (Rust + TS twins, 7.5 GiB exemption for nominal 8 GB cards).
5. **0f3cfc6's machinery (#2623 sidecar hardening) + the racing lane's half-port completed → 4e060bd (CI-red repair)**: their 2c5d686 bundled 0f3cfc6's migration TESTS without the machinery — the tree had phantom types (SelectedRuntime/SidecarRepair never defined) and Hardware derived Serialize only while its own round-trip test deserializes (launcher --tests red). Completed: SelectedRuntime (paired vs the installed vodka.exe's VODKA-BUILD-ID, read by updater's installed_build_id — 536a173), SidecarRepair, shader_fingerprint_with, only_bundled_members, the checked restore (missing declarations restored ONLY for this launcher's own runtime into this release's pack; other runtimes/packs left untouched with a naming note). Also a635166's halves their port dropped: startup_gpu_lines + launch-notes print + facts-bar chip + types.ts driver?; and their port's defects, upstream-faithful: additional adapters decode with their REAL vendor (was hardcoded 0x10de — an Intel iGPU secondary would have shown an NVIDIA marketing number), and the NVIDIA tail decodes only when the five-digit scheme fits (c%10≠0, d≤9999, high word present).
6. **0acccbb — fmt hygiene**: rustfmt over the drifted files the lanes landed (workspace-wide, zero content change; a stray needless_borrow lint in bundled_shader_fingerprint fixed).

## Racing reconciliation

The racing lane pushed a635166 (theirs), f95c0ab (SplitMix64), f87f5a6, f5594ff's split, 6a1c900, fa3c0a6 + the newest-hour issue trio (#3802/#3817/#3825) while this lane worked. My a635166 dropped as duplicate (divergence documented here + in the commit); c00f5ed/84a687d/d024011 verified NOT on remote (signature greps zero) and landed as the unique work. Two merge conflicts resolved manually (the fingerprint bin's borrow fix; the localization test insertion), one silent semantic drop caught (startup_gpu_lines print absent post-rebase → restored in the repair commit).

## Gates

Workspace windows-gnu --tests EXIT 0 (with real Linux DXC). Launcher: cargo check --tests clean, clippy --all-targets -D warnings clean, tsc 0, node 127/127 (up from 124: +facts-bar driver chip, +texture-controls 13-locale sweep, +shader-progress sweep, +minimum-VRAM-advice matrix). Excluded-token gate: zero hits in all commits (the five pre-existing negative-test fixtures reflowed by fmt documented in the commit message).

## Totals

+4 ports this lane (c00f5ed [#2283+#3192], 84a687d, d024011, 0f3cfc6-machinery [#2623 shared with the racing lane's tests]); +3 issue-class (#2283, #3192, #2623's family). Running: **108 / 200 PRs, 1,348 / 100 issues.**

## Next lane queue (unchanged from the record book + this session's notes)

1. The v0.7.7 perf wave: 2b49376 (AVX2+FMA DSP convolver — Intel priority), fcffdc1 (XMA bit reservoir), a88725f (RT BLAS compaction + 4 MiB RT slabs), 658fe2e, d9ea23e, 2475487 (B1 ZLIB dstorage store), b96831a/907360f/7b81822 (B-series), 8a34cee/c4a948a/75441f2/294efd7/ae5890b/2898e85/5ebf5bc/6cf4b1b (Wave 2 draw + G-series).
2. 0e53bc9 split (DLSS-G fence safety + Reflex recovery + fenced Frame Warp in; FSR/XeSS out — the record book's divergence map).
3. larpcity perf-mine large items: 4321006be mip waves, 336c19069 checksum coalesce, 287220940 keep-compute, 1aefb0298 MMCSS, c68ecc2ff RT batch reads.
4. 75aada9 (input/audio #2812/#1994/#1020), 0baee1c (Photo Mode #1756 split), e3882f8 (launcher profiles #521), e3f08bd (parallel manifest workers).
5. P1 issues: #6366, #6361, #3255, #3544, #3111, #2782.
