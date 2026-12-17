# Session (post-recycle #4) — v0.7.7 wave continuation + gimzzy/xsemu survey

Environment: fourth full recycle; rebuilt from the /tmp mirror + apt (mingw headers, x86_64-w64-mingw32 lib tree, clang runtime symlinks, gcc-14-posix runtime libs — the linker repair recipe is now: restore root/x86_64-w64-mingw32 from mirror, symlink libclang_rt.builtins.a into lib/clang/23/lib/x86_64-w64-windows-gnu/, copy libgcc*.a from the gcc-mingw-w64-x86-64-posix deb into root/x86_64-w64-mingw32/lib/).

## Landed this session (both rebased over the racing lanes' pushes)

1. **2c5d686 — vodka a635166 ported** (per-adapter GPU driver versions): Hardware gains driver/driver_version/additional_adapters; every DXGI adapter enumerated with its own UMD version (CheckInterfaceSupport), NVIDIA tail as the legacy label. Adapted to our self-contained detect() (no upstream platform module tree — the fork's f19b15b deleted the Linux surface and diagnostics.rs; their upstream-side test updates dropped with the module). tsc + check + clippy clean; exclusion gate 0.
2. **93ec981 — GimzzyLarp fa3c0a6's cull exception ported** (tree/visibility culls take no lane pairs, as in V4.8.1): trees and objects flickered at speed with paired console lanes. Adapted: our tree governs the three hashes through lowering lists (not by-hash rules), so the gate sits at emit's LanePairs consult; LARP_CULL_PAIRS=1 keeps the pairs. Table test + all gates clean.

## Surveys (the two new repos)

- **GimzzyLarp V5 wave** (git.gtahub.st/gimzzy/GimzzyLarp): 6a1c900's FG line already ported by a lane (4191dec); c8ea0dc/e6ab125/331359d/1fe93d3/00ab1fc/48e884b/39dd3c0 all previously ported (grep evidence). The V5 wave's remaining substance: 4da0dae (Streamline-FG-by-default — a *default flip*, needs the visual retest class; deferred with #2185's flip), 34d8446 (F10 Settings freeze hotfix — v5's gmenu.rs is gimzzy's own settings tree, our gmenu differs; the one-line fix's premise (a missing row) doesn't map), fa3c0a6's early-settings half (needs Target::Switch + layer_value graft — queued as the fa3c0a6 remainder), 5e859d6 (launch.ps1 play.log — their launcher script, not ours).
- **XSEmu** (zortos293): a launcher/runner-manager lineage, not a translation core peer (its core/ is a young from-scratch rebuild; the two prior cores were removed). Its catalog pins vodka v0.7.5, larp-GIMZZY V4.8 — it consumes what we port. The core's two recent memory/warm-up ideas (e0244fcc commit-on-use, 09c7ad18 present-first warm-up) are already in our tree through other lineages (xmem's late-commit tests, pipeline warmup). Nothing to port; the catalog is useful cross-reference for community runner versions.

## Queue for the next lane (updated)

- vodka wave remainder in upstream order: 84a687d (shader-prep wording), c00f5ed (updater retry + HAGS — verify our updater's state), d024011 (mip-bias/default guidance), then the heavy splits per the recordbook (b487da3, fca2777+66cc429, 0e53bc9, 41441a0 minus B2). d494eb0 stays claimed by Lane M.
- fa3c0a6 remainder: the early-settings-in-apply graft (Target::Switch + layer_value + run.rs loop).
