# PROVENANCE — Third-Party Derived Work

Every file adapted from another repository carries an in-file provenance
header of this form:

```
// Adapted from <repo> @ <commit> (<license>), <short what-changed>.
// Upstream: https://github.com/<org>/<repo>
```

## Audited upstreams (Session 4, 2026-12-15)

| Upstream | Commit pinned | License | Use |
|---|---|---|---|
| github.com/iceboerg00/larp-amd | `3b762b79156dc5cef91aef785ef18b902bef998b` (2026-12-13) | GPL-3.0-or-later | Same lineage as this project; planned: `pipeline/make.rs::wait_for_commit`, `hitch.rs`, `frametimes.rs`, `sysreport.rs`, `vramtrace.rs`, bcpack test corpus |
| github.com/larpcity/larp | `7a30928fcf80f3859397f3859732f37f228fcd21` (2026-12-15) | GPL-3.0-or-later | Same lineage; planned: `apu.rs` Opus rate-convert (`Converter`), `xma.rs` `Carry`/`resume` + `audio.rs` carry marker scheme, shader variant build matrix, `pipeline/catalog.rs` |
| github.com/VGLALALA/vodka-rdna | `20b03d55a2f4e34706585714f9836d8be279c4a4` (2026-12-14) | GPL-3.0-or-later | VODKA v0.6.1 sibling; planned: `larp-loader/src/crash.rs` minidumps/module list, `sampler.rs::title_bias` (from SousaTrashBin/larp 6827d49) + `mip_bias.rs` guard, `cardmem.rs` telemetry keys, `xmem.rs` warn log |
| github.com/xenia-canary/xenia-canary | `ff7fc3b382b48da56b06a448fcbfdfa4f0dfc7af` (2026-12-13) | BSD-3-Clause | **Reference only — not integrated** (Xbox 360 / Xenos; wrong console generation for this project) |
| github.com/xenia-project/xenia | `95a5c3ee250f80c3b9d139658649d9ffb6db3eec` (2026-02-18) | BSD-3-Clause | **Reference only — not integrated** (same reason) |
| github.com/microsoft/DirectXTex | `ae4370c788f4cd52b347eba30912ab255cfc90ec` (2026-12-14) | MIT | **Reference only — not integrated** (its code works on standard DDS block formats; our `bcpack` decodes BCPack streams — different format family, no comparable interface). `BC.h` is the canonical reference should a standard-block path ever land. License kept: `THIRD_PARTY_LICENSES/MIT-DirectXTex.txt` |
| github.com/libretro/common-shaders | `9c0d839a19651dffc9898da7673574a20fb39415` (2026-04-11) | **none — no repository license** | **Re-implement-only** ("Copyrights are held by the respective authors"); nothing copied, nothing will be |

## Integrated files (Session 5, commits on main)

| Commit | File(s) | Upstream | License | What was adapted |
|---|---|---|---|---|
| `9fd7f89` | `crates/larp-hle/src/modules/apu.rs` | larpcity/larp @ `7a30928f` | GPL-3.0-or-later | Rate-conversion processing kinds: `Converter` (linear pitch resampler, unity fast path, lazy compaction), `Stream::convert` whole-output logic, connect-time chunk validation, `RESET_DECODER` option; reworked onto this port's asynchronous Slot/worker architecture and `Decoder` enum |
| `ab184f3` | `crates/larp-formats/src/xma.rs`, `crates/larp-hle/src/modules/audio.rs` | larpcity/larp @ `7a30928f` | GPL-3.0-or-later | `Carry` + `Decoder::carry`/`resume`; `save_carry`/`resume_carry` with the VXO2 marker scheme; `HeapSlice` rebuilt on this port's heap; wired into `enable()` and the out-of-input path |
| `381cfae` | `crates/larp-gpu/src/pipeline/make.rs` | iceboerg00/larp-amd @ `3b762b7` (spelling vodka's `5120b1b`) | GPL-3.0-or-later | `wait_for_commit` low-commit guard: workers past the first two wait under 4 GiB commit headroom until 6 GiB, checked every 16th pipeline |
| `0514347` | `crates/larp-loader/src/crash.rs` | VGLALALA/vodka-rdna @ `20b03d5` | GPL-3.0-or-later | `write_minidump` (dbghelp `MiniDumpWriteDump`, dynamically loaded) + `loaded_modules_summary` (non-core module list) into file reports |

If any BSD-3 material (xenia) is ever adapted, its file header must retain:
`Copyright (c) 2015, Ben Vanik. All rights reserved.` plus the full
3-clause notice from `THIRD_PARTY_LICENSES/BSD-3-Clause-xenia.txt`.

## Rules applied
- No game assets, compiled shader packs (DXIL/CSO), or reverse-engineered
  title binaries were taken from any source — in-tree GPL `.hlsl` text only.
- XCL (GPL-2.0-only) is reference-only; never copy into this GPL-3 tree.
- All three larp-family repos verified to carry complete GPL-3.0-or-later
  LICENSE files before classification; direct adaptation is license-compliant.
- AMD/RADV, Linux/Wine/Proton, FSR/XeSS and Intel-Battlemage-specific code is
  excluded by the project's hard platform scope (see docs/HARVEST_REPORT.md §2).

## Status
- [x] Upstream commits pinned (above)
- [x] License texts collected in `THIRD_PARTY_LICENSES/`
- [x] Integration commits landed on main: `9fd7f89` (apu rate conversion),
      `ab184f3` (xma carry), `381cfae` (wait_for_commit), `0514347`
      (crash minidumps) — provenance recorded above and in each commit
- [ ] `title_bias` (sampler word 12, vodka-rdna via SousaTrashBin/larp
      `6827d49`) + `mip_bias.rs` guard: designed, gated on hardware visual
      validation
- [ ] Next candidates from §2 of the harvest report: shader-variant build
      matrix, `pipeline/catalog.rs` mmap, diagnostics batch
      (`hitch.rs`, `frametimes.rs`, `sysreport.rs`, `vramtrace.rs`,
      cardmem keys, xmem warn log)
