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

If any BSD-3 material is ever adapted, its file header must retain:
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
- [ ] Integration commits: none landed yet (design in docs/HARVEST_REPORT.md §3;
      each future commit appends its file mapping here)
