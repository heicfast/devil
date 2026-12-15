# Upstream Triage — 2026-12-15 (skuza-oss/vodka)

First-pass classification of all open upstream items at session start:
**678 open PRs** and **1960 open issues** (issue count excludes PRs).

Scope rules: Intel CPU / NVIDIA GPU / Windows supported; AMD GPUs,
Intel Arc/XeSS, Linux/Wayland/X11/Mesa, BSD/macOS excluded. MIXED
items are split manually in Phase 2 — only eligible hunks are taken.

## Category summary

| Category | PRs | Issues |
|---|---|---|
| EXCLUDED-AMD | 49 | 297 |
| EXCLUDED-LINUX | 13 | 75 |
| EXCLUDED-XESS | 2 | 20 |
| ELIGIBLE-NVIDIA | 156 | 809 |
| ELIGIBLE-INTEL | 0 | 0 |
| ELIGIBLE-GENERAL | 110 | 263 |
| ELIGIBLE-SHADER | 166 | 196 |
| MIXED | 182 | 300 |
| **total** | **678** | **1960** |

## Ranked eligible + mixed PRs (Phase 2 queue)

| # | Item | Category | Priority | Matched | Labels |
|---|---|---|---|---|---|
| 312 | Port LARP-RT ray-traced shadow and full-resolution reflection fixes | ELIGIBLE-SHADER | P1-crash/stability | fixes, regression, settings, shaders, visual |  |
| 366 | Complete Chinese localization for launcher and in-game overlays | ELIGIBLE-SHADER | P1-crash/stability | fixes, launcher, pipeline, rendered, settings, shader |  |
| 368 | ultrawide: grow the Series X back-buffer pool at non-4K outputs (#299) | ELIGIBLE-GENERAL | P1-crash/stability | crash, failed, fixes |  |
| 381 | gpu: GTX 10 (Pascal) support — mesh shader emulation, indirect-light stand-in, RT-miss and SM 6.0 lowering | MIXED | P1-crash/stability | amd, dlss, draw, failing, fsr, gtx |  |
| 383 | gpu: MVFG frame generation for any card, turn reset, and GTX 10 runtime settings (stacked on #381) | MIXED | P1-crash/stability | crashes, dlss, fsr, gtx, pipeline, settings |  |
| 411 | gpu: launcher option for DRED and a readable device-removed report (#333) | ELIGIBLE-GENERAL | P1-crash/stability | config, crash, launcher |  |
| 415 | launcher: PC Setup check for the DXR ray-tracing tier (#228) | ELIGIBLE-NVIDIA | P1-crash/stability | asserts, fix, gtx, launcher, render, rtx |  |
| 426 | launcher: optional Defender exclusion for the shader cache in PC Setup | ELIGIBLE-SHADER | P1-crash/stability | config, crash, launcher, shader |  |
| 427 | hooks: patch the Series S heap and page rows the Ultrawide toggle already grew (#299 follow-up) | ELIGIBLE-SHADER | P1-crash/stability | crash, fails, fix, rendering |  |
| 432 | perf(gpu): lock-free titleviews::shown, view-level alias index, and release safecopy step elision (port larp # | ELIGIBLE-GENERAL | P1-crash/stability | fix, memory, panic |  |
| 453 | gpu: fix T-pose flicker when changing outfits | MIXED | P1-crash/stability | amd, fix, flicker, geforce, nvidia, pso |  |
| 518 | DualSense: port larp #1909, #3351 and #3116, launcher options, and a Bluetooth link guard (#214) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, launcher, nvidia, rtx, settings |  |
| 669 | perf(gpu): skip expired GPU ranges when coalescing heap uploads | MIXED | P1-crash/stability | dlss, macos, pipeline, regression, rtx, shader |  |
| 833 | fix(pe): reject TLS callbacks that lie outside the image, and add the crate's first tests | MIXED | P1-crash/stability | error, failed, fix, linux, pipeline, shader |  |
| 856 | fix(dstorage): accept zlib blocks whose checksum trailer is cut short | ELIGIBLE-GENERAL | P1-crash/stability | crash, error, failure |  |
| 895 | mnk: add a Horn key so leaning while driving no longer honks (#278, #814) | ELIGIBLE-GENERAL | P1-crash/stability | asserted, fixes, launcher |  |
| 923 | Add optional L2-activated DualSense gyro aiming | ELIGIBLE-SHADER | P1-crash/stability | config, crashes, launcher, pipeline, shaders |  |
| 992 | DualSense: pan and zoom the map from the touchpad (#948) | ELIGIBLE-SHADER | P1-crash/stability | crash, launcher, settings, shader |  |
| 1020 | fix(formats): fix XMA quant_step 5-bit extension bounds and accumulation | ELIGIBLE-SHADER | P1-crash/stability | fails, fix, pipeline, regression, shader |  |
| 1059 | fix(dlssfg): recover a stalled DLSS-G picture and quiet Streamline's per-frame errors | MIXED | P1-crash/stability | audio, dlss, freeze, linux, nvidia, proton |  |
| 1065 | perf(shader): keep FAST_MUL_LEGACY enabled when v_cmp_class only tests ±Inf (0x204) | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, pixel, pso, rtx, shader, stability |  |
| 1069 | feat(overlay): add Cheats tab to F10 menu with live toggles and built-in cheats | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, freeze, rtx, settings |  |
| 1091 | bench: measure the warm submission planning seam at 5k and 10k draws | ELIGIBLE-GENERAL | P1-crash/stability | asserts |  |
| 1110 | fix(launcher): edit the bindings file Play uses when the game folder is read-only | MIXED | P1-crash/stability | launcher, linux, pipeline, save, settings, shader |  |
| 1124 | fix(nvprofile): treat the shader heap as a size and add --mb | MIXED | P1-crash/stability | crash, fix, nvidia, pipeline, proton, rtx |  |
| 1146 | larp-gpu: smaller whole buffers where reserved ones are off (LARP_WINE_NO_SPARSE) | MIXED | P1-crash/stability | crashes, linux, memory, nvidia, proton, rtx |  |
| 1238 | launcher: say what Auto and Default resolve to | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, launcher, memory, reflex, save, shader |  |
| 1241 | fix(shadow): 0.7版 RT shadow regression — exact 32-lane tiled shadows + LanePairs | MIXED | P1-crash/stability | amd, fix, nvidia, regression, shader |  |
| 1246 | fix(shader): read the sun shadow's min/max mips at the texel the console rounds to | ELIGIBLE-NVIDIA | P1-crash/stability | crash, fix, nvidia, pipeline, rtx, shader |  |
| 1247 | feat(gpu): session watch, a once-a-minute fps / GPU-wait / memory line | ELIGIBLE-NVIDIA | P1-crash/stability | crash, memory, rtx |  |
| 1248 | perf(rt): keep the ray-tracing counts buffer in the card's memory outside diagnostics | ELIGIBLE-NVIDIA | P1-crash/stability | crash, memory, rtx, shaders |  |
| 1249 | perf(gpu): the heap pass no longer names the slots it makes itself for the next pass | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, rtx |  |
| 1250 | fix(gpu/fg): give DLSS frame generation a depth without chain-link fences (LARP_FG_WIRES=1) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, fails, fix, ngx, pixel |  |
| 1251 | perf(gpu/pipeline): skip a draw whose pipeline is brand new instead of freezing (LARP_PIPELINE_SKIP_NEW_MS) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, pipeline, rtx, shaders, startup |  |
| 1252 | perf(loader): patch monitorx/mwaitx and insertq in place on hosts without them | MIXED | P1-crash/stability | amd, crash, hang, intel cpu, memory, rtx |  |
| 1270 | perf(gpu/pipeline): pre-translate unique startup shaders across spare CPU cores | MIXED | P1-crash/stability | amd, memory, pipeline, pso, radeon, ram |  |
| 1273 | fix(cache): prune old shader cache and superseded pipeline blobs to save disk space | ELIGIBLE-SHADER | P1-crash/stability | config, corrupt, pipeline, save, shader |  |
| 1291 | perf(gpu): let a frame's other lists go on while the heap pass runs | ELIGIBLE-NVIDIA | P1-crash/stability | corruption, dlss, draw, error, fails, pipeline |  |
| 1294 | perf(gpu): keep the submit thread from waiting behind a piece's search | ELIGIBLE-NVIDIA | P1-crash/stability | asserts, dlss, pipeline, rtx, shader |  |
| 1321 | perf(gpu): skip a full payload copy on every pipeline disk cache hit | ELIGIBLE-SHADER | P1-crash/stability | corrupted, memory, pipeline, pso, save |  |
| 1324 | fix(saves): prevent wrapped blob sizes and reject partial reads | ELIGIBLE-SHADER | P1-crash/stability | corrupt, fails, pipeline, save, shader |  |
| 1347 | launcher: verify a signed SHA256SUMS.txt before installing an update | MIXED | P1-crash/stability | failed, input, launcher, macos |  |
| 1407 | Run ray-traced programs without inline ray queries on GPUs below tier 1.1 | MIXED | P1-crash/stability | crashes, draw, fsr, gtx, leaks, linux |  |
| 1421 | fix(xmem): reserve a low-4GiB placeholder pool for 32-bit title allocations | MIXED | P1-crash/stability | amd, crashes, error, fsr, pipeline, radeon |  |
| 1436 | fix(launcher): show each log line's own level in the Console (#1349) | ELIGIBLE-SHADER | P1-crash/stability | crash, error, launcher, pipeline, rendering, shaders |  |
| 1441 | perf(gpu): reuse freed VRAM slab ranges for uploaded buffer objects | ELIGIBLE-NVIDIA | P1-crash/stability | artifacts, crashes, dlss, failed, rtx, visual |  |
| 1464 | perf(rt): avoid tree allocations for short build batches | ELIGIBLE-SHADER | P1-crash/stability | failures, fixed, pipeline, settings, shader |  |
| 1465 | perf(rt): batch guarded reads of build headers and triangle fields | ELIGIBLE-SHADER | P1-crash/stability | failures, input, memory, pipeline, shader |  |
| 1480 | perf(dstorage): opt-in persistent cache for plain and zlib reads on slow drives | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, memory, pipeline, rtx, shader |  |
| 1507 | Recognize the terminal LLVM invalid cast in Play crash reports | ELIGIBLE-GENERAL | P1-crash/stability | crash, input, launcher |  |
| 1517 | Describe the NVIDIA shader heap profile without a size claim | ELIGIBLE-NVIDIA | P1-crash/stability | crash, fix, nvidia, shader |  |
| 1530 | Reduce GPU queue waits and refresh scans and report long-frame timings | ELIGIBLE-NVIDIA | P1-crash/stability | fails, hitch, pipeline, regression, rtx |  |
| 1533 | Test private D3D12 color target clear and release outside gameplay | ELIGIBLE-NVIDIA | P1-crash/stability | corruption, render, rtx, vram |  |
| 1544 | Skip redundant descriptor build cleanup during list resets | ELIGIBLE-SHADER | P1-crash/stability | crash, failed, regression, texture |  |
| 1549 | Release oversized DirectStorage command buffers after submit | ELIGIBLE-SHADER | P1-crash/stability | failed, regression, texture |  |
| 1557 | Limit shader workers in Advanced and recheck memory during preparation | ELIGIBLE-SHADER | P1-crash/stability | launcher, memory, pipeline, regression, shader |  |
| 1558 | Keep small command-list submissions inline and avoid per-list scratch vectors | ELIGIBLE-GENERAL | P1-crash/stability | regression |  |
| 1563 | Offer opt-in worker sizing for uniform single-threaded CPU cores | ELIGIBLE-SHADER | P1-crash/stability | launcher, memory, pipeline, settings |  |
| 1575 | Check the full HUD copy shape before reusing frame-generation textures | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, regression, texture |  |
| 1581 | Reuse refresh range storage and skip single-job snapshot dispatch | ELIGIBLE-GENERAL | P1-crash/stability | failed, regression, vram |  |
| 1598 | Skip host object accounting when debug logging is disabled | ELIGIBLE-SHADER | P1-crash/stability | regression, texture |  |
| 1603 | Add configurable aircraft roll/fire and separate yaw from phone actions | ELIGIBLE-SHADER | P1-crash/stability | launcher, rendering, save, settings, shader |  |
| 1607 | Coalesce returned GPU heap ranges without reinserting the left neighbour | ELIGIBLE-SHADER | P1-crash/stability | regression, shader |  |
| 1608 | Show the NVIDIA access violation before a game breakpoint | ELIGIBLE-NVIDIA | P1-crash/stability | crash, launcher, memory, nvidia |  |
| 1615 | Use the spare lines before loose windows for RGB32 buffer views | MIXED | P1-crash/stability | artifacts, fixes, radeon, regression, rtx, shader |  |
| 1616 | Skip GPU heap range searches that cannot improve placement | ELIGIBLE-GENERAL | P1-crash/stability | assertion, fails, fixture |  |
| 1625 | Reject non-finite dispatch planes and field of view before frame generation | MIXED | P1-crash/stability | crash, error, failed, fsr, shader, visual |  |
| 1628 | test(formats): cover BC5 cloud and RGBA8 volume mip boundaries | ELIGIBLE-NVIDIA | P1-crash/stability | bc5, error, input, launcher, rtx, shader |  |
| 1642 | launcher: force shader and pipeline recompilation after updates | MIXED | P1-crash/stability | config, crashes, hangs, pipeline, rdna, shader |  |
| 1650 | feat(launcher): add Custom Environment Variables UI and diagnostic presets | MIXED | P1-crash/stability | config, crashes, rdna, save |  |
| 1660 | Avoid redundant atomic writes when checking for a capture request | ELIGIBLE-NVIDIA | P1-crash/stability | draw, regression, rtx, shader |  |
| 1661 | Keep presentation queue overlay texture references inline | ELIGIBLE-NVIDIA | P1-crash/stability | failed, input, regression, rtx, shader, texture |  |
| 1666 | Release idle DLSS features before allocating replacements on mode changes | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, failure, memory, ngx, texture, vram |  |
| 1675 | Fix texture compaction thrashing, 16 GB RAM pressure, and hybrid-CPU translator oversubscription | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, p-core, pipeline, pso, ram |  |
| 1693 | perf(rt): skip unused post-build pointers and read each request once | ELIGIBLE-NVIDIA | P1-crash/stability | input, pipeline, regression, rendering, rtx, settings |  |
| 1697 | test(gpu): cover NVIDIA Aftermath result handling | ELIGIBLE-NVIDIA | P1-crash/stability | assertion, failure, nvidia, pipeline |  |
| 1699 | fix(dlssfg): stand frame generation aside on the pause menu and while unfocused | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fix, hang, pipeline, rtx, shader |  |
| 1707 | test(shader): reject branches into instruction payloads | ELIGIBLE-SHADER | P1-crash/stability | asserts, error, regression, shader |  |
| 1710 | Reuse sparse buffer mapping arrays across D3D12 resource groups | ELIGIBLE-NVIDIA | P1-crash/stability | input, regression, rtx |  |
| 1712 | fix(gpu): keep Wine on portable view heap layout | MIXED | P1-crash/stability | amd, error, failures, fix, proton, radv |  |
| 1714 | Cache the 256 linear half-float overlay channel values | ELIGIBLE-GENERAL | P1-crash/stability | regression |  |
| 1736 | Limit vertex binding scans to the input layout extent | ELIGIBLE-SHADER | P1-crash/stability | draw, input, regression, vertex |  |
| 1737 | Filter stale vertex and index copies once before refreshing draw inputs | ELIGIBLE-SHADER | P1-crash/stability | draw, input, regression, vertex |  |
| 1748 | Avoid redundant queue locking on repeated pipeline requests during play | ELIGIBLE-SHADER | P1-crash/stability | draw, failure, pipeline, regression, shader |  |
| 1755 | Drop a just-claimed shader pipeline from the requested queue tail | ELIGIBLE-SHADER | P1-crash/stability | draw, pipeline, regression, shader |  |
| 1758 | Reuse lane analysis across shader lowering retries | ELIGIBLE-NVIDIA | P1-crash/stability | failed, nvidia, pipeline, pso, ram, rtx |  |
| 1761 | Wake only draws waiting for the completed pipeline | ELIGIBLE-SHADER | P1-crash/stability | draw, hitch, panic, pipeline, shader |  |
| 1776 | Skip the heap upload scan when a pending edge proves overlap | ELIGIBLE-SHADER | P1-crash/stability | regression, shader |  |
| 1817 | Explain when DLSS frame generation keeps Reflex enabled | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, reflex, regression, streamline |  |
| 1834 | Add a session diagnostics CLI for capture requests and crash reports | MIXED | P1-crash/stability | artifacts, crash, launcher, linux, pipeline, shader |  |
| 1835 | Attach bounded submission and texture history to stopped DRED lists | MIXED | P1-crash/stability | crash, dlss, failed, linux, pipeline, rtx |  |
| 1848 | Export an offline HTML and JSON timeline for diagnostic sessions | MIXED | P1-crash/stability | artifacts, crash, hang, input, linux, render |  |
| 1856 | gpu: validate reusable slabs and shoreline discard initialization | ELIGIBLE-NVIDIA | P1-crash/stability | deadlock, dlss, leak, memory, pipeline, rtx |  |
| 1881 | gpu: read the hair colour tables' copy at recording (hair flashes grey at 30 fps) | MIXED | P1-crash/stability | amd, crashes, dlss, draw, failed, linux |  |
| 1920 | perf(pipeline): avoid temporary strings in quad history lookups | ELIGIBLE-SHADER | P1-crash/stability | pipeline, regression, settings, startup |  |
| 1950 | fix(gpu): don't freeze the game while the DLSS sharpener's pipeline is made | MIXED | P1-crash/stability | amd, dlss, failed, fix, freeze, linux |  |
| 1980 | Preserve retained pages during XMem remapping under Wine | MIXED | P1-crash/stability | crash, fails, fix, linux, pipeline, proton |  |
| 1982 | Fix address underflow in two Windows test fixtures | MIXED | P1-crash/stability | failures, fix, panic, proton |  |
| 2001 | Show a terminal compiler error on Play fast-fail | MIXED | P1-crash/stability | crash, error, intel arc, launcher |  |
| 2002 | Skip decoded texture copies when the DirectStorage cache reopens full | ELIGIBLE-SHADER | P1-crash/stability | failed, fixed, texture, vram |  |
| 2017 | Avoid duplicate pipeline requests when promoting the queue front or tail | ELIGIBLE-SHADER | P1-crash/stability | draw, failed, pipeline, regression |  |
| 2018 | Skip texture checksums for records beyond the DirectStorage cache limit | ELIGIBLE-SHADER | P1-crash/stability | assert, fails, texture |  |
| 2044 | Reuse idle DirectStorage read buffers during decompression | MIXED | P1-crash/stability | freezes, macos, memory, pipeline, ram, rtx |  |
| 2056 | Support TrueKeys natively (#305) | ELIGIBLE-GENERAL | P1-crash/stability | fix, launcher, panic |  |
| 2060 | shader: read committed triangle fields only after a ray query hits | MIXED | P1-crash/stability | artifact, failed, fixes, hang, radeon, rdna |  |
| 2069 | Reduce CPU time spent copying volume textures | MIXED | P1-crash/stability | macos, memory, pipeline, regression, rtx, shader |  |
| 2074 | hle: refuse a lightbar colour that is not six hex digits | ELIGIBLE-GENERAL | P1-crash/stability | fix, panic |  |
| 2075 | gpu: ignore an overlay theme colour that is not six hex digits | ELIGIBLE-GENERAL | P1-crash/stability | panic |  |
| 2078 | hle: take hex digits only when decoding text | ELIGIBLE-GENERAL | P1-crash/stability | crashes, launcher, save |  |
| 2082 | shader: fail an inconsistent lane table instead of indexing past its … | ELIGIBLE-SHADER | P1-crash/stability | fail, launcher, pipeline, rendering, settings, shader |  |
| 2095 | fix(launcher): flag invalid xboxbvhbuilder.dll headers in PC Setup | ELIGIBLE-GENERAL | P1-crash/stability | failed, fix, launcher |  |
| 2098 | Add Prepare Pipelines: replay the title's recorded pipelines without starting the game | MIXED | P1-crash/stability | amd, dlss, hang, launcher, linux, pipeline |  |
| 2111 | Guard shader BDD chain traversal and handle allocation failures | ELIGIBLE-SHADER | P1-crash/stability | crash, failures, memory, shader |  |
| 2113 | Launcher: show INFO, WARN and ERROR labels in the log gutter | ELIGIBLE-SHADER | P1-crash/stability | assertions, error, launcher, renderer |  |
| 2116 | memory: refuse title VirtualFree calls that would release the layer's heap | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, draw, memory, pipeline, rtx |  |
| 2119 | Offer 2752×2064 for 4:3 remote play on 13-inch iPad Pro | MIXED | P1-crash/stability | assertions, launcher, linux, ui |  |
| 2144 | Isolate the window geometry test from automatic core path migration | ELIGIBLE-GENERAL | P1-crash/stability | config, fails, launcher |  |
| 2151 | feat: pin VODKA_HOST_HASH, drain ByteGate, and detect Xwayland XAUTHORITY | MIXED | P1-crash/stability | linux, nvidia, pipeline, rtx, save, settings |  |
| 2152 | fix: route audio to KDE Plasma and optimize submission on NVIDIA | MIXED | P1-crash/stability | amd, crashes, launcher, linux, nvidia, proton |  |
| 2156 | fix(launcher): harden Windows disk checks, elevated PowerShell, and shortcut matching | ELIGIBLE-GENERAL | P1-crash/stability | failed, fix, launcher |  |
| 2157 | fix(launcher): preserve Player saves on import, avoid UI freeze on close, prune read-only backups, and fix red | ELIGIBLE-GENERAL | P1-crash/stability | freeze, leak, save |  |
| 2159 | fix(launcher-ui): fix runner input sync, savesExtra persistence, PC check drops, path rollback, Mods lock, run | MIXED | P1-crash/stability | config, launcher, linux, renders, save, shaderreplace |  |
| 2161 | launcher: identify FidelityFX frame generation access violations at s… | ELIGIBLE-NVIDIA | P1-crash/stability | fixes, hang, launcher, nvidia |  |
| 2163 | Preserve localized DXGI removal reasons and report driver internal errors | MIXED | P1-crash/stability | crash, failures, intel arc, launcher, rendering, shader |  |
| 2169 | gpu: stop FidelityFX version discovery on device removal | ELIGIBLE-GENERAL | P1-crash/stability | crash |  |
| 2178 | shader: refuse a broken lane table instead of aborting the process | ELIGIBLE-SHADER | P1-crash/stability | corruptor, fails, memory, pipeline, shader |  |
| 2179 | launcher: drop the catalog entry promising a 2 GB shader heap | ELIGIBLE-NVIDIA | P1-crash/stability | failed, fixes, launcher, nvidia, pipeline, rendering |  |
| 2181 | Reduce pauses when the DirectStorage texture index grows | MIXED | P1-crash/stability | corrupt, macos, memory, startup, texture |  |
| 2187 | launcher: retry Windows WebView creation once with a separate profile | MIXED | P1-crash/stability | error, failed, launcher, linux |  |
| 2190 | launcher: report D3D12Core access violations and heap corruption at s… | ELIGIBLE-SHADER | P1-crash/stability | corruption, crashes, launcher, shaders |  |
| 2209 | gpu: keep partially overlapping shoreline textures separate with extr… | MIXED | P1-crash/stability | amd, failed, regression, render |  |
| 2212 | Reduce allocations when scanning packed shaders | MIXED | P1-crash/stability | corrupt, macos, memory, pipeline, shaders |  |
| 2224 | gpu: batch dropped mip byte counts by submission and frame | ELIGIBLE-SHADER | P1-crash/stability | assertion, failed, memory, texture |  |
| 2235 | gpu: show the selected upscaler error in F10 when all providers fail | MIXED | P1-crash/stability | dlss, error, fail, fsr, linux, regression |  |
| 2240 | launcher: list missing bundled shader files in PC Setup | ELIGIBLE-NVIDIA | P1-crash/stability | assertions, launcher, reflex, shader, ui |  |
| 2248 | Add a one-button F10 city driving benchmark | MIXED | P1-crash/stability | fix, fsr, regression, settings |  |
| 2258 | Reduce CPU time spent checking ray tracing heap addresses | MIXED | P1-crash/stability | input, macos, memory, pipeline, settings, shader |  |
| 2259 | Stabilize sparse alpha reflections and half-resolution shadow reconstruction | MIXED | P1-crash/stability | amd, input, linux, pipeline, proton, ram |  |
| 2276 | Isolate the launcher window-state test from runner path migration | ELIGIBLE-GENERAL | P1-crash/stability | config, failed, launcher |  |
| 2278 | Launcher: show Choose data folder alongside current saves | MIXED | P1-crash/stability | failed, launcher, linux, renderer, settings |  |
| 2286 | Launcher: add an optional automatic startup confirmation | MIXED | P1-crash/stability | launcher, linux, pipeline, save, settings, shader |  |
| 2296 | Preserve v0.7.3 shader cache hits across the proposed storage split | ELIGIBLE-SHADER | P1-crash/stability | fixed, input, regression, shader |  |
| 2305 | fix(input): separate shared Mouse1 melee and fire on foot | ELIGIBLE-SHADER | P1-crash/stability | failed, fix, input, pipeline, shader |  |
| 2311 | gpu: count pending card copies when checking texture heap growth | ELIGIBLE-SHADER | P1-crash/stability | regression, texture |  |
| 2357 | settings: offer 5120x2160 (5K2K ultrawide) as a hosted output preset … | ELIGIBLE-SHADER | P1-crash/stability | launcher, pipeline, render, settings, shader, vram |  |
| 2413 | fix(mnk): keep Horn active in scripted and cinematic vehicle cameras | ELIGIBLE-GENERAL | P1-crash/stability | assertions, failed, fix |  |
| 2414 | fix(gpu): retire staged views on resource release outside table locks (port larp #6491) | MIXED | P1-crash/stability | amd, fsr, linux, nvidia, proton, radeon |  |
| 2424 | Port larp's views-before-readers and RTAS copy-stage fixes for the NVIDIA/Wine Xid 109/13 hangs | MIXED | P1-crash/stability | amd, hangs, nvidia, pipeline, proton, rtx |  |
| 2434 | Keep the output-sized R8G8B8A8 and R8G8 targets out of the shared alias pool on tight cards | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, rtx, shader_resource |  |
| 2438 | gpu: let LARP_LEAN_SHADERS run listed shaders unpromoted (#2171) | ELIGIBLE-NVIDIA | P1-crash/stability | fails, fixed, input, nvidia, pipeline, rtx |  |
| 2439 | Log the warm manifest key prefix on both hits and misses | ELIGIBLE-GENERAL | P1-crash/stability | launcher, regression, startup |  |
| 2447 | Find packaged FidelityFX on direct Windows launches when LARP_FSR_PATH is unset | MIXED | P1-crash/stability | amd, fsr, hang, linux, rtx |  |
| 2450 | Avoid a second priority mark when closing premarked command lists | MIXED | P1-crash/stability | dlss, fsr, input, pso, regression, rtx |  |
| 2451 | Keep host buffer budgets for full native rendering within stock pool capacity | ELIGIBLE-NVIDIA | P1-crash/stability | assertions, rendering, rtx, ui |  |
| 2457 | larp-gpu: isolate 4 MiB geometry sparse chunks into dedicated CardGeometry heaps | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, failed, memory, rtx, vram |  |
| 2461 | Port larp's RT build range bound (larpcity/larp#6369) for the NVIDIA Xid 13/109 hangs | ELIGIBLE-NVIDIA | P1-crash/stability | fix, hangs, memory, nvidia, rtx |  |
| 2473 | Store up to three title root constants without a separate allocation | ELIGIBLE-GENERAL | P1-crash/stability | memory, regression |  |
| 2478 | Skip building the read index for submission cuts with no later title writes | ELIGIBLE-GENERAL | P1-crash/stability | regression |  |
| 2534 | Add native 5120x2160 preset and preserve wide lighting tile coordinates | MIXED | P1-crash/stability | amd, dlss, launcher, pipeline, save, settings |  |
| 2538 | shader: keep wave32 pixel lane numbers below 32 on 64-lane host waves to fix flickering car glass | MIXED | P1-crash/stability | amd, assert, fails, fix, flickering, pixel |  |
| 2557 | launcher: enforce 512 MB floor on card/stream budgets to prevent GB typos (#2550) | ELIGIBLE-GENERAL | P1-crash/stability | crashes, memory, vram |  |
| 2568 | perf/fix(rr): inline pinned-texture Vecs + RR conversion quality and robustness fixes | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fails, input, ngx, pipeline, rtx |  |
| 2600 | Match the texture reader test to the 16-thread pool size | ELIGIBLE-SHADER | P1-crash/stability | assertion, fails, texture |  |
| 2613 | Fit the missing Frame Warp runtime hint in the F10 status row | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fails, input, launcher, pipeline, shader |  |
| 292 | fix(settings): hold the world LOD scale at what lod_scale/draw_scale asks (the title resets it ~1 min in) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, reflex, rtx, settings |  |
| 304 | fix(pipeline): keep the warm manifest across launcher toggles and path changes | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, dlss, input, launcher, pipeline, shader |  |
| 314 | Add 5120×2880 and six ultrawide resolution presets | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, dlss, launcher, pixel, save, shaders |  |
| 340 | Remove letterboxing: LARP_NO_LETTERBOX and a launcher toggle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, rendered, rtx |  |
| 438 | perf(gpu): reuse thin list references and streamline barrier encoding and submission | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, failures, streamline |  |
| 546 | perf(hle): split layer frame threads onto second CCD on symmetric multi-CCD CPUs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, dlss, failed, render, rtx |  |
| 547 | perf(gpu): tighten 8 GB VRAM heap blocks, placement cap, and mip retention | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, rtx, visual, vram |  |
| 555 | feat(gpu): pipelines draws asked for in earlier runs stay made (LARP_KEEP_DRAWN_PIPELINES, port from larp 0ef1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, memory, pipeline, rtx, save, vram |  |
| 575 | gpu: reduce DLSS trails while scrolling the in-world phone | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, failing, input, rtx, shader |  |
| 620 | Added Nvidia Reflex 2.0 Warp Async  | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, reflex, save, settings |  |
| 625 | feat(game): let a modified executable declare the known build it was made from | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, reflex |  |
| 687 | Overlay: Chinese for the settings menu, F9 panel and banners | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, launcher, neural rendering, nvidia, pipeline |  |
| 725 | perf(gpu): reuse blend descriptions across pipeline keys | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, memory, pipeline, rendering, rtx, settings |  |
| 732 | perf(gpu): lower default sendprep min_weight so gameplay submissions split early | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pipeline, rtx, settings, shader |  |
| 785 | perf(pipeline): raise 32GiB worker cap tier 8->12 to match documented scaling | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, pipeline, ram, rtx, startup |  |
| 786 | feat(gpu): allow tuning thin-list handoff chunk via LARP_THIN_CHUNK | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, hitches, rtx, texture |  |
| 791 | Scripted runs: LARP_EXIT_AFTER / LARP_EXIT_FILE, LARP_KEYS_FILE; LARP_CAPTURE makes its folder | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, pipeline, rtx, shader |  |
| 793 | gpu: adapt submission splitting on 12-thread CPUs and trim textures under VRAM pressure | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pipeline, rtx, settings, texture |  |
| 890 | pipeline: LARP_PIPELINE_PLAY_PRIORITY for the in-world pipeline workers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, hitches, pipeline, reflex, rtx |  |
| 916 | docs: add agent operating instructions (AGENTS.md) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pipeline, rendering, shaders, streamline |  |
| 976 | feat(overlay): show or hide the pipeline progress bar with Shift+F9, with minutes left | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, pipeline, rtx, shader, startup |  |
| 986 | Skip the MFG Unlocker on RTX 50 cards, which have multi frame generation of their own | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, hitch, nvidia, rtx, settings |  |
| 1030 | Zoom binoculars and scopes with the mouse wheel | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings |  |
| 1031 | Keep map clicks that land between polls, with an opt-in double click | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, geforce, nvidia, ram, rtx, settings |  |
| 1032 | Add AdsSensitivity, a separate look multiplier while aiming on foot | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, save, settings |  |
| 1033 | Let the handbrake key answer an X prompt it names in a car | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings |  |
| 1034 | Zoom the phone camera with the mouse wheel | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings |  |
| 1052 | fix(gpu): default thin translator priority to normal on <= 8 logical CPUs (#1007) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, fix, pipeline, rtx, shader |  |
| 1081 | fix(window): LARP_WINDOW_POS opens the window on a chosen monitor (keeps VRR on a larger second screen) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, launcher, pipeline, rtx, shader |  |
| 1108 | Shader container dumps (LARP_CONTAINER_DUMP) and an offline translate example | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, pixel, rtx, shader, vertex |  |
| 1109 | capture: keep one readback buffer for saved frames | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, nvidia, rtx, texture |  |
| 1141 | perf(shader): emit arcp (0x10) on non-strict 1.0/x fdiv | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixed, nvidia, pipeline, pso, rtx |  |
| 1208 | perf(shader): apply Rule::LanePairs to remaining CS_ShadowRenderTiled translations | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, rtx, shader |  |
| 1228 | perf: local optimization set — PGO build support, RT staging, CPU hotpaths | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, pipeline, rtx, shaders |  |
| 1233 | Add NIS as the default DLSS sharpener | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, settings, shader |  |
| 1235 | map: add opt-in cursor fallback for missing or stale waypoint positions | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, input, pipeline, rtx, shader |  |
| 1280 | fix(launcher): don't require MFG-Unlocker on RTX 50 GPUs (#1263) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, launcher, nvidia, pipeline, rendering |  |
| 1329 | perf(gpu): skip redundant D3D12 queries during command recording | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failures, fixed, geforce, rendered, rtx, settings |  |
| 1330 | perf(rt): reuse UAV barriers across ray-tracing batch splits | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failures, fixed, geforce, rtx, settings, shader |  |
| 1367 | Use every core when SMT is off: size translators and in-world shader workers by physical cores | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, launcher, pipeline, rtx, settings, shader |  |
| 1389 | fix(gpu): find existing NV profiles by executable name | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, nvidia, pipeline, settings, shader |  |
| 1400 | Share HDR RCAS samples within each 8×8 tile | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, pipeline, rtx, shader |  |
| 1474 | perf(formats): batch tightly packed linear texture rows up to 64 KiB | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | pipeline, rtx, settings, shader, texture |  |
| 1475 | perf(formats): copy aligned mip tail runs using the swizzle table | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, pipeline, rtx, settings, shader, texture |  |
| 1496 | Run the D3D12 detile test in an isolated child process | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, nvidia |  |
| 1502 | Sample repeated Streamline MFG status and report RR inputs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | streamline |  |
| 1508 | Report missing mesh shader and DXR 1.1 support in Windows PC Setup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failure, fixtures, rendering, rtx, shader, vram |  |
| 1531 | Extend the optional indirect guard to the reported lighting dispatch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, nvidia, rtx, ui |  |
| 1532 | Retire late alias views when reservations shrink or change placement | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fail, vram |  |
| 1534 | Reuse completed capture buffers and bound the final mapped row | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, pixel |  |
| 1535 | Batch bounded mip readbacks and reduce texture upload work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, launcher, rtx, texture, ui |  |
| 1536 | Show native DLSS graphics memory guidance on 8 GiB cards | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, memory, nvidia, settings |  |
| 1537 | Explain the rendered frame cap before frame generation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, rendered, settings |  |
| 1541 | Separate spare GPU heaps from unused space in live buffers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | leak, rtx |  |
| 1542 | Reuse cached List7 interfaces for host texture barriers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | rtx, texture |  |
| 1566 | shader: compute road normal gradients before divergent material branches | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | pixel, rtx, shader, texture |  |
| 1574 | Opt in to DLSS-G HUD and subtitle recomposition on existing UI planes | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failure, launcher, nvidia, rtx, shader |  |
| 1583 | Test uploaded buffer reuse after completed submissions | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | rtx |  |
| 1596 | fix(gpu): reduce color fringes around objects seen against water | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, memory, ram, rtx, save |  |
| 1614 | Broadcast each local shadow tile's atlas entry from its allocating lane | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | flicker, memory, rtx, shaders, visual |  |
| 1620 | Skip stale DLSS-G HUD-less colour when the stretch draw fails | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, fails, streamline, texture |  |
| 1621 | Keep ultrawide pause submenus on the active HUD scale | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, pixel, rtx, ui |  |
| 1688 | perf(gpu): submit mip copy waves from slices of the resolved batch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | pipeline, rtx, settings, shader, texture |  |
| 1692 | perf(rt): use inline scratch addresses and fast ordered range lookup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, input, pipeline, rendering, rtx, settings |  |
| 1709 | Prepare alias tile ranges before queue submission and keep short runs inline | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, geforce, input, rtx, vram |  |
| 1728 | Reuse pending pipeline keys to avoid a second scan during quad replay | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, failed, pipeline, rtx, shader, startup |  |
| 1733 | Keep translated shaders alive when cache writes fail | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fail, memory, nvidia, pipeline, shaders |  |
| 1763 | Index cross-block EXEC reads for stripped shader branches | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, fixed, nvidia, pipeline, rtx, shader |  |
| 1768 | Recover pipeline workers when memory returns during startup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, memory, pipeline, pso, ram, rtx |  |
| 1780 | Cache runtime compute pipelines during Balanced and Full shader preparation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, pipeline, pso, rtx, settings, shader |  |
| 1794 | Ultrawide: fix oversized pause-map icons and labels at 2560×1080 with an opt-in UI plane | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, rtx, save, settings, shaders |  |
| 1818 | gpu: port async, twin and sparse improvements from Whiskey | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, launcher, nvidia |  |
| 1822 | Launcher: optional "Run as larp.exe" so clip recorders such as Medal recognize the game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, launcher, nvidia, pipeline, rtx, shader |  |
| 1826 | lod: add tree_fix option and untested LOD distance multipliers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, rtx, settings, visualsettings |  |
| 1858 | Add optional Xbox Color button prompts in Controls | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, memory, pipeline, renderer, rtx, settings |  |
| 1902 | Docs: explain where to enable experimental Reflex 2 Frame Warp | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ngx, nvidia, reflex, settings, ui |  |
| 1939 | Add third-person and vehicle FOV settings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, pipeline, rtx, settings, shader |  |
| 1942 | Keep shader cache source inputs identical across Git line-ending settings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, pipeline, rtx, settings, shader |  |
| 1956 | Coordinate overlapping DXIL sweeps by shader hash at startup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, pipeline, pso, rtx, shader |  |
| 2008 | Reduce retained VRAM in small owned-copy heaps | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | memory, reflex, rtx, shader, vram |  |
| 2009 | Reduce redundant object retains during command recording | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | reflex, settings, shader |  |
| 2050 | Separate pipeline blob read and creation times in startup cache reports | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, memory, pipeline, pso, rtx, shader |  |
| 2051 | pipeline: more runtime-only switches keep the warm manifest | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, fails, launcher, pipeline, reflex, shader_cache |  |
| 2052 | Fix misleading spatial audio flags and report endpoint initialization time | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, draw, fix, pipeline, pso, rtx |  |
| 2109 | Report the NVIDIA shader heap profile flag without claiming a fixed size | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, launcher, nvidia, settings, shader |  |
| 2147 | Accelerate shader compilation and reduce redundant pipeline creation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pipeline, rtx, settings, shader |  |
| 2170 | input: cruise throttle with Alt + mouse wheel for keyboard driving | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, pipeline, rendering, rtx, settings, shader |  |
| 2256 | fix(gpu): add 128 KiB lead lines for low element=12 fed-heap SRVs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, failed, fix, rtx |  |
| 2261 | Verify Windows shader package hashes without PowerShell module discovery | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, nvidia, shader |  |
| 2290 | docs: clarify DLSS 5 workstation exclusions and driver requirements | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixtures, geforce, rendered, rtx, texture |  |
| 2298 | gpu: respect DXCache cooldown after scheduled working-set scans | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia |  |
| 2324 | docs: walk through enabling DLSS 5 in the Windows launcher | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, geforce, launcher, rendering, rtx |  |
| 2330 | Prepare recorded pipeline states without running a title | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failure, pipeline, pso, rtx, settings, shader |  |
| 2345 | docs: explain first-launch pipeline compilation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, pipeline, rtx, shader |  |
| 2351 | dlss-nr: accept FAT/exFAT file identity and log why verification fails (#2339) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, error, fails, pipeline, shader |  |
| 2352 | thin: restore always-above-normal translator priority by default (#2301) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | hitches, pipeline, rtx, shader |  |
| 2365 | feat(input): switch first person from a controller via the game's native prompt | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, input, pipeline, rendering, rtx, settings |  |
| 2373 | Add a Lens flare switch that skips the flare's draws | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, pipeline, rtx, settings, shaders |  |
| 2374 | perf(gpu/descriptor): lock-free view_at reads through a paged seqlock | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, geforce, memory, nvidia, pipeline, rtx |  |
| 2455 | Avoid re-locking the translation queue for batches already in flight | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, input, pso, reflex, rtx, save |  |
| 2460 | Combine both Wave32 halves before classifying a Full local shadow tile | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, pso, rtx, save, settings, shaders |  |
| 2469 | Keep promoted CBV scratch fills across barriers that write nothing they read | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, fails, flicker, memory, rtx, settings |  |
| 2483 | Let LARP_PIPELINE_MEMORY_LIMIT=off lift the low-memory compile throttle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, memory, pipeline, ram, rtx, texture |  |
| 2512 | perf(shader): deduplicate dx.op.discard calls and strip dead storeOutput select arms | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pixel, rtx, save, shader |  |
| 2531 | dlss-nr: add live style, strength, detail and preset controls (default to natural style) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, ngx, pipeline, rendering |  |
| 2548 | feat(launcher): expose Deferred Render Lists and Texture Memory Compaction | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, dlss, launcher, memory, render, texture |  |
| 2581 | Keep the warm manifest when toggling send-as-prepared | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, pipeline, rtx, shader |  |
| 2598 | fix(launcher): prefer native DLSS 2x on GeForce RTX 40 and 50 series | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, geforce, launcher, renderer, rtx |  |
| 2605 | feat(shader,gpu): translation-parity diagnostics for sampler gaps and the wave64 tail | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, pipeline, rendering, shader |  |
| 2607 | Remove cache entries no run has used for 30 days | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, pipeline, rtx, shader |  |
| 2608 | launcher: find Neural Rendering settings when searching for DLSS5 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, rendering, settings |  |
| 2610 | launcher: flag missing DLSS 5 runtimes on Play when Neural Rendering is enabled | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, rendering, rtx, settings |  |
| 2614 | launcher: simplify the desktop layout and emphasize the Play action | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, rtx, settings |  |
| 163 | Add save profiles: separate sets of saves, picked on the Play screen | ELIGIBLE-SHADER | P3-memory | config, leak, save, shaders |  |
| 324 | Add Russian localization to the in-game overlay | MIXED | P3-memory | dlss, fsr, launcher, pipeline, settings, visually |  |
| 412 | regions: tell windows that read a taken buffer from grid-cell neighbours (#212) | ELIGIBLE-GENERAL | P3-memory | memory |  |
| 435 | perf(gpu): merge heapfeed queues outside shard locks and avoid split allocations | ELIGIBLE-GENERAL | P3-memory | failures, input |  |
| 441 | perf(gpu): inline short host list snapshots and avoid redundant sendprep sorts | ELIGIBLE-GENERAL | P3-memory | failures |  |
| 516 | fix(mips): keep a floor of kept mip textures over budget (LARP_KEPT_FLOOR_MB) | ELIGIBLE-SHADER | P3-memory | fix, memory, texture, vram |  |
| 670 | perf(streaming): batch mip eviction accounting by frame and submission | MIXED | P3-memory | dlss, macos, memory, pipeline, rtx, shader |  |
| 693 | perf(rt): test scratch reuse and report geometry pairing eligibility | MIXED | P3-memory | dlss, failures, pipeline, proton, rtx, shader |  |
| 901 | ultrawide: add a fit_stretch option to keep in-game screens unsqueezed (#621) | ELIGIBLE-GENERAL | P3-memory | failure, launcher, memory |  |
| 961 | fix(gpu): eliminate VRAM leaks and stale resource pinning | ELIGIBLE-SHADER | P3-memory | draw, leaks, memory, pipeline, texture, vram |  |
| 971 | fix(gpu): fix 8 GB heap sizing, D3D12MA compaction/trim, and fixed-tile routing | ELIGIBLE-SHADER | P3-memory | fail, fix, texture, vram |  |
| 975 | fix(gpu): strengthen VRAM budget enforcement, shadow demotion, and idle trimming | ELIGIBLE-GENERAL | P3-memory | memory, ram, vram |  |
| 1060 | diag(cardmem): log card memory per pool around the title's frame resets | MIXED | P3-memory | dlss, leak, linux, memory, proton, render |  |
| 1090 | gpu: bound the drawn-pipeline history to its newest keys | ELIGIBLE-SHADER | P3-memory | error, pipeline, pso, ram, save, shader |  |
| 1096 | Add optional layered ultrawide loading artwork modes | ELIGIBLE-GENERAL | P3-memory | fails, memory, startup |  |
| 1098 | shader: resolve clip and cull channels once per position export | MIXED | P3-memory | error, rx 7800, shader |  |
| 1209 | perf(gpu): avoid premature flush_pending in heapfeed put_direct | ELIGIBLE-GENERAL | P3-memory | failed, memory |  |
| 1265 | fix(gpu): share the alias pool's host copies on 12 GB cards | MIXED | P3-memory | dlss, memory, pipeline, radeon, rtx, save |  |
| 1402 | fix(framegen): keep the 4K HUD separate and pass UI alpha to DLSS-G | MIXED | P3-memory | dlss, draw, fix, fsr, input, pixel |  |
| 1408 | feat(launcher): warn when the graphics driver's shader cache drive is low | MIXED | P3-memory | amd, launcher, memory, nvidia, shader |  |
| 1426 | larp-gpu: read back all card-backed mip levels with one copy list and one wait | ELIGIBLE-SHADER | P3-memory | error, memory, texture |  |
| 1451 | sparse: name every buffer class in the LARP_RT_WHOLE log | ELIGIBLE-SHADER | P3-memory | artifacts, memory |  |
| 1490 | Reduce work and allocation in shader bitcode encoding | ELIGIBLE-SHADER | P3-memory | shader |  |
| 1493 | Probe texture slice ranges lazily and merge upload reads in place | ELIGIBLE-SHADER | P3-memory | input, texture |  |
| 1539 | Document placing the decoded texture cache on an SSD | ELIGIBLE-SHADER | P3-memory | settings, texture, vram |  |
| 1555 | Test GPU object reference counts at zero and after reuse | ELIGIBLE-GENERAL | P3-memory |  |  |
| 1560 | Warn when a separate driver shader cache volume is low on space | MIXED | P3-memory | amd, fixed, launcher, pipeline, ram, shader |  |
| 1565 | V0.8.0 | MIXED | P3-memory | controller, launcher, nvidia, render, rtx, shader |  |
| 1594 | Use the full reporting interval for object and descriptor averages | ELIGIBLE-GENERAL | P3-memory |  |  |
| 1613 | Mask ultrawide binocular streaks behind an opt-in setting | ELIGIBLE-SHADER | P3-memory | draw, failures, memory, pipeline, shader, ui |  |
| 1644 | perf(gpu): preserve DCC/HTILE on SRV layouts (opt-in) and drop replaced ownedslab heaps off-lock | MIXED | P3-memory | amd, failed, memory, pipeline, rdna, shader_resource_layout_preserves_dcc_when_opted_in_and_keeps_defaults |  |
| 1645 | perf(gpu,hle): auto-enable GPU_UPLOAD direct fed heap, add task-graph join wakeup & adaptive wait polling | MIXED | P3-memory | failed, pipeline, rdna, vram |  |
| 1647 | perf(hle,gpu): DirectStorage adaptive staging & worker cap, sharded texevent pool & 60s arena retention | MIXED | P3-memory | failed, fixed, pipeline, ram, rdna, texture |  |
| 1678 | fix(gpu): stop compaction refusing the same textures every look (#1468) | ELIGIBLE-SHADER | P3-memory | failed, fix, memory, texture |  |
| 1683 | perf(list): run the title's recording threads at its job threads' level | MIXED | P3-memory | dlss, draw, memory, pipeline, rtx, rx 7900 |  |
| 1703 | Skip duplicate CPU texture copies after level zero is complete | ELIGIBLE-SHADER | P3-memory | input, texture, vram |  |
| 1738 | perf(shader): sink fault URem into cold branch, expand fsub FMA contraction, and coalesce raw UAV loads/stores | MIXED | P3-memory | amd, dlss, draw, failed, memory, nvidia |  |
| 1745 | Pause shader and pipeline cache writes near disk floor | ELIGIBLE-SHADER | P3-memory | memory, pipeline, rendering, shader |  |
| 1749 | Share archive paths across queued texture cache writes | ELIGIBLE-SHADER | P3-memory | shutdown, texture |  |
| 1785 | Extend the bounded cut predictor with exact mesh and pixel pairs | ELIGIBLE-SHADER | P3-memory | hitch, memory, pixel, settings |  |
| 1819 | Keep shader stages and DXIL handles inline during pipeline preparation | ELIGIBLE-SHADER | P3-memory | pipeline, pso, shader |  |
| 1837 | gpu: add opt-in shadow/window VRAM caps and LARP_ALIAS_TILED=force for Wine NVIDIA | MIXED | P3-memory | failed, linux, nvidia, pipeline, proton, rtx |  |
| 1838 | pipeline: add opt-in LARP_PIPELINE_HOLD=drawn and cold graphics PSO LRU eviction | MIXED | P3-memory | linux, memory, nvidia, pipeline, proton, pso |  |
| 1844 | Include pass labels and cross-queue fence context in DRED reports | MIXED | P3-memory | failed, linux, pipeline, shader, vertex |  |
| 1854 | hooks: add opt-in ped mip-cap protection and world mip hysteresis (LARP_MIP_CAP_MODE) | MIXED | P3-memory | dlss, failed, linux, pipeline, proton, rtx |  |
| 1868 | Title: kbm: keyboard & mouse play over bindings.ini, rebased on 0.8.0 | ELIGIBLE-GENERAL | P3-memory | fixes, memory |  |
| 1919 | Warn about limited Windows commit capacity in PC Setup | ELIGIBLE-GENERAL | P3-memory | launcher, memory, ram |  |
| 1933 | Avoid a second hash lookup when evicting decoded DirectStorage blocks | ELIGIBLE-GENERAL | P3-memory | hitch, memory |  |
| 1966 | Add native support for community voice packs | ELIGIBLE-SHADER | P3-memory | audio, fix, memory, pipeline, rendering, shaders |  |
| 2006 | Index longer sparse heap lists before texture compaction scans | ELIGIBLE-SHADER | P3-memory | fix, settings, texture, vram |  |
| 2034 | Reduce memory used by cached GPU root arguments | MIXED | P3-memory | draw, macos, memory, pipeline, ram, rtx |  |
| 2040 | Measure packed index decoding on ray tracing refits | MIXED | P3-memory | amd, macos, nvidia, pipeline, proton, shader |  |
| 2048 | Reduce peak memory when reading pipeline history | MIXED | P3-memory | draw, macos, memory, pipeline, save, settings |  |
| 2057 | Bound temporary memory when merging CPU and GPU buffer changes | MIXED | P3-memory | dlss, macos, memory, pipeline, ram, rendering |  |
| 2066 | Reduce temporary memory and CPU time when packaging DXIL shaders | MIXED | P3-memory | macos, memory, pipeline, pso, ram, settings |  |
| 2085 | Reduce CPU time and memory used to check shader lane masks | MIXED | P3-memory | input, macos, memory, rtx, shader, startup |  |
| 2099 | RT Local Shadows Fix - Mostly | MIXED | P3-memory | amd, artifacts, dlss, fix, nvidia, rendering |  |
| 2115 | Reduce CPU time spent finding GPU upload blocks | MIXED | P3-memory | dlss, draw, failures, macos, pipeline, rtx |  |
| 2125 | Reduce peak memory when loading the game executable and DLLs | MIXED | P3-memory | fixture, input, macos, memory, pipeline, rendering |  |
| 2126 | launcher: show per-app dedicated GPU memory in Windows PC Setup | ELIGIBLE-GENERAL | P3-memory | launcher, memory, shutdown |  |
| 2134 | Reduce memory used by shader variants | MIXED | P3-memory | failures, macos, memory, pipeline, rendering, settings |  |
| 2143 | Reduce allocations when building GPU root signatures | MIXED | P3-memory | failed, macos, memory, pipeline, rendered, settings |  |
| 2149 | Reduce CPU time spent hashing GPU descriptor keys | MIXED | P3-memory | macos, memory, pipeline, settings, shader |  |
| 2155 | Reuse freed ranges in the owned-copy slab heaps (rebase of #1441 onto v0.7.2) | MIXED | P3-memory | dlss, failed, fixes, memory, pipeline, proton |  |
| 2172 | Reduce peak memory when saving the pipeline manifest | MIXED | P3-memory | failed, macos, memory, pipeline, settings, shader |  |
| 2193 | Reduce CPU time spent preparing GPU copy-backs | MIXED | P3-memory | input, macos, memory, pipeline, rendering, shader |  |
| 2229 | Reduce temporary memory when merging GPU descriptor changes | MIXED | P3-memory | draw, failed, macos, memory, pipeline, settings |  |
| 2239 | Reduce CPU overhead for small mip texture batches | MIXED | P3-memory | failed, macos, memory, pipeline, settings, shader |  |
| 2282 | pipeline: show available MiB beside the shader worker limit | ELIGIBLE-SHADER | P3-memory | pipeline, ram, shader |  |
| 2306 | overlay: show how far VRAM usage exceeds the DXGI budget in F9 | ELIGIBLE-SHADER | P3-memory | failed, memory, rendering, vram |  |
| 2327 | Ignore zero VRAM budgets in streaming pressure decisions | ELIGIBLE-GENERAL | P3-memory | vram |  |
| 2328 | Avoid temporary host-list vectors in submission paths | ELIGIBLE-GENERAL | P3-memory |  |  |
| 2329 | Release completed allocator leases outside command-list pool locks | ELIGIBLE-GENERAL | P3-memory |  |  |
| 2440 | Avoid allocating sort keys for short deferred list batches | ELIGIBLE-GENERAL | P3-memory |  |  |
| 2453 | Return unpublished single descriptors to the correct batch after an upload refusal | ELIGIBLE-SHADER | P3-memory | failure, fix, pipeline, shader, visual |  |
| 2454 | Avoid a temporary level vector when completing streamed mip changes | ELIGIBLE-SHADER | P3-memory | pipeline, shader, texture |  |
| 2458 | feat(overlay): add Windows GDI CJK glyph rasterizer and opt-in zh-CN localization for F9/F10 overlays | MIXED | P3-memory | config, launcher, linux, pipeline, proton, reflex |  |
| 2489 | perf: faster title copies under Wine, and LARP_CORES=split | MIXED | P3-memory | avx2, draw, failed, fsr, linux, memory |  |
| 2529 | Experimental: make `LARP_RT=off` usable (port of Darner's ray-tracing-off fill-ins) | MIXED | P3-memory | dlss, draw, fsr, launcher, memory, nvidia |  |
| 2547 | feat(hle): add VODKA's options to the game's own Settings menu | MIXED | P3-memory | launcher, linux, memory, nvidia, pipeline, proton |  |
| 2552 | pipeline: count paging-file growth room as commit headroom (#1657) | MIXED | P3-memory | failed, linux, memory, pipeline, proton, ram |  |
| 2554 | Fix falling rain: weather particle draws read zeros | MIXED | P3-memory | amd, draw, fix, linux, memory, pipeline |  |
| 2565 | pipeline: LARP_LEAN_SHADERS to run listed programs unpromoted (and turn the sun-tile guard off) | MIXED | P3-memory | amd, dlss, fixes, linux, memory, nvidia |  |
| 274 | feat(overlay): Simplified and Traditional Chinese for the in-game overlays (F9 / F10) | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendered, settings, ui |  |
| 298 | Add Persian localization for the launcher and overlays | MIXED | P4-shader/visual | launcher, linux, pipeline, renderer, settings |  |
| 303 | Fix wrapped 5K lighting tiles and checkerboard vehicle reflections | MIXED | P4-shader/visual | dlss, fix, fsr, pipeline, pixel, rtx |  |
| 403 | mip_bias: make LARP_MIP_BIAS=auto apply to the samplers the title keeps (#256) | MIXED | P4-shader/visual | dlss, draw, error, fsr, launcher, settings |  |
| 425 | perf(shader): reduce DXIL optimization and bitcode writing time | MIXED | P4-shader/visual | amd, failed, settings, shader |  |
| 437 | feat(overlay): add adjustable opacity | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, settings |  |
| 482 | fix(shader): replace non-ASCII em-dash in 940c2635dc1312f4.compute.hlsl | ELIGIBLE-SHADER | P4-shader/visual | error, fails, fix, shader |  |
| 487 | feat(settings): optional painted F10 menu look (menu_look) | ELIGIBLE-SHADER | P4-shader/visual | controller, input, render, settings |  |
| 514 | perf(subrender): split the lighting phase three ways and schedule heaviest phases first | ELIGIBLE-SHADER | P4-shader/visual | draw, fix, render |  |
| 521 | feat(launcher): add named settings profiles | ELIGIBLE-SHADER | P4-shader/visual | fails, launcher, settings, shader |  |
| 563 | Support SV_Barycentrics interpolation modes | ELIGIBLE-SHADER | P4-shader/visual | input, shader |  |
| 574 | Stabilize ray-traced sun shadows with nearest-hit traversal | ELIGIBLE-SHADER | P4-shader/visual | artifact, fixed, pixel, shaders, startup |  |
| 618 | feat(overlay): let players choose the F9 panel corner | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendering, settings |  |
| 628 | fix(launcher): warn about incomplete bundled shader packs | ELIGIBLE-SHADER | P4-shader/visual | fix, launcher, renderer, shader, ui |  |
| 658 | feat(window): allow selecting the game display at launch | ELIGIBLE-SHADER | P4-shader/visual | render |  |
| 671 | build: separate PGO training and verify WaveMatch shader packages | MIXED | P4-shader/visual | audio, launcher, linux, nvidia, pipeline, shader |  |
| 672 | fix(gpu): keep frame waits on the original tick deadline | MIXED | P4-shader/visual | dlss, fix, launcher, macos, pipeline, rtx |  |
| 759 | feat(input): offer gentler low-strength DualSense rumble | ELIGIBLE-SHADER | P4-shader/visual | input, launcher, pipeline, settings |  |
| 760 | Add opt-in Simplified Chinese to in-game overlays | ELIGIBLE-SHADER | P4-shader/visual | failed, launcher, pipeline, settings |  |
| 790 | Show how many mods loaded while the game loads | ELIGIBLE-SHADER | P4-shader/visual | failed, launcher, pipeline |  |
| 831 | docs: correct the shader guide's log lines and document the CLI, runtimes, settings.ini and manual build | MIXED | P4-shader/visual | fixed, reflex, settings, shader, xess |  |
| 839 | fix(launcher): add a processor check for AVX2 (#815) and fix five bindings, pagefile and MFG settings bugs | MIXED | P4-shader/visual | avx2, launcher, linux, save, settings, shaders |  |
| 864 | feat(overlay): draw the F9 panel and pipeline banner in Chinese (v0.6.3) | ELIGIBLE-SHADER | P4-shader/visual | draw, launcher, pipeline, settings, shader, ui |  |
| 904 | gpu: split large indirect dispatches into eight parts (#502, #508) | ELIGIBLE-SHADER | P4-shader/visual | draw, fixes, render |  |
| 972 | Offer DLSS frame generation up to 6x where Streamline reports it (RTX 50) | MIXED | P4-shader/visual | dlss, fsr, launcher, nvidia, pipeline, rtx |  |
| 973 | Document the F10 workaround for flickering daylight strips | MIXED | P4-shader/visual | dlss, flickering, proton, rendering, rtx, settings |  |
| 996 | shaders: complete ray tracing support and RT shadows (v0.6.3) | ELIGIBLE-SHADER | P4-shader/visual | pipeline, shaders |  |
| 1000 | fix(launcher): translate save import and preset confirmation messages | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendered, save, settings |  |
| 1036 | feat(launcher): add custom environment variables option (#1026) | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, save, shaders |  |
| 1054 | Add Standard and Classic key layouts, expand vehicle controls and fix taskbar focus loss | ELIGIBLE-SHADER | P4-shader/visual | input, launcher, pipeline, settings |  |
| 1066 | Fix shader load hoisting and Wine buffer descriptors | MIXED | P4-shader/visual | fix, linux, shader |  |
| 1068 | Port larp fixes and features: shader fixes, FOV, screen effect and HDR settings, Discord presence, screen choi | MIXED | P4-shader/visual | amd, audio, launcher, pipeline, settings, shader |  |
| 1082 | feat(dualsense): LARP_DS_RUMBLE=v2|off and LARP_DS_TRIGGER_RUMBLE=off | MIXED | P4-shader/visual | linux, pipeline, shader |  |
| 1093 | fix(map): show only the map's own cursor ring, not the Windows arrow with it | ELIGIBLE-SHADER | P4-shader/visual | fix, pipeline, shader |  |
| 1099 | gpu: honor the secondary console sampler LOD bias | MIXED | P4-shader/visual | fixed, pso, rx 7800, settings, shader, visual |  |
| 1111 | feat(settings): add object detail distance steps between 1 and 1.5 (#626) | MIXED | P4-shader/visual | fails, launcher, linux, pipeline, rtx, settings |  |
| 1119 | gpu: avoid locking on repeated copy fence checks for tile mappings | MIXED | P4-shader/visual | radeon, rx 7800, shader |  |
| 1148 | feat(input): play the title's trigger effects on Xbox Impulse Triggers | ELIGIBLE-SHADER | P4-shader/visual | input, launcher, pipeline, settings, shader |  |
| 1181 | fix(launcher): translate three backend messages the UI showed raw or wrong | ELIGIBLE-SHADER | P4-shader/visual | error, failed, launcher, pipeline, shader |  |
| 1197 | Run the sun's tiled shadow passes with paired lanes (-0.5 to -0.7 ms on RTX 5080) | MIXED | P4-shader/visual | dlss, failure, linux, nvidia, proton, rtx |  |
| 1207 | fix(shader): stop IsInf/IsZero class checks from disabling FAST_MUL_LEGACY | ELIGIBLE-SHADER | P4-shader/visual | failed, fix, shader |  |
| 1219 | feat(overlay): localize the F10 settings menu in all launcher languages | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, render, settings, shader, ui |  |
| 1225 | Fix blocky sun shadows on faces and stale sky tiles in fog | MIXED | P4-shader/visual | amd, dlss, fail, fix, nvidia, pipeline |  |
| 1264 | Fix (Audio): Fix for Realtek Audio EQ being bypassed | ELIGIBLE-SHADER | P4-shader/visual | audio, config, fails, render |  |
| 1271 | fix(settings): LARP_UPSCALER_SCALE accepts the upscaler mode words | MIXED | P4-shader/visual | amd, dlss, failed, input, nvidia, pipeline |  |
| 1272 | fix(gpu/descriptor): keep sampler heap linear fallbacks and size the null-fill block to the fill | MIXED | P4-shader/visual | amd, failed, fix, nvidia, pipeline, proton |  |
| 1276 | fix(hle): run the storage workers level with the list translators | MIXED | P4-shader/visual | audio, dlss, draw, error, pipeline, radeon |  |
| 1281 | feat(mnk): add menu-only MenuTabLeft and MenuTabRight bindings (#1261) | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, settings, shader, ui |  |
| 1283 | feat(gameinput): add DualSense rumble gain and motor mirroring (#1087) | ELIGIBLE-SHADER | P4-shader/visual | controller, pipeline, shader, startup |  |
| 1286 | Frame generation: keep the HUD and layer panels out of interpolation ("HUD apart") | MIXED | P4-shader/visual | dlss, draw, fsr, launcher, rtx, settings |  |
| 1287 | Add HDR peak brightness, black level, brightness and HUD brightness settings | MIXED | P4-shader/visual | dlss, launcher, linux, neural rendering, pipeline, pixel |  |
| 1289 | Dlss5 v0.7.0 | ELIGIBLE-SHADER | P4-shader/visual | fix, pipeline, rendering, settings, shader |  |
| 1296 | perf(gpu): raise the title's mip job limits by the frames it misses | MIXED | P4-shader/visual | dlss, fixes, hitch, pipeline, rtx, rx 9070 |  |
| 1314 | fix(gpu): preserve warm pipeline manifests across launch contexts | ELIGIBLE-SHADER | P4-shader/visual | input, pipeline, render, save, settings, shader |  |
| 1344 | Speed up PostFX shader name checks before cache lookup | ELIGIBLE-SHADER | P4-shader/visual | input, rendering, shader, startup |  |
| 1379 | feat(launcher): add Old cache cleanup setting and update prompt (#1273) | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, settings, shaders |  |
| 1381 | feat(launcher): add a headless Play shortcut for Playnite and other front-ends | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, save, shader |  |
| 1396 | fix(gpu): hit-test menu slider against rendered backbuffer size | ELIGIBLE-SHADER | P4-shader/visual | failed, fix, rendered, settings |  |
| 1416 | Clarify CPU submission time, base frame rate and async compute logs | MIXED | P4-shader/visual | amd, dlss, failed, linux, pipeline, reflex |  |
| 1418 | feat(): Adding Discord Rich Presence to the launcher, needs to… | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, rendering, settings, shader |  |
| 1428 | fix(loader): recover a frame batch take when the context pool is empty | MIXED | P4-shader/visual | error, fix, launcher, linux, pipeline, rtx |  |
| 1432 | hle: map swapped mouse buttons before the sample reads them | ELIGIBLE-SHADER | P4-shader/visual | failed, fixed, pipeline, shader |  |
| 1440 | fix(input): turn the input method off for the game window (#1433) | ELIGIBLE-SHADER | P4-shader/visual | fix, input, pipeline, rendering, shader |  |
| 1492 | Test pager releases between sampling and waiter registration | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 1500 | Check glass prepass IDs against the shader RDNA2 classifier | ELIGIBLE-SHADER | P4-shader/visual | failed, shader |  |
| 1501 | Keep scaled HUD rendering available at 4K | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendering, settings, ui |  |
| 1503 | Collect exposure readbacks without cloning every written texture | ELIGIBLE-SHADER | P4-shader/visual | texture |  |
| 1504 | Reuse decoded graphics states during drawn-shader preparation | ELIGIBLE-SHADER | P4-shader/visual | fixture, pipeline, shader, startup |  |
| 1521 | Test a valid-looking pipeline hint at the reader chunk boundary | ELIGIBLE-SHADER | P4-shader/visual | draw, failed, fixture, input, pipeline |  |
| 1523 | Test placed texture descriptor address width and mip generations | ELIGIBLE-SHADER | P4-shader/visual | failed, texture |  |
| 1525 | Fold literal zero in legacy shader products and preserve non-finite sign masks | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 1526 | Keep automatic Play bound to the requested shader inputs | ELIGIBLE-SHADER | P4-shader/visual | fixes, launcher, settings, shader |  |
| 1528 | Run runtime and shader integration tests in one Cargo command | ELIGIBLE-SHADER | P4-shader/visual | failure, launcher, shader, startup |  |
| 1529 | Keep pipeline progress responsive when the worker queue is busy | ELIGIBLE-SHADER | P4-shader/visual | pipeline, startup |  |
| 1538 | Keep HDR paper white changes out of pipeline cache identity | ELIGIBLE-SHADER | P4-shader/visual | pipeline, settings, shader, visual |  |
| 1540 | Show the GPU budget at each texture pressure transition | ELIGIBLE-SHADER | P4-shader/visual | texture |  |
| 1554 | Limit classifier override cache changes to the three affected shaders | MIXED | P4-shader/visual | amd, draw, nvidia, pipeline, rtx, shaders |  |
| 1559 | Make per-driver native PSO caches opt-in and retain shared warm-up hits by default | MIXED | P4-shader/visual | amd, proton, pso, rtx, settings, startup |  |
| 1561 | Round NVIDIA point samples for the min/max shadow pyramid | MIXED | P4-shader/visual | geforce, launcher, nvidia, radeon, rendered, rtx |  |
| 1578 | Preserve secondary LOD bias and offer minimum anisotropic filtering | MIXED | P4-shader/visual | launcher, nvidia, pipeline, rx 6700, shaders, ui |  |
| 1579 | Hide stale shader results when preparation inputs change | ELIGIBLE-SHADER | P4-shader/visual | failure, shader |  |
| 1588 | fix(hle): keep the title's idle-priority threads above the driver's background compiler | MIXED | P4-shader/visual | dlss, fix, fsr, hitches, rtx, rx 9070 |  |
| 1590 | Keep explicit ray-tracing overrides in launcher runs | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 1593 | Reuse pending write indexes and bounded submission snapshots | ELIGIBLE-SHADER | P4-shader/visual | texture |  |
| 1617 | Reduce CPU work decoding warm pipeline manifest keys | ELIGIBLE-SHADER | P4-shader/visual | input, pipeline, startup |  |
| 1641 | overlay/launcher: add Simplified Chinese F10 menu, CJK font rendering, and LARP_OVERLAY_LANG | MIXED | P4-shader/visual | config, launcher, rdna, rendering, settings |  |
| 1646 | feat(display): add live FreeSync and G-SYNC pacing to Graphics and F10 | MIXED | P4-shader/visual | amd, dlss, fsr, geforce, input, launcher |  |
| 1652 | Weather: season override, Rain Fix and F10 weather/time options | ELIGIBLE-SHADER | P4-shader/visual | launcher, save, settings, shader |  |
| 1670 | Hide misleading render size estimates when Ultrawide selects the output | ELIGIBLE-SHADER | P4-shader/visual | fixed, launcher, render |  |
| 1685 | Reject DXBC parts that overlap the container header | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 1690 | Validate DXIL program offsets and layouts | ELIGIBLE-SHADER | P4-shader/visual | fixed, shader |  |
| 1700 | Native settings menu: lists and rows that show what they depend on (on top of #1404) | MIXED | P4-shader/visual | controller, dlss, fixes, fsr, neural rendering, rendering |  |
| 1705 | gameinput: turn sustained USB DualSense menu rumble into a single tap | ELIGIBLE-SHADER | P4-shader/visual | audio, draw, input, renderer, settings, texture |  |
| 1726 | Reuse successful offline pipeline checks across identical translations | MIXED | P4-shader/visual | amd, failed, input, launcher, pipeline, rtx |  |
| 1730 | Skip fractional coverage calculations for whole-scale overlay text | ELIGIBLE-SHADER | P4-shader/visual | pixel, rendered |  |
| 1742 | Cache descriptor list use on each host pipeline | ELIGIBLE-SHADER | P4-shader/visual | pipeline, shader |  |
| 1743 | Use a single first-bind lookup for PSO reporting and retention | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, pso |  |
| 1744 | Reuse shader store analysis after indirect draws | ELIGIBLE-SHADER | P4-shader/visual | pipeline, pso, shader |  |
| 1750 | Wake the texture cache writer only when its queue becomes nonempty | ELIGIBLE-SHADER | P4-shader/visual | shutdown, texture |  |
| 1756 | Fix photo mode PNG export | ELIGIBLE-SHADER | P4-shader/visual | fix, pipeline, save, settings, shader |  |
| 1762 | Count queue contention against bounded pipeline waits | ELIGIBLE-SHADER | P4-shader/visual | pipeline |  |
| 1764 | fix(input): FollowPadLayout = 0 presses and labels pad buttons as written | ELIGIBLE-SHADER | P4-shader/visual | controller, input, pipeline, settings, shader |  |
| 1767 | Recover quad pipeline preload priority from exact usage history | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, shader |  |
| 1778 | Look up a preloaded quad pipeline before cloning its shader list | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, shader |  |
| 1779 | Avoid synchronously loading draw history when reporting pipeline stalls | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, shader |  |
| 1786 | Skip the draw history writer for previously persisted pipeline keys | ELIGIBLE-SHADER | P4-shader/visual | draw, failed, pipeline, startup |  |
| 1795 | perf(shader): use transitive finiteness analysis for legacy_mul in class-checking shaders | ELIGIBLE-SHADER | P4-shader/visual | pixel, shader |  |
| 1827 | feat(overlay): add optional vehicle speedometer overlay (LARP_SPEEDOMETER) | ELIGIBLE-SHADER | P4-shader/visual | pixel, renderer |  |
| 1828 | Skip the rectangle lookup for ordinary non-indexed draws | ELIGIBLE-SHADER | P4-shader/visual | draw, failed, pipeline |  |
| 1831 | feat(settings): streamline launcher and in-game settings with integrated controller calibration | MIXED | P4-shader/visual | dlss, input, launcher, linux, nvidia, pipeline |  |
| 1839 | dlssfg: add direct NGX DLSS-G with dedicated present_queue GPU-fence pacer | MIXED | P4-shader/visual | amd, dlss, failed, fsr, linux, nvidia |  |
| 1842 | Acknowledge interactive capture requests with the target frame number | MIXED | P4-shader/visual | failed, input, linux, pipeline, shader |  |
| 1843 | Track frame times and GPU waits in a bounded session timeline | MIXED | P4-shader/visual | input, launcher, linux, renderer |  |
| 1847 | Add opt-in D3D12 frame capture and offline replay with RenderDoc | MIXED | P4-shader/visual | linux, renderdoc, shutdown |  |
| 1850 | perf(shader): keep CS_GenerateShadowMasks* body wave-local on Wave32 (~58x faster in hair close-ups) | MIXED | P4-shader/visual | amd, dlss, failed, fixes, linux, nvidia |  |
| 1862 | Add Nintendo Switch button prompts in Controls | ELIGIBLE-SHADER | P4-shader/visual | draw, input, launcher, renderer, settings, shader |  |
| 1875 | kbm: optional LmbMelee, fire key melees unless LT is held | ELIGIBLE-SHADER | P4-shader/visual | controller, input, pipeline, settings, shader |  |
| 1887 | overlay: add panel_corner setting (LARP_PANEL_CORNER) for F9 corner placement | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, settings |  |
| 1895 | Add ANR frame generation as a fourth frame generator | MIXED | P4-shader/visual | dlss, fsr, input, launcher, nvidia, rendering |  |
| 1903 | Launcher: show cumulative playtime on the Play page | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 1918 | Estimate remaining shader preparation time in the launcher | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 1921 | Accept a launch-time resolution preset in vodka run | ELIGIBLE-SHADER | P4-shader/visual | fail, launcher, shader, startup |  |
| 1923 | Defer dynamic season sync during scripted weather handoffs | ELIGIBLE-SHADER | P4-shader/visual | fix, save, shader |  |
| 1924 | Offer DLSS startup recovery after an NVIDIA NGX access violation | MIXED | P4-shader/visual | dlss, fsr, launcher, ngx, nvidia, settings |  |
| 1953 | Reuse grouped GPU copy-back ranges when only one flight writes | MIXED | P4-shader/visual | dlss, fsr, hitch, input, rendered, rtx |  |
| 1960 | Compare PresentMon captures with a standalone frame-time report | ELIGIBLE-SHADER | P4-shader/visual | error, hitches, launcher, rendering, shader |  |
| 1967 | settings: grouped graphics presets, one search and clearer launcher tabs | MIXED | P4-shader/visual | controller, dlss, draw, launcher, linux, nvidia |  |
| 1975 | Wrap wave32 graphics lane IDs on wider host waves | MIXED | P4-shader/visual | fails, fsr, input, nvidia, pixel, proton |  |
| 1977 | Test guarded GPU writes across hot block expiry on Wine | MIXED | P4-shader/visual | failed, proton, shader |  |
| 2027 | feat(input): port smooth_steering from larpcity/larp#4329 | ELIGIBLE-SHADER | P4-shader/visual | fixes, input, pipeline, settings, shader |  |
| 2037 | Reduce CPU time spent reading XMA frames | MIXED | P4-shader/visual | audio, dlss, input, macos, pipeline, rtx |  |
| 2061 | gpu/pipeline: shadow draws wait for their pipeline (LARP_SHADOW_WAIT) | MIXED | P4-shader/visual | draw, failed, fixes, pipeline, radeon, rdna |  |
| 2064 | Name the game DLLs missing from the game folder | ELIGIBLE-SHADER | P4-shader/visual | error, launcher, pipeline, shader, startup |  |
| 2086 | fix(launcher): check for a missing Agility SDK before launch | ELIGIBLE-SHADER | P4-shader/visual | fix, launcher, shaders |  |
| 2100 | gpu: support an optional rendered FPS ceiling via LARP_MAX_FPS | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendered, settings |  |
| 2102 | Keep storage and test changes out of translated shader cache keys | ELIGIBLE-SHADER | P4-shader/visual | settings, shader |  |
| 2104 | Offer whole-number frame caps from 20 to 60 FPS in the launcher and F10 | MIXED | P4-shader/visual | launcher, linux, rendered, settings |  |
| 2106 | Add optional saturation control for 8-bit SDR scenes | ELIGIBLE-SHADER | P4-shader/visual | shader, ui, visual |  |
| 2121 | Expose stream-friendly borderless capture in Windows graphics settings | MIXED | P4-shader/visual | config, dlss, launcher, linux, pixel, settings |  |
| 2137 | fix(pipeline): reuse the warm manifest across overlay language changes | MIXED | P4-shader/visual | failed, launcher, linux, pipeline, settings, shader |  |
| 2150 | launcher: distinguish missing shader binding metadata from missing sh… | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 2162 | gpu: allow isolating promoted shader replacements during artifact tes… | ELIGIBLE-SHADER | P4-shader/visual | artifact, save, settings, shader, visual |  |
| 2233 | pipeline: reuse the warm manifest when upscaler SDK folders move | MIXED | P4-shader/visual | dlss, failed, fsr, pipeline, render, settings |  |
| 2243 | feat(overlay): opt-in mouse-to-display turn latency for Frame Warp (LARP_LATENCY=1) | MIXED | P4-shader/visual | dlss, fsr, input, launcher, nvidia, pipeline |  |
| 2321 | launcher: show core-relative paths for missing or damaged runtime files | MIXED | P4-shader/visual | failure, launcher, renderer, rx 570, startup |  |
| 2325 | Add pure-Rust gyro aiming (DS4/DualSense/SDL3, gravity fusion, activation, accel) | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, settings, shader |  |
| 2334 | launcher: add five independent Quality & World presets | MIXED | P4-shader/visual | draw, launcher, linux, settings, texture, visual |  |
| 2384 | Better wired DualSense and Edge feedback with guided launcher tests | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, settings |  |
| 2410 | fix(ultrawide): draw the borderless letterbox in one window under Wine | MIXED | P4-shader/visual | dlss, draw, fix, fsr, launcher, linux |  |
| 2412 | fix(gameinput): raise poll thread priority to ABOVE_NORMAL on Windows | MIXED | P4-shader/visual | controller, failed, input, linux, shader |  |
| 2422 | VR headsets (experimental): depth-based stereo, headset link and head tracking (LARP_VR) | MIXED | P4-shader/visual | amd, dlss, fails, fsr, linux, nvidia |  |
| 2443 | DualSense: enhanced adaptive triggers with an F10 Triggers page | ELIGIBLE-SHADER | P4-shader/visual | controller, launcher, pipeline, settings, shader |  |
| 2452 | launcher: add Xbox and PlayStation controller navigation | MIXED | P4-shader/visual | input, launcher, linux, settings, visuals |  |
| 2464 | Fit the sniper scope to the screen height on ultrawide | MIXED | P4-shader/visual | amd, failure, fixed, launcher, linux, pipeline |  |
| 2485 | Name the compiler and the fix when DXC is too old for HLSL 2021 | ELIGIBLE-SHADER | P4-shader/visual | error, fails, launcher, shaders |  |
| 2495 | Fix full trigger pulls and rumble for the new Steam Controller | ELIGIBLE-SHADER | P4-shader/visual | controller, fix, pipeline, rendering, shader |  |
| 2509 | Reuse the warm manifest when tuning RT pool size or alias overlap | MIXED | P4-shader/visual | launcher, linux, pipeline, proton, save, settings |  |
| 2510 | fix(ultrawide): opt-in UI plane at the ultrawide UI size for the pause map (LARP_UW_MAP=plane) | MIXED | P4-shader/visual | amd, fix, launcher, pipeline, rtx, settings |  |
| 2511 | perf(shader): unwrap legacy_mul zero guards whose users all map NaN to 0 | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 2517 | pipeline: 16-shard packfile cache & smooth ETA timer | ELIGIBLE-SHADER | P4-shader/visual | failed, pipeline, shaders |  |
| 2522 | Keep the last good on-foot pad layout instead of falling back to Classic (#1304) | ELIGIBLE-SHADER | P4-shader/visual | controller, fixes, pipeline, settings, shader |  |
| 2541 | feat(hle): third-person FOV settings, on foot and in a vehicle | ELIGIBLE-SHADER | P4-shader/visual | failed, pipeline, settings, shader |  |
| 2553 | settings: list the keys this version doesn't know, and mark them in settings.ini (#1999) | MIXED | P4-shader/visual | antilag, fails, launcher, pipeline, settings, shader |  |
| 2566 | Toggleable Frame Pacer | MIXED | P4-shader/visual | amd, dlss, fsr, launcher, pipeline, render |  |
| 2571 | gpu: apply sun-tile unpromoted compute guard across all GPU vendors (#2516) | MIXED | P4-shader/visual | amd, artifacts, failed, fixes, nvidia, pipeline |  |
| 2585 | Fix flickering dark strips on water in the tiled local-light pass | MIXED | P4-shader/visual | amd, dlss, failure, fix, flickering, nvidia |  |
| 2597 | Add opt-in Wooting analog driving and WASD navigation in F10 | MIXED | P4-shader/visual | input, launcher, linux, pipeline, proton, renderer |  |
| 217 | Add native DLSS 5×, 6× and Dynamic Multi Frame Generation | MIXED | P5-launcher/UX/diagnostics | dlss, fixed, fsr, launcher, nvidia, rtx |  |
| 297 | DLSS frame generation: allow 5x and 6x where Streamline reports them (RTX 50) | MIXED | P5-launcher/UX/diagnostics | dlss, fsr, launcher, linux, rtx, settings |  |
| 382 | build: treat empty inherited CARGO_* variables as unset in build-release.ps1 | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, fails, launcher |  |
| 401 | launcher: add MMCSS health check to PC Setup | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher |  |
| 413 | launcher: HDR peak brightness and paper white options (#318) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config, input, launcher |  |
| 440 | perf(gpu): fix words_for TLS shape-cache bypass / double hash and cut descriptor hot-path allocs & div | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | failures, fix |  |
| 501 | feat: local achievements (notices, in-game list, no network) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input, save, settings |  |
| 544 | feat(dualsense): PS5 DualSense behaviour through SDL | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher, settings |  |
| 582 | feat: add GTA+ unlock option | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 617 | feat(input): toggle the settings menu with controller shortcuts | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, settings |  |
| 636 | feat(input): support controller-only gameplay while keeping menu keys | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input |  |
| 660 | feat(launcher): add a quick play desktop shortcut | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, launcher, settings |  |
| 661 | Unlimited frame-rate cap (and LARP_FRAME_RATE above 60) | MIXED | P5-launcher/UX/diagnostics | dlss, fsr, launcher, reflex, rtx, settings |  |
| 867 | feat(launcher): add optional Discord Rich Presence | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 897 | mnk: add a doubletap SprintMode (#321) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixes, launcher, settings |  |
| 899 | mnk: take the first key when a single-key action lists several (#712, #496) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input, launcher, save |  |
| 913 | Add optional GTA V PC flight keys (PcFlight) | MIXED | P5-launcher/UX/diagnostics | amd, input, launcher, rtx, settings |  |
| 1072 | Add Lithuanian launcher language (lt locale) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config, launcher, ui |  |
| 1084 | kbm: keyboard & mouse play over bindings.ini (key prompts, menu mouse, vehicle keys, per-mode layouts) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, fixes, input |  |
| 1120 | feat: choose the monitor for borderless fullscreen | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 1341 | Add a Performance overlay type setting to the launcher and F10 menu | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 1361 | feat(input): navigate the phone with the mouse wheel and confirm with Shift while driving | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher |  |
| 1404 | VODKA's settings as a tab of the game's own settings menu (LARP_NATIVE_MENU=1, build 1.0.2.1) | ELIGIBLE-SHADER | P5-launcher/UX/diagnostics | audio, draw, save, settings |  |
| 1497 | Document a workaround for local shadow rectangles | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 1506 | Fix mouse and controller input around the game menu | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, settings |  |
| 1518 | Offer 2560×1080 without advertising unsupported Series S native mode | MIXED | P5-launcher/UX/diagnostics | dlss, launcher, linux, ui |  |
| 1519 | Anchor frame-event waits and poll timeouts to the sampled clock | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | hitch_frame_wait |  |
| 1527 | Pause frame generation and hide inactive options under TAAU | MIXED | P5-launcher/UX/diagnostics | dlss, fsr, launcher, ui |  |
| 1582 | Reuse bounded copy plans and skip redundant step scans | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, ui |  |
| 1591 | Protect external bindings edits from stale launcher saves | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, save, settings |  |
| 1600 | fix(mnk): recapture escaped mouse cursor and preserve Space/jump input | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher |  |
| 1636 | hle: default AimVignette off and support LARP_NO_AIM_VIGNETTE | MIXED | P5-launcher/UX/diagnostics | failed, rdna, settings |  |
| 1648 | fix(controls): match GTA VI Default scheme and add Standard/Classic presets | MIXED | P5-launcher/UX/diagnostics | controller, launcher, rdna, settings |  |
| 1706 | test(core): cover repository escape through Windows junctions | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config |  |
| 1717 | test(loader): cover malformed relocation block bounds | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config |  |
| 1725 | fix(gameinput): keep DualSense trigger resistance when vibration strength is 0 | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher, settings |  |
| 1833 | Enable Exit Game under Pause → Game on build 1.0.2.1 | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input, launcher, save |  |
| 1888 | settings: list ignored settings.ini values in startup summary (#1859) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings, startup |  |
| 1908 | Use the mouse wheel on the vehicle radio wheel and the phone | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixes, launcher |  |
| 1914 | Make the first-person camera shortcut configurable | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 1947 | settings: clamp out-of-list numeric settings.ini values to nearest choice | MIXED | P5-launcher/UX/diagnostics | dlss, failed, fixes, fsr, settings, xess |  |
| 1954 | Add Vietnamese launcher language | MIXED | P5-launcher/UX/diagnostics | config, launcher, linux, settings |  |
| 1985 | Add quality presets and profiles | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher |  |
| 1993 | Report frame generation waits separately on long frames | MIXED | P5-launcher/UX/diagnostics | error, failure, fsr, nvidia, proton, radv |  |
| 1994 | Read mouse buttons as logical when primary and secondary are swapped | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fail |  |
| 2013 | fix(scripts): accept a runtime DLL that an installed driver's catalog also lists | MIXED | P5-launcher/UX/diagnostics | failure, fix, launcher, nvidia, xess |  |
| 2103 | Add unlimited host frame pacing without overriding the simulation timer | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher |  |
| 2105 | Add opt-in DualSense rumble mirroring and gain for HID and SDL | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 2107 | Remember the launcher’s maximized state across sessions | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, startup |  |
| 2153 | gpu: isolate translator priority from power throttling for A/B tests | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixed, settings, startup |  |
| 2283 | launcher: retry a reset connection once before reading an update down… | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, failures, launcher |  |
| 2316 | launcher: isolate ignored settings.ini entries in Logs | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings, ui |  |
| 2320 | launcher: find the frame-rate cap by FPS limit and target | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings, ui |  |
| 2388 | launcher: skip the pre-update save backup when saves is a link | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, launcher, save |  |
| 2415 | gameinput: select DualSense rumble mode by firmware and handle start/stop | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, input, settings |  |
| 2520 | launcher: retry the main window visible when hidden WebView2 creation fails | MIXED | P5-launcher/UX/diagnostics | controller, error, launcher, linux, rtx |  |
| 2530 | launcher: allow lucia.st mirror redirect host in allowed_update_url (#2490) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fail, fixes, launcher |  |
| 447 | docs: describe build-deps.ps1, the Rust host toolchain and GNU builds | ELIGIBLE-GENERAL | P6-performance |  |  |
| 512 | perf(hle): wake job workers when the main thread joins an unfinished task graph (LARP_JOIN_WAKE) | ELIGIBLE-GENERAL | P6-performance |  |  |
| 513 | perf(hooks): SysDependency worker wake/sleep through WaitOnAddress instead of events (LARP_JOB_FUTEX) | ELIGIBLE-GENERAL | P6-performance |  |  |
| 678 | perf(gpu): reuse submission buffers and stop at the first unfinished flight | ELIGIBLE-GENERAL | P6-performance |  |  |
| 830 | fix(ci): catch remote scripts piped into iex and stop counting release links as attached logs | ELIGIBLE-GENERAL | P6-performance | fix |  |
| 1002 | Make DualSense haptics actually work | ELIGIBLE-GENERAL | P6-performance | audio, controller, fix |  |
| 1154 | fix(ci): catch remote scripts piped into iex in the anti-malware guard | ELIGIBLE-GENERAL | P6-performance | fails, fix |  |
| 1160 | rt: keep ALLOW_COMPACTION on in-place AS updates on non-NVIDIA hosts | MIXED | P6-performance | amd, nvidia, radeon, rdna, rx 7800 |  |
| 1210 | perf(gpu): disable EcoQoS throttling on lander/relay and add LARP_LATE_MOST override | MIXED | P6-performance | amd, failed, nvidia |  |
| 1398 | Recheck the streaming budget under the pager lock | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1399 | Use the full reporting interval for Submit Ahead averages | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1401 | Reduce atomic increments on full pager releases | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1423 | larp-gpu: make Object::release return the post-decrement count from one atomic op | ELIGIBLE-GENERAL | P6-performance | failure |  |
| 1424 | larp-gpu: wrap the setnames ring with a mask instead of a modulo (LIMIT is a power of two) | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1520 | Reuse presentation plane lists in frame generation | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1522 | Exercise configured upload gaps and staging stripe coverage | ELIGIBLE-GENERAL | P6-performance | fail |  |
| 1584 | Keep DirectStorage readers asleep for empty and status-only submissions | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1633 | gpu: enable even frame pacing by default (LARP_EVEN_PACING) | MIXED | P6-performance | failed, fixed, hitch, rdna |  |
| 1671 | Extend sequential mip storage completions in place | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1708 | fix(formats): reject empty ABC class name segments | ELIGIBLE-GENERAL | P6-performance | fix, input |  |
| 1715 | Cache repeated HDR10 overlay colours without scanning ahead | ELIGIBLE-SHADER | P6-performance | pixel |  |
| 1729 | Reuse smoothed overlay glyphs across panel redraws | ELIGIBLE-GENERAL | P6-performance | input |  |
| 1845 | Run isolated A/B scenarios with a shared controller script | MIXED | P6-performance | controller, failure, input, linux |  |
| 1915 | Honor VehicleAutoCenter off during controller-only play | ELIGIBLE-GENERAL | P6-performance | controller |  |
| 1916 | Allow instant mouse triggers in paired minigames | ELIGIBLE-GENERAL | P6-performance |  |  |
| 2127 | gpu: count startup pipelines completed before the progress thread runs | MIXED | P6-performance | proton, startup |  |
| 2215 | host: avoid downgrading larp-relay/larp-land from HIGHEST to ABOVE_NORMAL in boost_mmcss_games | ELIGIBLE-GENERAL | P6-performance | fails, startup |  |
| 2247 | Test mesh root signatures on older Windows system serializers | ELIGIBLE-GENERAL | P6-performance | error, fails |  |
| 2260 | Skip DirectStorage payload checksums for records beyond the cache cap | ELIGIBLE-GENERAL | P6-performance |  |  |
| 2303 | gameinput: mute controller feedback while keyboard or mouse is active | ELIGIBLE-GENERAL | P6-performance | controller, fixes, input |  |

## Ranked eligible + mixed issues (Phase 3 queue)

| # | Item | Category | Priority | Matched | Labels |
|---|---|---|---|---|---|
| 34 | Severe Story Mode stutter and multi-second freezes on RTX 2060 in v0.4.7 | MIXED | P1-crash/stability | dlss, draw, freezes, fsr, nvidia, pipeline |  |
| 68 | 0xC0000005 in world (write to reserved memory) - RTX 5080 Laptop, Series S, v0.4.13 | MIXED | P1-crash/stability | crashes, fsr, geforce, memory, nvidia, rtx |  |
| 73 | crashes before launch | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, rtx, shaders, vram | bug |
| 87 | Performance regression since foliage fix | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, draw, launcher, nvidia, ram, rtx | bug |
| 104 | Request: Simplified Chinese localization across launcher, F10 settings, F9 overlay and in-game UI | ELIGIBLE-NVIDIA | P1-crash/stability | crash, ram, rtx, vram | enhancement |
| 122 | [v0.4.15 / Windows NVIDIA] Gameplay stops after ~5 hours, then title watchdog exits with 0xC0000005 at +0x2215 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, hang, memory, nvidia, pso |  |
| 125 | Problem | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, freezes, geforce, nvidia, pipeline | bug |
| 131 | Aiming / gunfights cause ~100 ms hitches at 4K (RTX 4080 Super, 9800X3D) - same pattern as LarpCity #3919 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, pipeline, rtx | bug |
| 134 | [FEEDBACK] v0.4.15 — Extended Performance Report: Series S/X, Ray Reconstruction, VRAM Pressure and PSO Stalls | MIXED | P1-crash/stability | amd, crashes, geforce, memory, nvidia, pipeline | bug |
| 141 | Game crashes while building shaders, behavior is incosistent and hard to pin what is causing it. | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, shaders | bug |
| 148 | map stops game and constant stutters | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 155 | Game crashes on 0.5.0 didnt happen on 0.4.5 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 165 | GPU Driver Reset / Device Removed (0x887A0005) Crash after 15-30 minutes | MIXED | P1-crash/stability | crash, freeze, nvidia, rtx, vram, xess | bug |
| 169 | Game crash , too much CPU usage too . | MIXED | P1-crash/stability | amd, crash, dlss, nvidia, ram, rtx | bug |
| 171 | [0.5.1] Abrupt 0xC0000409 crash ~5-11 min into outdoor gameplay (Series X, RTX 4070 Ti) | MIXED | P1-crash/stability | amd, crash, geforce, memory, nvidia, pipeline |  |
| 194 | [v0.5.2] Windows Defender detects vodka.exe as Trojan | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, rtx, vram | bug,needs-logs |
| 208 | Native DLAA Glitch screen | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 212 | Severe 20+ second stalls, ~0.1–2 FPS drops, and larp_gpu::regions errors when changing upscaler / scaling sett | MIXED | P1-crash/stability | amd, dlss, freezes, memory, nvidia, rendering | bug |
| 224 | v0.5.2: smooth for ~5 min, then massive stutter and keeps growing until it's constant (GPU/CPU/VRAM not maxed) | MIXED | P1-crash/stability | crash, dlss, memory, nvidia, pipeline, rtx | bug |
| 225 | Occasionally Freezes for some seconds at high speeds | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, freezes, nvidia, rtx, texture | bug,needs-logs |
| 226 | [launcher] Crash (0xC0000005 in NVIDIA / Frame Gen driver) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, rtx, vram | bug |
| 243 | [Feature]: GTX 16 / DXR 1.0 preset + streaming memory lend during scripted holds (6 GB cards) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, deadlock, gtx, memory, nvidia, reflex |  |
| 244 | Title: Still crashing on v0.5.4: LLVM ERROR: out of memory (0xC0000409) about 1m20 into "compiling pipelines", | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, dlss, freezes, memory, nvidia, pipeline | bug |
| 251 | [Bug] Frame Generation (2x) silently disables / detaches mid-gameplay without Alt-Tab or window focus loss (v0 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, render, rtx | bug |
| 266 | [v0.5.4] larp_gpu::regions GPU-owned buffer overlaps (descriptor/host.rs:2809 & shadow.rs:3460), unaligned ele | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, memory, nvidia, pipeline, pso | bug |
| 267 | v0.5.4: DLSS-G access violation on window close after 2h54m of story play (RTX 4070 Ti SUPER) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shader | bug |
| 273 | Crashing on Series X version randomly | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, nvidia, ram, vram | bug |
| 280 | DLSS Native (DLAA) on Series X turns glass and reflections into a blocky mosaic | MIXED | P1-crash/stability | amd, artifacts, crash, geforce, nvidia, ram | bug |
| 283 | Look this prompt for cache VFS format | ELIGIBLE-SHADER | P1-crash/stability | corrupted, crash, memory, pipeline, shader | enhancement |
| 285 | ReShade loaded from mods\ -> deterministic 0xc0000005 at larp-image+0x2215c35 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, launcher, nvidia, pipeline, ram | bug |
| 289 | crash when pressing new game in mini-game in the mission 'feng shui | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, freezes, nvidia, rtx, vram | bug |
| 293 | Crashes after running from the police first mission | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, freezes, nvidia, vram | bug |
| 296 | heavy stutter and audio breakup | MIXED | P1-crash/stability | dlss, freezes, nvidia, ram, rtx, texture | bug |
| 299 | Ultrawide + Series X crashes at startup (0x80000003 at +0x56a2afd): back-buffer block sized for LARP_RESOLUTIO | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, renders, rtx | bug |
| 300 | Keeping building pipelines in-game while playing | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug,needs-logs |
| 308 | Crash 0xC000001D (illegal instruction, AVX-encoded bytes) on Ryzen 5800X after minigame context switch | ELIGIBLE-NVIDIA | P1-crash/stability | avx, crash, geforce, nvidia, ram, rtx | bug |
| 310 | issues shadows bug and crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, gtx, nvidia, ram, vram | bug |
| 312 | Port LARP-RT ray-traced shadow and full-resolution reflection fixes | ELIGIBLE-SHADER | P1-crash/stability | fixes, regression, settings, shaders, visual |  |
| 319 | Play ended with exit code -1073741795 (0xc000001d) | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, nvidia, ram, rtx, vram | bug |
| 323 | Intermittent frametime spikes during gameplay with DLSS FG 3× in VODKA 0.5.5 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, nvidia, pipeline, ram, rtx | bug |
| 328 | vodka: Failed | MIXED | P1-crash/stability | amd, crashed, launcher, memory, radeon, rx 7900 |  |
| 329 | game crashed when trying to paint the wall | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, nvidia, ram, render, rtx | bug |
| 333 | [Bug / Crash]: device removed (0x887A0005) every 4–10 minutes at any resolution, upscaler mode, frame generati | MIXED | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shader | bug |
| 334 | Crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, pipeline, ram, rtx, vram | bug |
| 338 | [FEEDBACK] v0.5.4 on RTX 3070 8 GB: 32.2 fps median vs 23.0 on LarpCity v1.3.1-rc.4 (same save, same settings) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, geforce, memory, nvidia, pipeline, rtx |  |
| 341 | Dlss Upscaling or Frame Genration (Only one works when turned the second on, the game crashes) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 355 | [FEEDBACK] v0.5.4 on RTX 3050 Ti Laptop 4 GB: 11.3 fps median vs 3.9 on LarpCity v1.3.0 (same save, closest-po | MIXED | P1-crash/stability | amd, crashes, geforce, memory, nvidia, pipeline |  |
| 357 | crash after couple minutes | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, vram | bug |
| 362 | [Bug] v0.5.5: Switch Pro and BetterJoy virtual Xbox 360 detected, but no menu input | MIXED | P1-crash/stability | amd, crash, geforce, nvidia, ram, rtx | bug |
| 366 | Complete Chinese localization for launcher and in-game overlays | ELIGIBLE-SHADER | P1-crash/stability | fixes, launcher, pipeline, rendered, settings, shader |  |
| 368 | ultrawide: grow the Series X back-buffer pool at non-4K outputs (#299) | ELIGIBLE-GENERAL | P1-crash/stability | crash, failed, fixes |  |
| 372 | [v0.5.5] Pipeline stalls and DLSS-G 2× present skips at 1080p, plus warm-start delay after worker changes | MIXED | P1-crash/stability | amd, draw, geforce, nvidia, pipeline, pso | bug |
| 381 | gpu: GTX 10 (Pascal) support — mesh shader emulation, indirect-light stand-in, RT-miss and SM 6.0 lowering | MIXED | P1-crash/stability | amd, dlss, draw, failing, fsr, gtx |  |
| 383 | gpu: MVFG frame generation for any card, turn reset, and GTX 10 runtime settings (stacked on #381) | MIXED | P1-crash/stability | crashes, dlss, fsr, gtx, pipeline, settings |  |
| 407 | [Crash] Can't start shader prep. | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shader | bug |
| 410 | CRASH | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, rtx, shaders, vram | bug,needs-logs |
| 411 | gpu: launcher option for DRED and a readable device-removed report (#333) | ELIGIBLE-GENERAL | P1-crash/stability | config, crash, launcher |  |
| 415 | launcher: PC Setup check for the DXR ray-tracing tier (#228) | ELIGIBLE-NVIDIA | P1-crash/stability | asserts, fix, gtx, launcher, render, rtx |  |
| 416 | Audio corruption with SMT enabled; fixed by disabling SMT in BIOS | ELIGIBLE-NVIDIA | P1-crash/stability | corruption, dlss, nvidia, ram, rtx, vram | bug |
| 418 | blue line on dlss quality | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 421 | [FEEDBACK] [ v0.5.5/ v0.5.1 / v0.5.2 ] — Extended RTX 3070 Performance Analysis, Frame Generation Recovery and | MIXED | P1-crash/stability | amd, artifact, draw, geforce, memory, nvidia | bug |
| 424 | GPU device removal crash during gameplay after changing settings (DLSS FG 2x / motion blur off) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, rtx, vram | bug |
| 426 | launcher: optional Defender exclusion for the shader cache in PC Setup | ELIGIBLE-SHADER | P1-crash/stability | config, crash, launcher, shader |  |
| 427 | hooks: patch the Series S heap and page rows the Ultrawide toggle already grew (#299 follow-up) | ELIGIBLE-SHADER | P1-crash/stability | crash, fails, fix, rendering |  |
| 428 | [v0.5.5] Crash 0x80000003 when Ultrawide (3440x1440) is combined with Resolution = 2560x1440 (back-buffer budg | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, launcher, nvidia, rtx, vram |  |
| 432 | perf(gpu): lock-free titleviews::shown, view-level alias index, and release safecopy step elision (port larp # | ELIGIBLE-GENERAL | P1-crash/stability | fix, memory, panic |  |
| 433 | [v0.5.5] 10-15 FPS regression compared to v0.5.3 on RTX 5090 | MIXED | P1-crash/stability | amd, crashes, dlss, nvidia, ram, rtx | bug |
| 444 | Win10 + RTX 3080 Ti: GPU device removed after 19-57 min with DLSS frame generation (MFG-Unlocker), 3/3 runs, i | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, pipeline, renderer, rtx |  |
| 445 | shader compiling crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, memory, nvidia, pixel, rtx, shader | bug |
| 446 | major bug with DLLS | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, rtx, vram | bug |
| 449 | [FEEDBACK] [ v0.5.5 ] Ray Reconstruction — Sustained performance degradation, severe frame-time spikes and VRA | MIXED | P1-crash/stability | amd, crash, draw, geforce, memory, nvidia | bug |
| 453 | gpu: fix T-pose flicker when changing outfits | MIXED | P1-crash/stability | amd, fix, flicker, geforce, nvidia, pso |  |
| 457 | Ultrawide issue with DLDSR 2.25x resolution causing a crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 458 | Game froze after arriving at Jason's house | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, nvidia, ram, rtx, vram | bug |
| 475 | Loading game | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, shaders | bug |
| 478 | Crash after 3-5 min  every time 0.5.5 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 481 | Game crash that requires a PC restart | MIXED | P1-crash/stability | crash, dlss, draw, memory, nvidia, pipeline | bug |
| 485 | Gameplay crash - Series S does not support Native/DLAA upscaler mode when not using Native/DLAA upscaler | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 486 | regular crashes after 0.5.0 and subsequent updates | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, shader | bug |
| 488 | 1440p + DLSS FG 2x is CPU-submission bound: 85-95% of frame time the GPU is idle, dense-city draw counts drop  | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, draw, memory, nvidia, pso | bug |
| 489 | [v0.5.5] Device removed (0x887A0004) on 6GB/16GB every 20-40 min; larp rc.4 with same settings does not crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, texture | bug |
| 495 | Game Assertion/Breakpoint Error (0x80000003) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, shader | bug |
| 499 | HELP PLS! GPU Driver Reset / Device Removed (0x887A0005) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, rtx, shader, vram | bug |
| 504 | Crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, pixel, ram, rtx | bug |
| 506 | Crash 0xc0000005 after minutes in game | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 509 | Add support for Shader Model 6.9 / 6.10 ray tracing optimizations alongside NVIDIA RTX Neural Texture Compress | ELIGIBLE-NVIDIA | P1-crash/stability | memory, neural rendering, nvidia, rtx, shader, stability | enhancement |
| 515 | Blue glowing outlines on foliage, boats and shoreline near the sea (water area) | ELIGIBLE-NVIDIA | P1-crash/stability | artifact, crash, dlss, nvidia, ram, rendering | bug |
| 517 | Issue with shader loading | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, nvidia, ram, rtx, shader | bug |
| 518 | DualSense: port larp #1909, #3351 and #3116, launcher options, and a Bluetooth link guard (#214) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, launcher, nvidia, rtx, settings |  |
| 520 | Crashes when loading the pipeline and reason is that Virtual memory usage exceeds 50GB ?! | MIXED | P1-crash/stability | amd, crashes, dlss, memory, nvidia, pipeline | bug |
| 526 | BUG REPORT FOR  DEV 0.5.5 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, freezes, memory, nvidia, render | bug |
| 534 | Crashes with GPU error when everything stable during gameplay | MIXED | P1-crash/stability | crashes, dlss, nvidia, pipeline, pixel, proton | bug |
| 540 | [v0.5.5] 0x80000003 crash when opening smartphone with VI-Ultrawide on Series X 1.0.2.1 (5120x1440) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shaders | bug |
| 542 | My pc turn into potato when im compiling pipelines | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, nvidia, ram, rtx, shaders, vram | bug |
| 545 | [0.5.5] 0x80000003 error after changing hairstyle | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 551 | Deterministic 0x80000003 at +0x4da6315 after a dstorage zlib failure on a valid stream (levels.rpf block decom | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, shaders | bug |
| 552 | Pipelines processing crashes | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, rtx, vram | bug |
| 559 | Reproducible DirectStorage zlib decompression failure (0x8007000D) and assertion at +0x4DA6315 during gameplay | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, geforce, memory, nvidia, rtx, texture | bug |
| 567 | Crash code -2147483645 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug,needs-logs |
| 569 | Every time I compile shaders, my memory is overloaded and crashes | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, memory, nvidia, rtx, shaders, texture | bug |
| 570 | crash during play | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, rtx, shaders, vram | bug |
| 588 | Interior scenes almost completely black: ceiling lights emit no light, only window light visible | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shader | bug |
| 589 | Ultrawide toggle (non-hosted VI-Ultrawide) makes VODKA's capacity hooks skip: write-combined heap, alias pool  | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, draw, nvidia, ram, render | bug |
| 590 | [PERF] i5-9400F + RTX 5050 8 GB: 16 FPS in the open world vs. 30 FPS target — CPU, drawcall, COPY queue and PS | ELIGIBLE-NVIDIA | P1-crash/stability | geforce, memory, nvidia, pipeline, pso, ram |  |
| 605 | Crashing after a few minutes | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, dlss, nvidia, ram, rtx, vram | bug |
| 607 | Crash while compiling pipelines | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, rtx, vram | bug |
| 627 | The launcher report a crash without strating the game "Crash (0xC0000005 access violation)" | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shaders | bug |
| 644 | Async Compute Queue Cause GPU hang Driver disconnect code | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, hang, nvidia, rtx, vram | bug |
| 645 | VODKA 0.6.0 – Persistent graphical corruption, white vehicle windows and checkerboard artifacts on RTX 5070 | MIXED | P1-crash/stability | amd, corruption, geforce, nvidia, pipeline, ram | bug |
| 676 | Offline shader prewarming hangs forever/never finishes | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, hangs, nvidia, pipeline, ram, rtx | bug |
| 680 | Severe FPS Drops and 1–2 Second Freezes During Gunfights | MIXED | P1-crash/stability | dlss, freezes, nvidia, ram, rtx, vram | bug |
| 686 | crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, shaders, vram | bug |
| 689 | Error 0x80000003 - Game Assertion / Breakpoint | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, memory, nvidia, rtx, vram | bug |
| 691 | flashlights bug at nightclub in vice city | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, rtx, shaders, texture | bug,needs-logs |
| 696 | Plane crash then game crashed | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 711 | Game never loads, crashes during compile or stuck at 1 pipeline left | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, pipeline, ram, rtx, vram | bug |
| 715 | Device removed (0x887A0004 / 0x887A0005) on RTX 4060 – same pipeline in flight every crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, pipeline, ram, rtx | bug |
| 718 | [Bug] v0.6.1 update reintroduces replacement shader 191ecaed66eea3b1 on NVIDIA 616.92 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, memory, nvidia, pipeline, rtx |  |
| 728 | CPU usage limited during pipeline compilation | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, pipeline, ram, rtx | bug |
| 730 | Launcher crashes after update | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, vram | bug |
| 733 | Game crashes on vehicle request | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, memory, nvidia, rtx, vram | bug |
| 741 | [v0.6] Compiling pipelines stops at 83499 / 83500 — one short of the total, and the title asserts on entry [v0 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, memory, nvidia, pipeline, rtx, shaders | bug |
| 762 | crash during the middle game | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, vram | bug |
| 763 | crushes | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 777 | [Bug] v0.6.1 crashes during heavy gunfights: 0xC0000005 at title image +0x4F94414 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, geforce, nvidia, ram, rtx, vram |  |
| 782 | [v0.6.1] 0x887A0006 GPU device removed with ray_reconstruction = on (RTX 3080) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 787 | LARP_SUBRENDER_WORKERS=4 crashes with device removed during startup burst | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, error, pipeline, pixel, ram |  |
| 792 | [v0.6.1 RTX 3060] Shader translator panics during first compile, then GPU device removed in game | MIXED | P1-crash/stability | crashed, dlss, fsr, nvidia, pipeline, ram | bug |
| 794 | Diagnostics build crashes (title Breakpad) ~90s into entry | ELIGIBLE-NVIDIA | P1-crash/stability | config, crashes, dlss, draw, pipeline, ram |  |
| 795 | crash Play ended with exit code -1073741674 (0xc0000096) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 797 | Installator takes way too much time | ELIGIBLE-NVIDIA | P1-crash/stability | hang, nvidia, ram, vram | bug,needs-logs |
| 800 | crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 801 | Crashing before opening... On a good machine that already runs LARP at ~25fps | MIXED | P1-crash/stability | amd, crashing, dlss, hangs, nvidia, rtx | bug |
| 809 | RTX 5060 Ti: repeated 0x887A0005 during gameplay with FG on and off, NvAPI_DRS_SaveSettings returns -175 | MIXED | P1-crash/stability | crashes, draw, geforce, memory, nvidia, pipeline | bug |
| 820 | [v0.6.2] Game crashes when entering gameplay after loading - v0.6.1 works fine | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, texture | bug |
| 822 | [Ultrawide] Map cursor is off-center and clicks land ~640 px away at 21:9 (5120×2160) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, nvidia, ram, render, rtx | bug,needs-logs |
| 823 | Crash in every build in 5-10 min of gameplay (The specified device interface or feature level is not supported | MIXED | P1-crash/stability | crash, dlss, nvidia, proton, ram, rtx | bug,needs-logs |
| 824 | Mouse not working once i get on deck | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, rtx, vram | bug |
| 833 | fix(pe): reject TLS callbacks that lie outside the image, and add the crate's first tests | MIXED | P1-crash/stability | error, failed, fix, linux, pipeline, shader |  |
| 841 | Follow-up to #734: Series S 1080p, FG 3x, 3h45m, no crash, title fps median 34 | MIXED | P1-crash/stability | amd, crash, draw, geforce, nvidia, ram |  |
| 845 | Any Fix For Occasional Stutters and Dips | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, rtx, vram | bug |
| 853 | Can't play for more than 5-10 minutes without a crash, usually less time. | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 856 | fix(dstorage): accept zlib blocks whose checksum trailer is cut short | ELIGIBLE-GENERAL | P1-crash/stability | crash, error, failure |  |
| 866 | packs.rpf check from 0.6x? | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, vram | bug,needs-logs |
| 871 | Unstable FPS or freezes in Chapter 1 during the mission in the hospital (at the end of the chapter) | MIXED | P1-crash/stability | amd, dlss, freezes, nvidia, ram, rtx | bug |
| 875 | v0.6.3,v0.6.2,v0.5.5: Persistent loading crash (0xC0000005 execute access violation at caller +0x3CCEB28) afte | ELIGIBLE-NVIDIA | P1-crash/stability | crash, freeze, geforce, memory, nvidia, pipeline | bug |
| 876 | [Bug / Crash] v0.6.2-v0.6.3: reproducible crash at one mission stage (car from container, back off trailer, hi | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, memory, nvidia, render, rtx |  |
| 880 | 30-Second Hang Watchdog (0xC0000005) | MIXED | P1-crash/stability | crashed, dlss, freeze, hang, nvidia, rtx | bug |
| 881 | 0xC0000005 rpf check, it think my rpf is corrupted,but its not ,just modified. | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, vram | bug |
| 883 | Can't start the game | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 884 | Ultrawide at 5120x2160: pause map cursor ring is offset from the screen's centre (UI not scaled, pause_map fix | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, rtx, vram |  |
| 888 | [Bug]: Focus / Dead Eye causes full-screen corruption (v0.6.3, RTX 5070 Laptop) | MIXED | P1-crash/stability | amd, crash, geforce, nvidia, ram, render | bug |
| 894 | Out of memory during pipeline compilation: commit charge hits 78/82 GB at 10k/60k, then host GPU device remove | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, freezes, memory, nvidia, pipeline | bug |
| 895 | mnk: add a Horn key so leaning while driving no longer honks (#278, #814) | ELIGIBLE-GENERAL | P1-crash/stability | asserted, fixes, launcher |  |
| 910 | Crash 0xC0000005 at vodka.exe+0x1c13a7 (reserved, never committed) on 16 GB RAM / 8 GB card; larp #1162 host R | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, memory, nvidia, rtx, texture |  |
| 911 | [v0.5.5] RTX 4070 Laptop 8 GB, 0xC0000005 in nvwgf2umx.dll+0x460be7 during mission Prestream (3 crashes, drive | MIXED | P1-crash/stability | amd, crashes, geforce, memory, nvidia, radeon | bug |
| 914 | vodka: Failed | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, launcher, memory, nvidia, pipeline |  |
| 923 | Add optional L2-activated DualSense gyro aiming | ELIGIBLE-SHADER | P1-crash/stability | config, crashes, launcher, pipeline, shaders |  |
| 927 | [Crash] Boat scene | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shaders | bug |
| 931 | Game Assertion / Breakpoint (0x80000003): Check data\7952987A\crashes.log for the +0x offset, or verify your g | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, freezes, nvidia, rtx, vram | bug |
| 941 | Vodka v0.6.3 crash: host GPU device removed 0x887A0005 during gameplay (latest build, 3440x1440) | MIXED | P1-crash/stability | crash, dlss, fsr, nvidia, ram, rtx | bug |
| 950 | Game Crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 953 | [Performance feedback] v0.6.3 on RTX 3070 8 GB — 105-minute Series S run, VRAM pressure and frame preparation  | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, leak, memory, pso, reflex |  |
| 954 | Green and colored visual artifacts along water and shoreline edges | ELIGIBLE-NVIDIA | P1-crash/stability | artifacts, crash, nvidia, ram, render, rtx | bug |
| 956 | vodka: Failed | MIXED | P1-crash/stability | amd, crashed, launcher, memory, radeon, rx 7900 |  |
| 959 | Crash when using Ultrawide mode at certain resolutions | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, texture | bug |
| 960 | Crashing in cutscene; mostly transition points; rarely gameplay; some stutter point will crash sometimes (play | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, nvidia, ram, rtx, vram | bug |
| 962 | [Performance feedback] v0.6.3 on RTX 4090 24 GB, 3440x1440 ultrawide: ~1 s DLSS re-create on every live settin | MIXED | P1-crash/stability | amd, crashes, dlss, freeze, memory, nvidia | bug |
| 965 | Intermittent ghosting — DLSS FG pauses 41x with reason "no_inputs" (MFG-Unlocker disabled) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, pipeline, ram, rtx | bug |
| 968 | RTX 3050 6GB CRASHEA | ELIGIBLE-NVIDIA | P1-crash/stability | crashea, nvidia, ram, rtx, vram | bug |
| 978 | crash crash man | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, vram | bug |
| 980 | scrambled my controls | ELIGIBLE-NVIDIA | P1-crash/stability | launcher, nvidia, ram, vram | bug,needs-logs |
| 983 | 0.6.3 crashes at startup (0xC0000005 / 0x80000003) right after pipelines compile — 0.6.1 runs fine on the same | MIXED | P1-crash/stability | amd, crashes, geforce, hang, memory, nvidia | bug |
| 984 | Run fail 0x80000003 | MIXED | P1-crash/stability | amd, crashes, dlss, nvidia, ram, rtx | bug |
| 988 | prepare-shaders deadlocks on the shaders.rpf batch (~26.5k programs) - with and without --pipelines, v0.5.5 an | MIXED | P1-crash/stability | deadlock, dlss, freeze, fsr, hangs, nvidia |  |
| 992 | DualSense: pan and zoom the map from the touchpad (#948) | ELIGIBLE-SHADER | P1-crash/stability | crash, launcher, settings, shader |  |
| 1007 | [PERF] v0.6.3: Frequent freezes when driving in city (i7-9700, DDR4-3000), fewer frametime spikes but worse in | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, memory, nvidia, render, rtx | bug |
| 1012 | Game crushes after 10-40 min | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, geforce, nvidia, ram, rtx, shaders | bug |
| 1014 | Process exited with code -529697949. Played less than a minute this time, less than a minute in all. | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, nvidia, ram, vram | bug |
| 1020 | fix(formats): fix XMA quant_step 5-bit extension bounds and accumulation | ELIGIBLE-SHADER | P1-crash/stability | fails, fix, pipeline, regression, shader |  |
| 1027 | log out during loading of pipelines | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shaders | bug |
| 1029 | Game crash after 20/30 minutes of gameplay | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, ram, rtx, vram | bug |
| 1037 | Constant Freezing and Texture Streaming Issues | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, geforce, nvidia, pipeline, ram, rtx | bug |
| 1041 | VODKA 0.6.3 — Freezes, audio cuts out, and texture issues at high speeds | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, nvidia, ram, rtx, texture | bug |
| 1042 | TEXTURE STREAMING BROKEN AND DELAY INA CTIONS | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, nvidia, ram, texture, vram | bug |
| 1045 | Blocky pixel/Shadow inside  Building | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, pipeline, ram, rtx, shaders | bug |
| 1059 | fix(dlssfg): recover a stalled DLSS-G picture and quiet Streamline's per-frame errors | MIXED | P1-crash/stability | audio, dlss, freeze, linux, nvidia, proton |  |
| 1065 | perf(shader): keep FAST_MUL_LEGACY enabled when v_cmp_class only tests ±Inf (0x204) | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, pixel, pso, rtx, shader, stability |  |
| 1069 | feat(overlay): add Cheats tab to F10 menu with live toggles and built-in cheats | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, freeze, rtx, settings |  |
| 1071 | [v0.6.3] 0xC0000005 in the title's descriptor_table_fill via hooks::table_filled_gfx (larp-image+0x4d9f055): r | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, hang, nvidia, pipeline, rtx |  |
| 1091 | bench: measure the warm submission planning seam at 5k and 10k draws | ELIGIBLE-GENERAL | P1-crash/stability | asserts |  |
| 1105 | Bug Report: Manual Save Disabled, Mouse Input Failures & Key Binding Issues | ELIGIBLE-GENERAL | P1-crash/stability | launcher, save, stability | bug |
| 1106 | No fire action reachable on motorcycles (bike drive-by) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, geforce, nvidia, ram, rtx | bug |
| 1110 | fix(launcher): edit the bindings file Play uses when the game folder is read-only | MIXED | P1-crash/stability | launcher, linux, pipeline, save, settings, shader |  |
| 1113 | Chapter 3 car-theft step softlocks: LT latched at 100%, story cannot progress | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, nvidia, ram, rtx, vram | bug |
| 1124 | fix(nvprofile): treat the shader heap as a size and add --mb | MIXED | P1-crash/stability | crash, fix, nvidia, pipeline, proton, rtx |  |
| 1156 | Crash (0xC0000409) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, shaders, vram | bug |
| 1170 | Crash 0xC0000005 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1176 | Crashing with unclear reason (0xC0000409) | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, dlss, ram, reflex, rtx, vram | bug |
| 1189 | Severe intermittent frame-time spikes on RTX 5070 at 4K with Series X profile | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, draw, geforce, memory, nvidia, pipeline | bug |
| 1194 | I use Vodka 7.0, but Vodka 0.5.5 worked better when driving fast in the car. | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, freezes, rtx, shaders, vram | bug,needs-logs |
| 1206 | game crashes | ELIGIBLE-GENERAL | P1-crash/stability | crashes, ram, vram | bug |
| 1223 | [v0.7.0] Hitches went from ~3/min to 30-50/min after updating from v0.6.x (RTX 4080 Laptop) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, nvidia, pipeline, ram, rtx | bug |
| 1229 | Freeze and crash during bank heist shootout (30-second watchdog, 0xC0000005) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, freeze, hang, pipeline, rendered |  |
| 1230 | Why is the frame rate still 180 FPS even though I’ve enabled 2x frame generation and set a 60 FPS limit? | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, vram | bug |
| 1237 | Recurring title assertion 0x80000003 at larp-image+0x8f67e7 (title job pool exhausted): seen on stock v0.7.0,  | ELIGIBLE-GENERAL | P1-crash/stability | corruption, leaked, vram |  |
| 1238 | launcher: say what Auto and Default resolve to | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, launcher, memory, reflex, save, shader |  |
| 1241 | fix(shadow): 0.7版 RT shadow regression — exact 32-lane tiled shadows + LanePairs | MIXED | P1-crash/stability | amd, fix, nvidia, regression, shader |  |
| 1243 | Crash during Chapter 1 final sequence at Hospital | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1244 | Small visual glitch on diving mission chapter 1 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, visual, vram | bug |
| 1245 | High-speed driving hitches/freezes (0.5–1s) with 100% CPU in Vice City (v0.7.0–v0.7.3) | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, ram, rtx, texture, vram | bug |
| 1246 | fix(shader): read the sun shadow's min/max mips at the texel the console rounds to | ELIGIBLE-NVIDIA | P1-crash/stability | crash, fix, nvidia, pipeline, rtx, shader |  |
| 1247 | feat(gpu): session watch, a once-a-minute fps / GPU-wait / memory line | ELIGIBLE-NVIDIA | P1-crash/stability | crash, memory, rtx |  |
| 1248 | perf(rt): keep the ray-tracing counts buffer in the card's memory outside diagnostics | ELIGIBLE-NVIDIA | P1-crash/stability | crash, memory, rtx, shaders |  |
| 1249 | perf(gpu): the heap pass no longer names the slots it makes itself for the next pass | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, rtx |  |
| 1250 | fix(gpu/fg): give DLSS frame generation a depth without chain-link fences (LARP_FG_WIRES=1) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, fails, fix, ngx, pixel |  |
| 1251 | perf(gpu/pipeline): skip a draw whose pipeline is brand new instead of freezing (LARP_PIPELINE_SKIP_NEW_MS) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, pipeline, rtx, shaders, startup |  |
| 1262 | crashed during gameplay - hang pc no error on system event viewer | ELIGIBLE-GENERAL | P1-crash/stability | crashed, hang, vram | bug |
| 1270 | perf(gpu/pipeline): pre-translate unique startup shaders across spare CPU cores | MIXED | P1-crash/stability | amd, memory, pipeline, pso, radeon, ram |  |
| 1273 | fix(cache): prune old shader cache and superseded pipeline blobs to save disk space | ELIGIBLE-SHADER | P1-crash/stability | config, corrupt, pipeline, save, shader |  |
| 1277 | MASSIVE fps drops when using the "view ball" perspective in mini golf. Possibly tied to same issues as the aim | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, ram, vram | bug |
| 1291 | perf(gpu): let a frame's other lists go on while the heap pass runs | ELIGIBLE-NVIDIA | P1-crash/stability | corruption, dlss, draw, error, fails, pipeline |  |
| 1292 | [Bug / Crash] v0.7.0: shader preparation crashes twice at vodka.exe+0x88db6f on full rebuild | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, launcher, nvidia, pipeline, ram |  |
| 1294 | perf(gpu): keep the submit thread from waiting behind a piece's search | ELIGIBLE-NVIDIA | P1-crash/stability | asserts, dlss, pipeline, rtx, shader |  |
| 1295 | Road textures stay low-resolution while driving and only load in after stopping for ~2 seconds | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, nvidia, ram, rtx, shaders | bug |
| 1299 | [Input latency] v0.7.0 — sluggish mouse/keyboard response despite satisfactory displayed FPS (RTX 4060, 1080p) | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, launcher, nvidia, ram, reflex, rendering |  |
| 1308 | Hard system shutdown (Kernel-Power 41, BugcheckCode 0) during gameplay | MIXED | P1-crash/stability | crash, fsr, ram, rtx, vram | bug |
| 1310 | Low quality textures and stuttering when driving/travelling fast (still in 0.7.1) | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, geforce, nvidia, ram, rtx, texture | bug |
| 1311 | Version 0.7.0 fails to run on the 7900XTX. | MIXED | P1-crash/stability | crashing, fsr, ram, vram | bug |
| 1312 | v0.7.0 Random Crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1321 | perf(gpu): skip a full payload copy on every pipeline disk cache hit | ELIGIBLE-SHADER | P1-crash/stability | corrupted, memory, pipeline, pso, save |  |
| 1324 | fix(saves): prevent wrapped blob sizes and reject partial reads | ELIGIBLE-SHADER | P1-crash/stability | corrupt, fails, pipeline, save, shader |  |
| 1325 | Launcher preflight passes, but Play exits at libHttpClient.GDK.dll!HCInitialize (0xC0000409) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, error, launcher, rtx, shader |  |
| 1333 | [Bug] crash on latest vesrion | MIXED | P1-crash/stability | crash, pipeline, pixel, proton, ram, rtx | bug,needs-logs |
| 1346 | Crash in Water first mission Lucia Gameplay after crossing bridge | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, pipeline, ram, rtx, texture | bug |
| 1347 | launcher: verify a signed SHA256SUMS.txt before installing an update | MIXED | P1-crash/stability | failed, input, launcher, macos |  |
| 1353 | Crash on startup with 0x80000003 (STATUS_NO_MEMORY 0xc0000017) at +0x19f4f58 | MIXED | P1-crash/stability | crash, fsr, ram, rx 6700, shaders, texture | bug |
| 1360 | Crash after ~2.5 h: panic in XMemMapPhysicalPages / title_memory_view (range end index out of range) | MIXED | P1-crash/stability | amd, crash, geforce, nvidia, ram, rtx | bug |
| 1366 | Buggy frames and low visual clarity | MIXED | P1-crash/stability | crashed, flickers, fsr, ram, texture, visual | bug |
| 1371 | [0.7.0] Crash changing temporal anti aliasing from default to 0 | MIXED | P1-crash/stability | crash, fsr, ram, vram, xess | bug |
| 1374 | [Crash] Title assertion 0x80000003 at larp-image+0x19f4f58 (r11=0xc0000017 STATUS_NO_MEMORY) ~4s after Play | MIXED | P1-crash/stability | amd, crash, fsr, radeon, ram, rx 9070 | bug |
| 1378 | bright screen | ELIGIBLE-GENERAL | P1-crash/stability | crashing, ram, vram | bug |
| 1383 | Game Assertion / Breakpoint (0x80000003): | MIXED | P1-crash/stability | amd, crashes, ram, rtx, vram | bug,needs-logs |
| 1386 | [Crash] Unhandled exception 0xc0000005 at larp-image+0x23cf683 | MIXED | P1-crash/stability | crash, fsr, ram, rx7600, vram | bug |
| 1406 | Crash 0xc0000005 at larp-image-b99f876b74d4a77f.dll+0x3de5030 (read 0x2c) when starting the console mini-game; | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, pipeline, ram, rtx, shader | bug |
| 1410 | When Ray-traced sun shadows is set to High or above, incorrect character shadow bleed-through occurs. | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 1419 | host GPU failure (Game crash) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1421 | fix(xmem): reserve a low-4GiB placeholder pool for 32-bit title allocations | MIXED | P1-crash/stability | amd, crashes, error, fsr, pipeline, radeon |  |
| 1433 | Chinese IME (Shift / CapsLock) steals game keys in borderless fullscreen | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, nvidia, ram, rtx, vram | bug,needs-logs |
| 1436 | fix(launcher): show each log line's own level in the Console (#1349) | ELIGIBLE-SHADER | P1-crash/stability | crash, error, launcher, pipeline, rendering, shaders |  |
| 1437 | GPU hang / device removed (0x887A0005 → DEVICE_HUNG 0x887A0006) on RTX 5070 Ti — DRED shows a different hang p | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, geforce, hang, memory, nvidia | bug |
| 1438 | crashing on Slam Dunk quest in chapter 2 | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, dlss, ram, rtx, vram | bug |
| 1441 | perf(gpu): reuse freed VRAM slab ranges for uploaded buffer objects | ELIGIBLE-NVIDIA | P1-crash/stability | artifacts, crashes, dlss, failed, rtx, visual |  |
| 1442 | VODKA crashes when launching GTA VI: unimplemented XboxBvhBuilder import (0xC0000409) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, geforce, nvidia, ram, rtx, shader | bug |
| 1443 | Sniper scope aiming: Large, discrete mouse movement steps at high zoom levels | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rendering, vram | bug,needs-logs |
| 1445 | [6 GB] VRAM creeps 1.5–2 GB over budget during long sessions (Copies/Geometry/RayTracing pools grow) – RTX 405 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, reflex, rtx, vram | bug |
| 1454 | Crash 0xC0000005 in larp-image (+0x3de94db) on scene transition — RTX 4060 Ti 8 GB, Series S preset | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, rtx, vram | bug |
| 1457 | CPU  13th Generation Intel (R) Core (TM) i7-13620H   CPU reaches 100% when starting the game next game crash | MIXED | P1-crash/stability | crash, proton, ram, rtx, vram | bug,needs-logs |
| 1461 | The game is crashing on the loading screen. | MIXED | P1-crash/stability | arc  a5, crashing, intel arc, ram, vram | bug |
| 1462 | GPU hang (0x887A0006) at the same ExecuteIndirect compute dispatch on every launch, no page fault | MIXED | P1-crash/stability | amd, crash, draw, freezes, fsr, hang | bug |
| 1464 | perf(rt): avoid tree allocations for short build batches | ELIGIBLE-SHADER | P1-crash/stability | failures, fixed, pipeline, settings, shader |  |
| 1465 | perf(rt): batch guarded reads of build headers and triangle fields | ELIGIBLE-SHADER | P1-crash/stability | failures, input, memory, pipeline, shader |  |
| 1466 | vodka 0.7.0 on rtx 5050 lag bug and cpu 100x | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, visual, vram | bug,needs-logs |
| 1470 | 0x80000003 crash after starter menu | MIXED | P1-crash/stability | amd, crash, fsr, ram, rx 9070, vram | bug |
| 1471 | [Performance feedback] v0.5.5 → v0.6.0 → v0.7.0 on RTX 5070 Laptop 8 GB / i7-14650HX — LARP_ALIAS_SHARE=0 fixe | ELIGIBLE-NVIDIA | P1-crash/stability | draw, e-core, geforce, memory, nvidia, pipeline |  |
| 1480 | perf(dstorage): opt-in persistent cache for plain and zlib reads on slow drives | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, memory, pipeline, rtx, shader |  |
| 1484 | [v0.7.0] 0xC0000005 after ~1 hour of gameplay on RTX 3080 / Series X | MIXED | P1-crash/stability | amd, crash, geforce, nvidia, ram, rtx | bug |
| 1485 | DirectStorage? + SYS_PAUSE -> StaticBounds game freeze issue. | MIXED | P1-crash/stability | amd, freeze, fsr, ram, vram, xess | bug |
| 1486 | [Bug] Apply NVIDIA Profile claims a 2 GB shader heap but nvprofile only sets 0x40000000 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, gtx, hangs, launcher, nvidia, shader |  |
| 1507 | Recognize the terminal LLVM invalid cast in Play crash reports | ELIGIBLE-GENERAL | P1-crash/stability | crash, input, launcher |  |
| 1512 | Crash 0xC0000005 at +0xac40f1 (read -1) after 2h of gameplay, while driving during a mission | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, rtx, shader |  |
| 1515 | [v0.7.0] 0xC0000005 in larp_gpu::draw::Built::reuse (State::clear <- list::reset, thin recording thread) on RT | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, draw, nvidia, ram, rtx |  |
| 1517 | Describe the NVIDIA shader heap profile without a size claim | ELIGIBLE-NVIDIA | P1-crash/stability | crash, fix, nvidia, shader |  |
| 1524 | Error "Game Assertion / Breakpoint (0x80000003) | MIXED | P1-crash/stability | amd, crashes, ram, rx 7900, vram | bug |
| 1530 | Reduce GPU queue waits and refresh scans and report long-frame timings | ELIGIBLE-NVIDIA | P1-crash/stability | fails, hitch, pipeline, regression, rtx |  |
| 1533 | Test private D3D12 color target clear and release outside gameplay | ELIGIBLE-NVIDIA | P1-crash/stability | corruption, render, rtx, vram |  |
| 1544 | Skip redundant descriptor build cleanup during list resets | ELIGIBLE-SHADER | P1-crash/stability | crash, failed, regression, texture |  |
| 1547 | Game Assertion / Breakpoint (0x80000003): Check data\7952987A\crashes.log for the +0x offset, or verify your g | ELIGIBLE-GENERAL | P1-crash/stability | crashes, ram, vram | bug |
| 1549 | Release oversized DirectStorage command buffers after submit | ELIGIBLE-SHADER | P1-crash/stability | failed, regression, texture |  |
| 1557 | Limit shader workers in Advanced and recheck memory during preparation | ELIGIBLE-SHADER | P1-crash/stability | launcher, memory, pipeline, regression, shader |  |
| 1558 | Keep small command-list submissions inline and avoid per-list scratch vectors | ELIGIBLE-GENERAL | P1-crash/stability | regression |  |
| 1563 | Offer opt-in worker sizing for uniform single-threaded CPU cores | ELIGIBLE-SHADER | P1-crash/stability | launcher, memory, pipeline, settings |  |
| 1564 | Melee fighting not working/wrong keybinds being displayed both ingame and in the app | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug,needs-logs |
| 1570 | Launcher always passes LARP_RT=hardware to vodka.exe, overriding a LARP_RT the user set before starting it | MIXED | P1-crash/stability | amd, fsr, hang, radeon, ram, rx 7900 | bug,needs-logs |
| 1575 | Check the full HUD copy shape before reusing frame-generation textures | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, regression, texture |  |
| 1581 | Reuse refresh range storage and skip single-job snapshot dispatch | ELIGIBLE-GENERAL | P1-crash/stability | failed, regression, vram |  |
| 1587 | Crash: closed with code 101 after 7 s | MIXED | P1-crash/stability | crash, linux, radv |  |
| 1595 | Crash | ELIGIBLE-GENERAL | P1-crash/stability | crash, ram, vram | bug |
| 1597 | pls help i tried to fix it many times and nothing worked | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, ram, rtx, vram | bug |
| 1598 | Skip host object accounting when debug logging is disabled | ELIGIBLE-SHADER | P1-crash/stability | regression, texture |  |
| 1603 | Add configurable aircraft roll/fire and separate yaw from phone actions | ELIGIBLE-SHADER | P1-crash/stability | launcher, rendering, save, settings, shader |  |
| 1607 | Coalesce returned GPU heap ranges without reinserting the left neighbour | ELIGIBLE-SHADER | P1-crash/stability | regression, shader |  |
| 1608 | Show the NVIDIA access violation before a game breakpoint | ELIGIBLE-NVIDIA | P1-crash/stability | crash, launcher, memory, nvidia |  |
| 1609 | crash on chapter 2 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, ram, rtx, shaders, vram | bug |
| 1610 | [v0.7.0] 0xC0000005 at larp-image+0x56edab (read 0xe) on the title screen, every launch (RTX 3060): same as la | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, vram | bug |
| 1612 | worse perfomanse on 7800x3d 5070 | ELIGIBLE-GENERAL | P1-crash/stability | crash, ram, vram | bug,needs-logs |
| 1616 | Skip GPU heap range searches that cannot improve placement | ELIGIBLE-GENERAL | P1-crash/stability | assertion, fails, fixture |  |
| 1624 | Game crashes on start or prewarm | MIXED | P1-crash/stability | amd, crashes, radeon, ram, shaders, vram | bug |
| 1628 | test(formats): cover BC5 cloud and RGBA8 volume mip boundaries | ELIGIBLE-NVIDIA | P1-crash/stability | bc5, error, input, launcher, rtx, shader |  |
| 1635 | [launcher] Game Assertion / Breakpoint (0x80000003) | MIXED | P1-crash/stability | amd, crash, fsr, proton, radeon, ram | bug |
| 1640 | Crash at Feng Shui mission | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1642 | launcher: force shader and pipeline recompilation after updates | MIXED | P1-crash/stability | config, crashes, hangs, pipeline, rdna, shader |  |
| 1649 | Crash on enter Pay 'N' Spray | MIXED | P1-crash/stability | crash, ram, rx 7600, vram | bug |
| 1650 | feat(launcher): add Custom Environment Variables UI and diagnostic presets | MIXED | P1-crash/stability | config, crashes, rdna, save |  |
| 1657 | Windows System-Managed pagefile (~4 GB initial) deadlocks with BulkLimit commit throttle (silently stuck at 1– | ELIGIBLE-NVIDIA | P1-crash/stability | deadlock, geforce, memory, nvidia, pipeline, rtx | enhancement |
| 1660 | Avoid redundant atomic writes when checking for a capture request | ELIGIBLE-NVIDIA | P1-crash/stability | draw, regression, rtx, shader |  |
| 1661 | Keep presentation queue overlay texture references inline | ELIGIBLE-NVIDIA | P1-crash/stability | failed, input, regression, rtx, shader, texture |  |
| 1666 | Release idle DLSS features before allocating replacements on mode changes | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, failure, memory, ngx, texture, vram |  |
| 1675 | Fix texture compaction thrashing, 16 GB RAM pressure, and hybrid-CPU translator oversubscription | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, p-core, pipeline, pso, ram |  |
| 1677 | Ray Reconstruction + RT Reflections + Weather Bug + DLSS Frame Generation Presets | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fix, stability, ui | enhancement |
| 1680 | game crash while gaming in 4k with 3x frame gen in balanced using preset L and B in MFGunlocker | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, vram | bug,needs-logs |
| 1687 | [BUG]0x887A0005 device removed (no TDR) on RTX 5070 Ti / Windows 10 / driver 621.40 after an 8-hour session | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, hang, memory, nvidia, pipeline |  |
| 1693 | perf(rt): skip unused post-build pointers and read each request once | ELIGIBLE-NVIDIA | P1-crash/stability | input, pipeline, regression, rendering, rtx, settings |  |
| 1697 | test(gpu): cover NVIDIA Aftermath result handling | ELIGIBLE-NVIDIA | P1-crash/stability | assertion, failure, nvidia, pipeline |  |
| 1699 | fix(dlssfg): stand frame generation aside on the pause menu and while unfocused | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fix, hang, pipeline, rtx, shader |  |
| 1707 | test(shader): reject branches into instruction payloads | ELIGIBLE-SHADER | P1-crash/stability | asserts, error, regression, shader |  |
| 1710 | Reuse sparse buffer mapping arrays across D3D12 resource groups | ELIGIBLE-NVIDIA | P1-crash/stability | input, regression, rtx |  |
| 1712 | fix(gpu): keep Wine on portable view heap layout | MIXED | P1-crash/stability | amd, error, failures, fix, proton, radv |  |
| 1714 | Cache the 256 linear half-float overlay channel values | ELIGIBLE-GENERAL | P1-crash/stability | regression |  |
| 1716 | Neon-green outlines at water contact edges, railings and ropes, plus an iridescent sheen on water (NVIDIA, DLS | MIXED | P1-crash/stability | artifact, fsr, geforce, hanging, launcher, nvidia |  |
| 1736 | Limit vertex binding scans to the input layout extent | ELIGIBLE-SHADER | P1-crash/stability | draw, input, regression, vertex |  |
| 1737 | Filter stale vertex and index copies once before refreshing draw inputs | ELIGIBLE-SHADER | P1-crash/stability | draw, input, regression, vertex |  |
| 1739 | Repeated Windows BSODs during gameplay on RTX 5080 with driver 621.47 (latest stop code 0xBE) | MIXED | P1-crash/stability | amd, crashes, geforce, nvidia, ram, rendering | bug |
| 1748 | Avoid redundant queue locking on repeated pipeline requests during play | ELIGIBLE-SHADER | P1-crash/stability | draw, failure, pipeline, regression, shader |  |
| 1753 | FPS bajos en mundo abierto con RTX 3060 12 GB / Ryzen 7 5700G (Series S, 1080p) | MIXED | P1-crash/stability | amd, crashes, dlss, fsr, nvidia, ram | bug |
| 1755 | Drop a just-claimed shader pipeline from the requested queue tail | ELIGIBLE-SHADER | P1-crash/stability | draw, pipeline, regression, shader |  |
| 1758 | Reuse lane analysis across shader lowering retries | ELIGIBLE-NVIDIA | P1-crash/stability | failed, nvidia, pipeline, pso, ram, rtx |  |
| 1761 | Wake only draws waiting for the completed pipeline | ELIGIBLE-SHADER | P1-crash/stability | draw, hitch, panic, pipeline, shader |  |
| 1772 | Low quality textures, Low poly cars and peds, Ghost traffic, Blocky objects, Constant freezing while driving a | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, ram, rtx, vram | bug |
| 1776 | Skip the heap upload scan when a pending edge proves overlap | ELIGIBLE-SHADER | P1-crash/stability | regression, shader |  |
| 1790 | Game crashed after changing the setting to ultra | MIXED | P1-crash/stability | amd, crashed, dlss, ram, rtx, vram | bug |
| 1792 | [Series X][2560×1080] Oversized pause-map icons and labels with Ultrawide enabled — tested UI-plane fix | MIXED | P1-crash/stability | amd, crash, geforce, memory, nvidia, render | bug |
| 1798 | game crashed once loaded in(continuation of previous report) | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, ram, rtx, vram | bug |
| 1799 | Shader compilation crash | MIXED | P1-crash/stability | crash, fsr, mesa, ram, shader, vram | bug |
| 1801 | 5 FPS on the apartaments in chapter 3 | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, ram, vram | bug |
| 1812 | Crash after entering Ambrosia Paint&Spray | MIXED | P1-crash/stability | amd, crash, fsr, ram, rx 9060, vram | bug |
| 1816 | Reproducible crash: 0xC0000005 at larp-image+0x14f88 ("reserved, never committed") in the same scene every tim | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1817 | Explain when DLSS frame generation keeps Reflex enabled | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, reflex, regression, streamline |  |
| 1823 | A lot ERROR in console e log file | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1830 | Game crashes with error 0xC0000409 after updating to v0.7.0 build. Previously it was perfect. | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 1834 | Add a session diagnostics CLI for capture requests and crash reports | MIXED | P1-crash/stability | artifacts, crash, launcher, linux, pipeline, shader |  |
| 1835 | Attach bounded submission and texture history to stopped DRED lists | MIXED | P1-crash/stability | crash, dlss, failed, linux, pipeline, rtx |  |
| 1841 | Game still randomly crashes on my PC | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 1852 | Low poly textures when driving faster | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, vram | bug,needs-logs |
| 1856 | gpu: validate reusable slabs and shoreline discard initialization | ELIGIBLE-NVIDIA | P1-crash/stability | deadlock, dlss, leak, memory, pipeline, rtx |  |
| 1860 | Character hair renders translucent / scalp visible through hair when backlit (rt_directional_shadows high; RTX | ELIGIBLE-NVIDIA | P1-crash/stability | artifact, crash, dlss, nvidia, ram, renders |  |
| 1867 | Crashes often | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, vram | bug |
| 1869 | Late texture streaming / visible pop-in despite comfortable VRAM and good frame times (0.7.0) | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, memory, pipeline, ram, rtx, shaders | bug |
| 1878 | freezing while loading Vice City | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, ram, rtx, vram | bug,needs-logs |
| 1896 | Textures load slow when driving, freezes entirely to catch up. | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, ram, rtx, vram | bug |
| 1906 | crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1907 | CRASH, BUG, AND FRAME GENERATION NOT WORKING | MIXED | P1-crash/stability | amd, crash, fsr, ram, rx 7600, texture | bug |
| 1913 | [Bug] DLSS Frame Generation crashes at startup but works when enabled in-game on RTX 2060 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, failed, ngx, ram, rtx |  |
| 1917 | FPS DROP, GAME CRASH FEW MINUTES LATER | MIXED | P1-crash/stability | crash, fsr, ram, vram, xess | bug |
| 1920 | perf(pipeline): avoid temporary strings in quad history lookups | ELIGIBLE-SHADER | P1-crash/stability | pipeline, regression, settings, startup |  |
| 1925 | 0x80000003 at larp-image+0x4ffd8b8 on every launch before the first frame (0.7.1, RTX 5070, Series S and X) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, nvidia, ram, rtx, shaders | bug |
| 1927 | Game freezes when charging new areas or revisiting some on RDNA4 9060xt | MIXED | P1-crash/stability | amd, freezes, ram, rx 9060, vram | bug |
| 1950 | fix(gpu): don't freeze the game while the DLSS sharpener's pipeline is made | MIXED | P1-crash/stability | amd, dlss, failed, fix, freeze, linux |  |
| 1961 | 0.7.1 Crash at shader compilation on 6core | ELIGIBLE-NVIDIA | P1-crash/stability | crash, ram, rtx, shader, vram | bug |
| 1968 | Crashing (9060xt 16gb) | ELIGIBLE-GENERAL | P1-crash/stability | crashing, ram, vram | bug |
| 1969 | Crash every time code: 0XC0000005 can't play along like before in old versions | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 1974 | GPU device removed on RTX 5060 Ti 8 GB with DLSS Quality + 2x frame generation (no TDR) | MIXED | P1-crash/stability | amd, crash, geforce, nvidia, ram, rtx | bug,needs-logs |
| 1982 | Fix address underflow in two Windows test fixtures | MIXED | P1-crash/stability | failures, fix, panic, proton |  |
| 1999 | [Report] v0.7.0 and v0.7.1 on RTX 5080 16 GB at 3440x1440: 27 settings.ini keys ignored, VRAM budget overrun i | MIXED | P1-crash/stability | antilag, crash, geforce, memory, nvidia, render | bug |
| 2001 | Show a terminal compiler error on Play fast-fail | MIXED | P1-crash/stability | crash, error, intel arc, launcher |  |
| 2002 | Skip decoded texture copies when the DirectStorage cache reopens full | ELIGIBLE-SHADER | P1-crash/stability | failed, fixed, texture, vram |  |
| 2004 | Severe interaction/input delays and asset streaming freezes since VODKA v0.5.0 | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, pipeline, ram, rtx, texture | bug |
| 2011 | crash chapter 3 vice city | MIXED | P1-crash/stability | crash, fsr, ram, rx 9070, vram | bug |
| 2017 | Avoid duplicate pipeline requests when promoting the queue front or tail | ELIGIBLE-SHADER | P1-crash/stability | draw, failed, pipeline, regression |  |
| 2018 | Skip texture checksums for records beyond the DirectStorage cache limit | ELIGIBLE-SHADER | P1-crash/stability | assert, fails, texture |  |
| 2024 | Device removed (0x887A0005) 3-6 min into the game on RTX 5070 Ti Laptop (0585b40), also with async compute off | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, geforce, nvidia, ram, rtx, shader |  |
| 2029 | Game Assertion / Breakpoint (0x80000003): Check data\7952987A\crashes.log for the +0x offset, or verify your g | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, shaders, vram | bug |
| 2032 | crash on 9060xt 16gb | MIXED | P1-crash/stability | crash, fsr, ram, vram | bug |
| 2033 | The game freeze while driving at high speed. | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freeze, ram, render, rtx, texture | bug |
| 2046 | Foliage and metal fence shimmering during camera movement — RTX 3090 | MIXED | P1-crash/stability | amd, flickering, geforce, nvidia, ram, rendering | bug |
| 2056 | Support TrueKeys natively (#305) | ELIGIBLE-GENERAL | P1-crash/stability | fix, launcher, panic |  |
| 2060 | shader: read committed triangle fields only after a ray query hits | MIXED | P1-crash/stability | artifact, failed, fixes, hang, radeon, rdna |  |
| 2067 | [v0.7.1] larp-shader panics at structure.rs:311 (index 0xEFFFFFFF), process exits 0xC0000409 | MIXED | P1-crash/stability | amd, crashed, geforce, memory, nvidia, pipeline | bug |
| 2068 | [0.7.1] Ring of white, unloaded water around the player that resolves after waiting (GI High, 1.0.2.1, RTX 307 | MIXED | P1-crash/stability | amd, geforce, memory, nvidia, ram, renders |  |
| 2072 | GPU failure (0x887A0005). DXGI_ERROR_DEVICE_HUNG (0x887A0006). RX6700XT 5600X 32GB DDR4. | MIXED | P1-crash/stability | crashes, fsr, proton, ram, vram | bug |
| 2074 | hle: refuse a lightbar colour that is not six hex digits | ELIGIBLE-GENERAL | P1-crash/stability | fix, panic |  |
| 2075 | gpu: ignore an overlay theme colour that is not six hex digits | ELIGIBLE-GENERAL | P1-crash/stability | panic |  |
| 2078 | hle: take hex digits only when decoding text | ELIGIBLE-GENERAL | P1-crash/stability | crashes, launcher, save |  |
| 2081 | Game Assertion / Breakpoint (0x80000003) Crash | MIXED | P1-crash/stability | amd, crash, fsr, ram, rx 9070, vram | bug |
| 2082 | shader: fail an inconsistent lane table instead of indexing past its … | ELIGIBLE-SHADER | P1-crash/stability | fail, launcher, pipeline, rendering, settings, shader |  |
| 2095 | fix(launcher): flag invalid xboxbvhbuilder.dll headers in PC Setup | ELIGIBLE-GENERAL | P1-crash/stability | failed, fix, launcher |  |
| 2111 | Guard shader BDD chain traversal and handle allocation failures | ELIGIBLE-SHADER | P1-crash/stability | crash, failures, memory, shader |  |
| 2113 | Launcher: show INFO, WARN and ERROR labels in the log gutter | ELIGIBLE-SHADER | P1-crash/stability | assertions, error, launcher, renderer |  |
| 2116 | memory: refuse title VirtualFree calls that would release the layer's heap | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, draw, memory, pipeline, rtx |  |
| 2129 | crash while stealing keys from dwnply | MIXED | P1-crash/stability | crash, linux, mesa, ram, vram | bug |
| 2144 | Isolate the window geometry test from automatic core path migration | ELIGIBLE-GENERAL | P1-crash/stability | config, fails, launcher |  |
| 2152 | fix: route audio to KDE Plasma and optimize submission on NVIDIA | MIXED | P1-crash/stability | amd, crashes, launcher, linux, nvidia, proton |  |
| 2156 | fix(launcher): harden Windows disk checks, elevated PowerShell, and shortcut matching | ELIGIBLE-GENERAL | P1-crash/stability | failed, fix, launcher |  |
| 2157 | fix(launcher): preserve Player saves on import, avoid UI freeze on close, prune read-only backups, and fix red | ELIGIBLE-GENERAL | P1-crash/stability | freeze, leak, save |  |
| 2159 | fix(launcher-ui): fix runner input sync, savesExtra persistence, PC check drops, path rollback, Mods lock, run | MIXED | P1-crash/stability | config, launcher, linux, renders, save, shaderreplace |  |
| 2160 | Crash nearly imedietly after switching to jason at first load. | MIXED | P1-crash/stability | crash, linux, mesa, ram, vram | bug |
| 2161 | launcher: identify FidelityFX frame generation access violations at s… | ELIGIBLE-NVIDIA | P1-crash/stability | fixes, hang, launcher, nvidia |  |
| 2169 | gpu: stop FidelityFX version discovery on device removal | ELIGIBLE-GENERAL | P1-crash/stability | crash |  |
| 2178 | shader: refuse a broken lane table instead of aborting the process | ELIGIBLE-SHADER | P1-crash/stability | corruptor, fails, memory, pipeline, shader |  |
| 2179 | launcher: drop the catalog entry promising a 2 GB shader heap | ELIGIBLE-NVIDIA | P1-crash/stability | failed, fixes, launcher, nvidia, pipeline, rendering |  |
| 2181 | Reduce pauses when the DirectStorage texture index grows | MIXED | P1-crash/stability | corrupt, macos, memory, startup, texture |  |
| 2187 | launcher: retry Windows WebView creation once with a separate profile | MIXED | P1-crash/stability | error, failed, launcher, linux |  |
| 2190 | launcher: report D3D12Core access violations and heap corruption at s… | ELIGIBLE-SHADER | P1-crash/stability | corruption, crashes, launcher, shaders |  |
| 2197 | Dark square artifacts on palm trees, umbrella and railings — RTX 4080 | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, geforce, memory, nvidia, pipeline, pixel | bug |
| 2211 | white screen and then crash | MIXED | P1-crash/stability | amd, crash, dlss, fsr, pipeline, radeon | bug |
| 2212 | Reduce allocations when scanning packed shaders | MIXED | P1-crash/stability | corrupt, macos, memory, pipeline, shaders |  |
| 2217 | [Proposal / RFC] Two verified larp-shader DXIL passes for next cache bump: retype_half_joins (SM 6.2 half SSA  | MIXED | P1-crash/stability | amd, artifacts, crashes, error, memory, rdna |  |
| 2222 | [v0.7.2 regression] Duplicated floor reflections during camera movement and ~29% lower base FPS on RTX 5070 Ti | ELIGIBLE-NVIDIA | P1-crash/stability | artifacts, dlss, launcher, nvidia, ram, renders | bug |
| 2223 | Bug with Steam (overlay? controller support?) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 2224 | gpu: batch dropped mip byte counts by submission and frame | ELIGIBLE-SHADER | P1-crash/stability | assertion, failed, memory, texture |  |
| 2225 | Black Boxes, In Game Phone freezes / shows black screen | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, nvidia, ram, rtx, vram | bug |
| 2228 | [v0.7.2] Recurring GPU crash 0x887A0006 (DEVICE_HUNG) on RTX 5070 Ti + Ryzen 7 9800X3D | ELIGIBLE-NVIDIA | P1-crash/stability | crash, geforce, nvidia, pipeline, ram, rtx | bug |
| 2235 | gpu: show the selected upscaler error in F10 when all providers fail | MIXED | P1-crash/stability | dlss, error, fail, fsr, linux, regression |  |
| 2237 | [v0.7.2 Regression] Stuttering | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, hang, rtx, vram | bug |
| 2240 | launcher: list missing bundled shader files in PC Setup | ELIGIBLE-NVIDIA | P1-crash/stability | assertions, launcher, reflex, shader, ui |  |
| 2251 | Crash in loading screen | MIXED | P1-crash/stability | amd, crash, fsr, radeon, ram, rx 6800 | bug |
| 2252 | loads game and crashes | MIXED | P1-crash/stability | amd, crashes, dlss, fsr, pixel, radeon | bug |
| 2265 | Hard Crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 2273 | The game just crashed | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, ram, vram | bug |
| 2276 | Isolate the launcher window-state test from runner path migration | ELIGIBLE-GENERAL | P1-crash/stability | config, failed, launcher |  |
| 2278 | Launcher: show Choose data folder alongside current saves | MIXED | P1-crash/stability | failed, launcher, linux, renderer, settings |  |
| 2279 | Crashes when playing | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, ram, rtx, vram | bug |
| 2286 | Launcher: add an optional automatic startup confirmation | MIXED | P1-crash/stability | launcher, linux, pipeline, save, settings, shader |  |
| 2289 | [v0.7.3] Binding Melee to Mouse1 causes shooting and reloading at the same time | ELIGIBLE-GENERAL | P1-crash/stability | crash, input, settings |  |
| 2293 | [v0.7.2] Frequent crashes to desktop during loading and gameplay on RTX 4060 Ti (Series S profile) | MIXED | P1-crash/stability | crashes, dlss, fsr, nvidia, pipeline, ram | bug |
| 2296 | Preserve v0.7.3 shader cache hits across the proposed storage split | ELIGIBLE-SHADER | P1-crash/stability | fixed, input, regression, shader |  |
| 2297 | Loads game and screen just goes black and doesnt crash. | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 2299 | [v0.7.3] Ultrawide - bug | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 2304 | Crash a lot of time with this error | MIXED | P1-crash/stability | amd, crash, fsr, geforce, nvidia, pipeline | bug |
| 2305 | fix(input): separate shared Mouse1 melee and fire on foot | ELIGIBLE-SHADER | P1-crash/stability | failed, fix, input, pipeline, shader |  |
| 2310 | immediate crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, ram, rtx, vram | bug,needs-logs |
| 2311 | gpu: count pending card copies when checking texture heap growth | ELIGIBLE-SHADER | P1-crash/stability | regression, texture |  |
| 2314 | [v0.7.3] Device removed (0x887A0005 / runtime 0x887A0006) in 1-4 min on RTX 4050 Laptop 6 GB with nv-profile a | MIXED | P1-crash/stability | amd, crashes, geforce, memory, nvidia, pipeline |  |
| 2332 | Crashs | ELIGIBLE-NVIDIA | P1-crash/stability | crashs, dlss, ram, rtx, vram | bug |
| 2340 | Stuttering in game without crash | ELIGIBLE-NVIDIA | P1-crash/stability | crash, ram, rtx, streamline, vram | bug,needs-logs |
| 2342 | [v0.7.3] Texture/world streaming stalls and freezes game while driving fast (RTX 3060 8 GB, Ryzen 5 5500, 16 G | MIXED | P1-crash/stability | amd, freezes, geforce, nvidia, ram, rtx | bug |
| 2344 | graphics device stopped responding or became unavailable | ELIGIBLE-NVIDIA | P1-crash/stability | crashed, dlss, ram, shaders, texture, vram | bug |
| 2357 | settings: offer 5120x2160 (5K2K ultrawide) as a hosted output preset … | ELIGIBLE-SHADER | P1-crash/stability | launcher, pipeline, render, settings, shader, vram |  |
| 2359 | Update on v0.7.3 — VRAM creep still present on 6 GB (RTX 4050 Laptop) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, memory, reflex, rendering, rtx | bug |
| 2361 | Crash at loading screen | MIXED | P1-crash/stability | amd, crash, fsr, ram, rx 9060, vram | bug |
| 2363 | VODKA v0.7.3 - Recurring DLSS Frame Generation and Ray Reconstruction warnings | MIXED | P1-crash/stability | amd, geforce, nvidia, ram, rendered, rtx | bug |
| 2366 | stutter and crash in gunfight | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, shaders, vram | bug |
| 2381 | Frame time regression from 0.7.1 to 0.7.3 on a fixed cell (RTX 4080 SUPER, 2560x1440, FG off) | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, memory, nvidia, ram, render, rtx |  |
| 2392 | Add DLSS to VODKA | MIXED | P1-crash/stability | amd, crashes, dlss, fsr, ngx, nvidia | enhancement |
| 2393 | Game was crash | MIXED | P1-crash/stability | crash, fsr, geforce, nvidia, pipeline, ram | bug,needs-logs |
| 2396 | NVIDIA flickering textures are back | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, flickering, launcher, nvidia, ram, vram | bug |
| 2399 | crashes when entering the game world – 0x80000003 at larp-image-b99f876b74d4a77f.dll+0x22106e0 | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, pipeline, ram, rtx, vram | bug |
| 2405 | [v0.7.3 Regression] Severe stuttering and low-resolution/plastic textures on RTX 4050 Laptop 6 GB | MIXED | P1-crash/stability | geforce, hang, memory, nvidia, pipeline, rtx | bug |
| 2406 | [Performance Regression] Every VODKA version after v0.6.3 runs worse (FPS drops, stutters, and lag spikes on v | MIXED | P1-crash/stability | amd, geforce, launcher, nvidia, pipeline, ram | bug |
| 2413 | fix(mnk): keep Horn active in scripted and cinematic vehicle cameras | ELIGIBLE-GENERAL | P1-crash/stability | assertions, failed, fix |  |
| 2414 | fix(gpu): retire staged views on resource release outside table locks (port larp #6491) | MIXED | P1-crash/stability | amd, fsr, linux, nvidia, proton, radeon |  |
| 2417 | HDD | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, ram, rtx, settings | enhancement |
| 2420 | Possible CPU-side performance regression in v0.7.3 on older 4C/8T hardware — gameplay observations and partial | ELIGIBLE-NVIDIA | P1-crash/stability | crash, draw, geforce, nvidia, ram, rtx | bug |
| 2421 | [v0.7.3][RTX4080 SUPER][REGRESSION] Major stutters after 0.7.1 to 0.7.3 update. | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, launcher, nvidia, ram, rendering, rtx | bug |
| 2423 | "Dubious Provenance" Crash | MIXED | P1-crash/stability | amd, crash, fsr, radeon, ram, rx 9060 | bug |
| 2424 | Port larp's views-before-readers and RTAS copy-stage fixes for the NVIDIA/Wine Xid 109/13 hangs | MIXED | P1-crash/stability | amd, hangs, nvidia, pipeline, proton, rtx |  |
| 2431 | crash after ENTERING NEW MAP AREA | MIXED | P1-crash/stability | crash, dlss, fsr, nvidia, pipeline, ram | bug,needs-logs |
| 2434 | Keep the output-sized R8G8B8A8 and R8G8 targets out of the shared alias pool on tight cards | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, memory, nvidia, rtx, shader_resource |  |
| 2435 | [v0.7.3][NR] GPU hang (0x887A0006, nvlddmkm 153) with openNR on RTX 4090 in cinematic/underwater passes at 512 | MIXED | P1-crash/stability | amd, crashes, deadlock, draw, geforce, hang |  |
| 2438 | gpu: let LARP_LEAN_SHADERS run listed shaders unpromoted (#2171) | ELIGIBLE-NVIDIA | P1-crash/stability | fails, fixed, input, nvidia, pipeline, rtx |  |
| 2439 | Log the warm manifest key prefix on both hits and misses | ELIGIBLE-GENERAL | P1-crash/stability | launcher, regression, startup |  |
| 2444 | [v0.7.3] Severe persistent FPS degradation after changing and restoring F10 graphics settings (RTX 4070 / Ryze | MIXED | P1-crash/stability | amd, crash, geforce, leak, memory, nvidia |  |
| 2446 | The game closed unexpectedly | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 2451 | Keep host buffer budgets for full native rendering within stock pool capacity | ELIGIBLE-NVIDIA | P1-crash/stability | assertions, rendering, rtx, ui |  |
| 2457 | larp-gpu: isolate 4 MiB geometry sparse chunks into dedicated CardGeometry heaps | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, failed, memory, rtx, vram |  |
| 2459 | v0.7.3 Regression: Immediate host encoding & network latency spikes when streaming via Apollo/Vibepollo + Moon | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, nvidia, ram, rtx, settings, vram | bug,needs-logs |
| 2461 | Port larp's RT build range bound (larpcity/larp#6369) for the NVIDIA Xid 13/109 hangs | ELIGIBLE-NVIDIA | P1-crash/stability | fix, hangs, memory, nvidia, rtx |  |
| 2463 | crash on robbery | MIXED | P1-crash/stability | crash, fsr, geforce, nvidia, pipeline, ram | bug,needs-logs |
| 2466 | [Windows, RTX 3070] 3.57–4.10 s stalls on warmed tier-3 graphics_no_depth pipelines after Full preparation (0. | MIXED | P1-crash/stability | avx2, dlss, freezes, memory, pipeline, proton |  |
| 2468 | Repeated crashes in VODKA 0.7.3 – RTX 5070 Ti / nvwgf2umx.dll | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, memory, nvidia, rtx, vram | bug |
| 2473 | Store up to three title root constants without a separate allocation | ELIGIBLE-GENERAL | P1-crash/stability | memory, regression |  |
| 2474 | random crashes after 10-20m of gameplay | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, ram, rtx, vram | bug |
| 2478 | Skip building the read index for submission cuts with no later title writes | ELIGIBLE-GENERAL | P1-crash/stability | regression |  |
| 2480 | Sudden crash in RTX 5070 8GB Laptop GPU. | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, pipeline, ram, rtx, shaders | bug,needs-logs |
| 2481 | [0.7.3] Persistent microstuttering across DLSS and Frame Generation configurations | MIXED | P1-crash/stability | amd, dlss, launcher, nvidia, ram, rendering | bug |
| 2486 | v0.7.3: frequent CPU-side hitches (prep_ms up to ~90 ms) with the new translator priority; LARP_THIN_PRIORITY= | MIXED | P1-crash/stability | amd, dlss, freezes, nvidia, ram, render | bug |
| 2487 | Expose Deferred Lists and Texture Compaction in the launcher | ELIGIBLE-NVIDIA | P1-crash/stability | freezes, geforce, memory, nvidia, ram, rtx | enhancement |
| 2494 | Pool foam flickers on and off; larp PR #6825 fixes it (tested on VODKA) | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, dlss, flickers, nvidia, ram, rtx | bug |
| 2496 | Unexpected Crash RTX3070 ; i5 12400 ; 32GB Ram | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, vram | bug |
| 2498 | Exclude non-shader memory/runtime flags (e.g. --card-budget, LARP_RT_POSITIONS_MB) from warm-manifest-v2 hash | MIXED | P1-crash/stability | linux, memory, pipeline, proton, pso, ram |  |
| 2499 | RTX 3060 12gb, Ryzen 7 5700x, 16gb ram, crash when trying to enter game, after trying to turn on dlss5 without | MIXED | P1-crash/stability | crash, fsr, geforce, hang, memory, nvidia | bug,needs-logs |
| 2501 | RTX 4050 Laptop 6 GB: low base FPS and assets fail to stream while driving (v0.7.3) | ELIGIBLE-NVIDIA | P1-crash/stability | crash, freezes, geforce, memory, nvidia, pipeline | bug |
| 2504 | Feature Request: Port relevant NVIDIA optimizations and upstream fixes from LarpCity v1.4-rc.1 | MIXED | P1-crash/stability | crashes, dlss, memory, nvidia, pipeline, proton | enhancement |
| 2507 | [v0.7.3][RTX 5060] Recurring DEVICE_HUNG during gameplay — DRED stops at ExecuteIndirect in two runs (no page  | MIXED | P1-crash/stability | amd, crash, geforce, hangs, memory, nvidia |  |
| 2515 | crazy freezes that last long randomly apparently | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, freezes, ram, rtx, vram | bug |
| 2521 | [v0.7.3] Auto prompts fall back to key caps while playing with an Xbox controller (regression since 0.6.3, eve | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, nvidia, pipeline, ram, rtx, save | bug |
| 2523 | RTX 4080: GPU hangs (0x887A0006 DEVICE_HUNG) during cutscenes, can't finish the prologue (Series S and Series  | ELIGIBLE-NVIDIA | P1-crash/stability | crashes, freezes, geforce, hangs, nvidia, rtx | bug |
| 2526 | Crashes after I press "player" | MIXED | P1-crash/stability | crashes, fsr, memory, mesa, rx 6800, vram | bug,needs-logs |
| 2528 | Crash after a few minutes playing - after update to v0.7.3 | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 2538 | shader: keep wave32 pixel lane numbers below 32 on 64-lane host waves to fix flickering car glass | MIXED | P1-crash/stability | amd, assert, fails, fix, flickering, pixel |  |
| 2542 | Crash during pool game | MIXED | P1-crash/stability | crash, dlss, linux, nvidia, proton, ram | bug |
| 2550 | Crash | MIXED | P1-crash/stability | crash, fsr, geforce, nvidia, pipeline, pixel | bug |
| 2551 | Crash: closed with code -1073740791: it stopped itself after a serious error after 1857 s | ELIGIBLE-NVIDIA | P1-crash/stability | crash, error, memory, nvidia, shader |  |
| 2557 | launcher: enforce 512 MB floor on card/stream budgets to prevent GB typos (#2550) | ELIGIBLE-GENERAL | P1-crash/stability | crashes, memory, vram |  |
| 2561 | Crash at pipeline compilation with Weather Fix On | ELIGIBLE-NVIDIA | P1-crash/stability | crash, nvidia, pipeline, ram, rtx, shaders | bug |
| 2568 | perf/fix(rr): inline pinned-texture Vecs + RR conversion quality and robustness fixes | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fails, input, ngx, pipeline, rtx |  |
| 2569 | Random Freezing Then Crashing Every Run | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, dlss, freezes, rtx, vram | bug |
| 2574 | System check falsely reports "Shader replacements — Fix needed" on packaged-from-source builds | ELIGIBLE-NVIDIA | P1-crash/stability | corrupt, fails, launcher, rtx, shader |  |
| 2575 | Game Crash after 20 to 30 mins play | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, ram, rtx, vram | bug |
| 2577 | Crash in kill Arnold Mission | ELIGIBLE-NVIDIA | P1-crash/stability | crash, dlss, freeze, rtx, shaders, vram | bug |
| 2591 | Weather Bug version 0.7.3 | ELIGIBLE-NVIDIA | P1-crash/stability | crashing, dlss, ram, rtx, vram | bug,needs-logs |
| 2593 | v0.7.3 - Jason's outfit colour-flickers to flat yellow near bright doorways (RTX 3060 / Win11 / DLSS FG 3x) | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, nvidia, pipeline, ram, rtx, save | bug |
| 2600 | Match the texture reader test to the 16-thread pool size | ELIGIBLE-SHADER | P1-crash/stability | assertion, fails, texture |  |
| 2609 | shuttering need more optimization for low end | ELIGIBLE-NVIDIA | P1-crash/stability | freeze, memory, pipeline, rtx, shaders, vertex | bug,needs-logs |
| 2613 | Fit the missing Frame Warp runtime hint in the F10 status row | ELIGIBLE-NVIDIA | P1-crash/stability | dlss, fails, input, launcher, pipeline, shader |  |
| 43 | 8gb VRAM Consumption | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | memory, pipeline, ram, rtx, vram | enhancement |
| 45 | Shadow of main character and his car disappeared after v0.4.12 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, shaders, vram | bug |
| 47 | Weird lightning issue on Jasons hair | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 56 | Game Exit error -1073740940 (0xc0000374) after 15-30min play | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, vram | bug |
| 80 | the matter of darkness and light | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 94 | Broken effect on focus mode | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, render, rtx, visuals | bug |
| 97 | WARNING: Don't run PowerShell commands from issue comments (malware bots) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, nvidia, ram, rtx, shaders, vram | bug |
| 100 | Issue with keyboard and controller | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 107 | problems with lighting in the premises | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 118 | Tree foliage textures and some lighting flickering | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, nvidia, ram, rtx | bug |
| 119 | an error appears after pressing Play | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 130 | gun not loading in the cash store at story start | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 132 | Launch stop after clicking "Play" | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 143 | [BUG] Weird Road Texture Glitch at Night | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, texture | bug |
| 159 | where find cash folder | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, shaders, vram | bug,needs-logs |
| 166 | Foam in hot tub constantly flickers in gameplay | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickers, launcher, nvidia, ram, rtx | bug |
| 168 | Launcher: let PS5 pads reach script-hook mods (LARP_DS_SDL) and raise the in-game pipeline worker cap on high- | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, launcher, pipeline, rtx, settings | enhancement |
| 174 | Frame Generation doesn't work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 175 | Problems with the shadows | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flicker, launcher, nvidia, ram, rtx | bug |
| 176 | vodka v0.5.1 (not stable it stutters) not smooth like 0.4.15 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 180 | Mouse dosent work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, shaders, vram | bug,needs-logs |
| 181 | Focus Mode green stripes, Gunshop menu blurry | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 187 | Low GPU and CPU Utilization | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 190 | Cpu 99 gpu 99 ?! Whyy | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, rtx, shaders, vram | bug,needs-logs |
| 193 | dark and glitched garage indoor | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 197 | Error: malformed image: Could not read file magic [launcher] Play ended with exit code 1 (0x00000001) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, shaders, vram | bug |
| 200 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, renderer |  |
| 201 | Micro stuttering and stuttering in busy areas after update | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 213 | Black blocky staircase on reflections edge at acute angle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, render, rtx | bug |
| 216 | Low VRAM error On RTX 4060 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, memory, nvidia, ram, rtx, vram | bug |
| 218 | Need to press multiple time to set a Destination on the map | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, render, rtx | bug |
| 221 | Checkerboard  image at  home | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, shaders, vram | bug |
| 228 | DXR 1.0: Shadowed surfaces render excessively dark or nearly black | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, gtx, launcher, nvidia, ram, render | bug |
| 229 | Grainy/pixelated fog, mist and clouds | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 232 | Frame gen stop working | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 234 | UPSALCER ISSUE OR SOMETHING LIKE THAT  AND MULTI FRAME GEN | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 235 | Blue artifact at night when using DLSS Performance. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifact, dlss, launcher, nvidia, ram, rtx | bug |
| 237 | Stuck in the pipeline compilation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, pipeline, ram, rtx | bug |
| 241 | [BUG] VISUAL ARTIFACTS | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, nvidia, ram, rtx, save | bug |
| 246 | Blue visual artifact / glowing line glitch near water and dock | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifact, dlss, launcher, nvidia, ram, render | bug |
| 247 | haptic vibration dualsense | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 249 | Save from Victory Sandbar not detected in Vodka (starts new game) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, vram | bug |
| 258 | Emergency vehicle lights do not display properly | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 259 | Red spray coming out of guns | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, vram | bug,needs-logs |
| 275 | Game can't preload shader | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, shader | bug |
| 278 | Keybind issues | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 282 | Weird line's in shadow from lantern | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 284 | Objetcs mostly vehicles dont appear in cutscenes. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 286 | Basketball dont throwing | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, shader, vram | bug |
| 288 | не могу перенести сохранение из larp cite | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, shaders, vram | bug,needs-logs |
| 291 | Weird green artifacts around car | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, launcher, nvidia, ram, rtx, vram | bug |
| 292 | fix(settings): hold the world LOD scale at what lod_scale/draw_scale asks (the title resets it ~1 min in) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, reflex, rtx, settings |  |
| 295 | [Graphics] Bright blue outline/fringing artifacts on objects overlapping water surfaces | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, geforce, launcher, nvidia, ram, rendered | bug |
| 301 | Severe FPS drop when switching DLSS presets at runtime (Quality → Performance) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 304 | fix(pipeline): keep the warm manifest across launcher toggles and path changes | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, dlss, input, launcher, pipeline, shader |  |
| 307 | Red interiors | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixes, nvidia, ram, rtx, vram | bug,needs-logs |
| 314 | Add 5120×2880 and six ultrawide resolution presets | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, dlss, launcher, pixel, save, shaders |  |
| 315 | Severe FPS drops and stuttering in Vice City on RTX 4060 Laptop (i7-12700H, 16 GB RAM) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, memory, nvidia, pipeline, ram, rtx | bug |
| 318 | Please fix HDR | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 321 | Classic controls fix Shift-Ctrl-Space bindings, but disallow double tap to sprint. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, render, rtx, vram | bug |
| 322 | [Bug] v0.5.5 shoreline fringe persists with the alias overlap limit enabled | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifact, dlss, draw, nvidia, ram, rtx |  |
| 340 | Remove letterboxing: LARP_NO_LETTERBOX and a launcher toggle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, rendered, rtx |  |
| 346 | Game detects 9GB VRAM instead of 12 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, vram | bug |
| 365 | [Enhancement] Add `MMCSS` service check hint to PC Setup to prevent audio crackling | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, launcher, ram, rtx | enhancement |
| 374 | Dualsense Adaptive Triggers not working, USB or Bluetooth | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 375 | stucks in loading screen | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, intel cpu, launcher, nvidia, ram, rtx | bug |
| 378 | GPU-bound at 99% in dense areas (RTX 3060 12GB, Series S, 1080p DLSS Quality) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, launcher, pipeline, ram, rtx | enhancement |
| 379 | [Bug] v0.5.5 Blue lines on my graphics | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, shaders | bug |
| 408 | [0.5.5] Black opaque discs in the sky near the sun (looks like lens flare rendered black) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rendered, rtx | bug |
| 409 | Combining pipelines only compiles 2 at a time when I have 12 threads. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, rtx, shaders, vram | bug,needs-logs |
| 419 | Perfomance is way worse on 0.5.5 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 420 | Bad texture shadow on 1660ti MaxQ- Laptop tester | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, texture, vram | bug |
| 429 | v0.5.5: GameSir G7 SE pad detected but no buttons work (keyboard works); RT tier 0.0 on RTX 3070 Ti | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, render, rtx | bug |
| 438 | perf(gpu): reuse thin list references and streamline barrier encoding and submission | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, failures, streamline |  |
| 439 | Feature request: Pascal (GTX 10xx) support | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | gtx, renders, shader | enhancement |
| 442 | Weird Blue artifacts | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, nvidia, ram, rtx, save | bug |
| 451 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, renderer |  |
| 456 | VRAM usage | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, shaders | bug |
| 459 | Make this work for Gtx 10 series please (Gtx 1080 TI) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | gtx, launcher, nvidia, ram, vram | bug |
| 462 | Grainy / noisy pixels on moving objects, distant surfaces and shadows | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, pixel, ram, rtx | bug,needs-logs |
| 463 | mission fengsui | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, rtx, shaders, vram | bug |
| 464 | Stuttering causing frame drops | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, stuttering, vram | enhancement |
| 466 | [Bug] :  in Jason's house when viewing at sea and forests, the forests are contrastly flickering | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, nvidia, ram, rtx, save | bug |
| 469 | Vodka dont play | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 471 | First person Does not work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, vram | bug,needs-logs |
| 473 | [OPTIMISATION] Lower performance than larpcity on high end PC | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 474 | Focus mode with Aim dosent work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, pipeline, ram, rtx | bug,needs-logs |
| 477 | can u pls optimize for rtx 3050 4 gb pls | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, vram | enhancement |
| 483 | Game not starting with: Play stopped on an error the game or a graphics component did not handle (0xE06D7363) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 484 | [Feature] Option to move the performance overlay to another corner | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | rtx |  |
| 490 | Error on launcher. Cannot load up the game. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, texture, vram | bug |
| 492 | Improve NVIDIA GTX optimization and fix graphical bugs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | gtx, launcher, nvidia, ram, rendered, texture | bug |
| 496 | Mouse still doesn't work. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, shaders, vram | bug |
| 497 | Reflections are completely fucked up (had the same issue on LarpCity but it disappeared using v1.3.1 rc4) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 502 | Indirect lighting goes stale in screen tiles when the render size is above 16,383 tiles (native at 4K, ultra q | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, fix, render, rtx, settings | enhancement |
| 505 | AUDIO LAG | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, dlss, nvidia, pipeline, ram, rtx | bug,needs-logs |
| 507 | mouse capture by GTA 6 doesn't work - mouse view doesn't work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, dlss, nvidia, ram, vram | bug |
| 508 | Severe ghosting / temporal artifacting at ultrawide 4K resolution (7680x2160) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacting, dlss, launcher, nvidia, ram, rendering | bug |
| 510 | shader replacer fix wont work and lighting issue on floors,eyes,glasses,walls,object.etc... | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, shader | bug |
| 522 | Broken Focus Ability | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, vram | bug |
| 523 | visual glitch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, visual, vram | bug |
| 524 | Shaders redownloading everytime | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, shaders, vram | bug |
| 541 | Play ended with exit code 1 (0x00000001) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 543 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, pipeline |  |
| 546 | perf(hle): split layer frame threads onto second CCD on symmetric multi-CCD CPUs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, dlss, failed, render, rtx |  |
| 547 | perf(gpu): tighten 8 GB VRAM heap blocks, placement cap, and mip retention | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, rtx, visual, vram |  |
| 548 | [Bug] v0.5.5 dark band along the bottom of the screen while driving at night | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 549 | FPS drops slowly when time goes by | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, ram, vram | bug |
| 553 | Bug: blue textures on the sea | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, pipeline, ram, rtx, shaders | bug,needs-logs |
| 554 | Bug in water, and the last mission in chapter 1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixes, nvidia, ram, rtx, shaders | bug,needs-logs |
| 555 | feat(gpu): pipelines draws asked for in earlier runs stay made (LARP_KEEP_DRAWN_PIPELINES, port from larp 0ef1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, memory, pipeline, rtx, save, vram |  |
| 557 | [Bug / False Positive] VirusTotal flags vodka-launcher.exe as malicious (1/68 - Trapmine) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 560 | GAME STOP AND DON'T WANT TO CONTINUE ON A MISSION | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, vram | bug |
| 561 | Discharge time mission issue | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 571 | Pipeline compilation takes way longer than expected | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, pipeline, ram, rtx | bug |
| 573 | Is there any solution for artifacts caused by frame generation? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, fixes, nvidia, ram, rtx | bug |
| 575 | gpu: reduce DLSS trails while scrolling the in-world phone | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, failing, input, rtx, shader |  |
| 576 | Runaway pipeline build for replacement shader `191ecaed66eea3b1` (compute): RAM grows past 128 GB, then device | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, pipeline, ram, rtx | bug |
| 580 | [Bug] Checkerboard / grid pattern artifact on ground and road textures | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifact, dlss, launcher, nvidia, ram, rendering | bug |
| 581 | pixel fog | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, pixel, ram, rtx, vram | bug |
| 584 | v0.5.5: unstable frame times and lower FPS than v0.5.2 on RTX 4060 Laptop (8 GB), same settings — rolling back | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, render, rtx | bug |
| 586 | Wheel inside inventory doesn't work anymore | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, rtx, vram | bug,needs-logs |
| 593 | Mouse not working inside the game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 594 | Missing WebView2 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, shaders, vram | bug,needs-logs |
| 597 | Reflex 2 on vodka | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, reflex | enhancement |
| 606 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, renderer |  |
| 610 | Stretched Ultrawide Map | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 611 | Window Reflections sometimes have boxxy artifacts. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, launcher, nvidia, ram, rtx | bug |
| 620 | Added Nvidia Reflex 2.0 Warp Async  | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, reflex, save, settings |  |
| 622 | Graphical bug: Flickering objects on the ground | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, nvidia, ram, rtx | bug |
| 625 | feat(game): let a modified executable declare the known build it was made from | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, reflex |  |
| 626 | Feature Request: Finer Object Detail Distance Increments | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | rtx, settings, visual | enhancement |
| 642 | Blurry/Pixelated Distance | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 646 | When enable higher ray tracing, shadows and lighting settings, the shadows have huge square boxes. especially  | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, nvidia, ram, rtx, save | bug |
| 647 | graphic bug (annoying) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 648 | Graphical glitch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, vram | bug |
| 666 | Custom dlss scale numbers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, render | enhancement |
| 679 | Light squares in darkness | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 681 | Weird lights around objects | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 687 | Overlay: Chinese for the settings menu, F9 panel and banners | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, launcher, neural rendering, nvidia, pipeline |  |
| 694 | broken FOV in cutscenes on ultrawide monitors | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rendered, rtx | bug |
| 699 | Out of VRAM/memory (0xC0000409) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, ram, rtx, shaders | bug |
| 700 | Some things I'd love to see added | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, reflex, settings | enhancement |
| 705 | Pink/magenta surfaces on road and building materials (persists 0.5.5 → 0.6.0), boundaries follow lighting/shad | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, render, save, texture | bug |
| 706 | FPS are very low inside the garage at the Pegassi residence | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 707 | Preload shaders gives errors | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, shaders | bug |
| 720 | Black squares error in shadows | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 723 | Positional audio is backwards left/right AND front/back in VODKA 0.6.1 (Series X) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, launcher, ram, rtx |  |
| 724 | PS5 rumble curve keeps the small motor at ~42% even at the lowest in-game vibration setting | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, controller, launcher, rtx | enhancement |
| 725 | perf(gpu): reuse blend descriptions across pipeline keys | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, memory, pipeline, rendering, rtx, settings |  |
| 727 | Xbox Controller RT throttle delay / requires double-press for full RPM in vehicles | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 732 | perf(gpu): lower default sendprep min_weight so gameplay submissions split early | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pipeline, rtx, settings, shader |  |
| 748 | Major FPS drop while driving sports bike on low and graphic cards like 3050 6 GB | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, nvidia, ram, shaders, vram | bug,needs-logs |
| 757 | water texture | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, texture, vram | bug |
| 761 | keyboard user | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 764 | [v0.6.1] Shadows and light of objects in interiors flicker and move constantly even with a still camera. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flicker, launcher, nvidia, ram, rtx | bug |
| 770 | shadows flickering | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, nvidia, ram, rtx | bug |
| 779 | Texture becomes pixelated/downscaled when viewed head-on, but looks normal from side angles | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, texture, vram | bug |
| 781 | Keyboard and Xbox controller input not working (mouse works) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | gtx, launcher, nvidia, ram, vram | bug |
| 785 | perf(pipeline): raise 32GiB worker cap tier 8->12 to match documented scaling | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, pipeline, ram, rtx, startup |  |
| 786 | feat(gpu): allow tuning thin-list handoff chunk via LARP_THIN_CHUNK | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, hitches, rtx, texture |  |
| 791 | Scripted runs: LARP_EXIT_AFTER / LARP_EXIT_FILE, LARP_KEYS_FILE; LARP_CAPTURE makes its folder | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, pipeline, rtx, shader |  |
| 793 | gpu: adapt submission splitting on 12-thread CPUs and trim textures under VRAM pressure | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pipeline, rtx, settings, texture |  |
| 812 | DONT MOVE MUSE | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, shaders, vram | bug,needs-logs |
| 815 | "Preparing Shaders" fails instantly on older CPUs (0xC000001D) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, shaders | bug |
| 816 | [v0.6.2] Blinking RGB lights on indoor surfaces (motel, chapter 2). Not present in 0.6.1. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, ram, rtx, shader |  |
| 817 | Weird artifact in sky after update | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifact, dlss, launcher, nvidia, ram, rtx | bug |
| 825 | Weird blue lights around water/objects near water | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 832 | subrenderWorkers fixed at 8, not adapted to CPU cores and not editable in the UI | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, fixed, launcher, rtx | enhancement |
| 846 | GPU failure 0x887A0005 after switching away from the game on 0.6.2 (frame generation paused, then card wait st | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, ram, rtx, vram |  |
| 847 | Insanely bad looking RT effects | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixes, nvidia, ram, rendered, rtx | bug,needs-logs |
| 849 | Noise in Sound during Gameplay (Cranky Noises) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 851 | \ | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 855 | Purple lights appear on the water | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 868 | Camera randomly turning 180 degree on a controller | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 872 | Practicing Safe" mission stuck in a loop – safe won't unlock after multiple perfect runs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 882 | Blocky lighting on some edges and flickering reflections | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, nvidia, ram, rtx, save | bug |
| 886 | Couldn't save game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, rtx, save, vram | bug |
| 890 | pipeline: LARP_PIPELINE_PLAY_PRIORITY for the in-world pipeline workers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, hitches, pipeline, reflex, rtx |  |
| 891 | Smooth Trigger pushing with MnK ? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, input, nvidia, ram, vram | bug,needs-logs |
| 903 | Reduce CPU overhead for small mip transfers and ray tracing address lookups | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pipeline, ram, reflex, rtx, shader |  |
| 907 | Action menu select button names missing (choosing fuel or repair, choose item from store clerk, choose item fr | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 908 | Game not opening, launcher error | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 915 | [Feature] Pre-flight VRAM check in the launcher — show background apps holding GPU memory and offer to close t | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | memory, ram, renderer, rtx, vram | enhancement |
| 916 | docs: add agent operating instructions (AGENTS.md) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pipeline, rendering, shaders, streamline |  |
| 918 | Glitch Blue in the texture | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, texture | bug |
| 920 | Keybind for making my Partner wait in the car error which gets me softlocked in a mission | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 924 | PS5 DualSense Controller Stopped Working After Updating to VODKA 6.3 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, nvidia, ram, shaders, vram | bug |
| 925 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, render |  |
| 926 | weird loading bug | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, rtx, settings, vram | bug |
| 929 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, render |  |
| 932 | [Bug] Visual bug on interiors | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, pipeline, ram, rtx, visual | bug,needs-logs |
| 935 | RTGI VISUAL PROBLEM INTERIORS | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, launcher, nvidia, ram, rtx | bug |
| 942 | Cannot save game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, ram, rtx, save, vram | bug |
| 943 | [Bug] DLSS frame generation never generates frames with the Ultrawide toggle (3840x1600, presented_each=1) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, nvidia, render, rtx, save, settings |  |
| 952 | game run smoothly but while driving running it lags and frame drop heavily | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, hitch, nvidia, pipeline, ram, rendering | bug |
| 957 | textures on vehicles and inside houses | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 970 | 2D Images have very low resolution unless getting really close. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 974 | Custom DLSS scaling in percentage | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia | enhancement |
| 976 | feat(overlay): show or hide the pipeline progress bar with Shift+F9, with minutes left | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, pipeline, rtx, shader, startup |  |
| 977 | 0.6.x: stretched geometry strips, see-through terrain hole and missing texture patches (0.5.5 is clean) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, pipeline, ram, rtx |  |
| 982 | 6.3 - Was the option for NVIDIA presets removed? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia | enhancement |
| 986 | Skip the MFG Unlocker on RTX 50 cards, which have multi frame generation of their own | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, hitch, nvidia, rtx, settings |  |
| 989 | v0.6.3: 500–560 ms GPU-wait hitches after ~80 min; card_mb 13,045 MB on 12 GB RTX 5070, 3–4.5 GB outside pools | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, pipeline, ram, rtx | bug |
| 993 | v0.6.3: Wrong input icons with PS5 gamepad (keyboard instead of gamepad) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, nvidia, ram, vram | bug,needs-logs |
| 995 | Focus mode while using a weapons | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 997 | Add nvidia reflex 2 and its features? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, reflex | enhancement |
| 999 | eveyrthing is ok lag  and shuttering is for nothing vram using 4.4 ram 3.3 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, vram | bug |
| 1001 | mouse bug | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, ram, shaders, vram | bug,needs-logs |
| 1003 | [BUG] Space triggers handbrake instead of mission-specific jump on KBM | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 1005 | Texture Bug With Video Proof | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, nvidia, ram, rtx, texture | bug,needs-logs |
| 1006 | v0.6.3: Low texture quality, Low poly cars, and blocky objects when travelling fast | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, texture | bug |
| 1009 | I patched in Super UltraWide 32:9 centered UI and hud.  Sharing how I did it for a future build. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, rtx, settings, shader, startup, texture | enhancement |
| 1010 | key SPACE doesnt trigger Service in gas stations when sitting in cars, works when get out of the car | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, vram | bug |
| 1021 | Startup never finishes: one pipeline stays "being made" forever | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, pipeline, ram, renders | bug |
| 1030 | Zoom binoculars and scopes with the mouse wheel | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings |  |
| 1031 | Keep map clicks that land between polls, with an opt-in double click | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, geforce, nvidia, ram, rtx, settings |  |
| 1032 | Add AdsSensitivity, a separate look multiplier while aiming on foot | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, save, settings |  |
| 1033 | Let the handbrake key answer an X prompt it names in a car | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings |  |
| 1034 | Zoom the phone camera with the mouse wheel | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings |  |
| 1035 | Deferred-list translators: 12 threads beat the default 8 on a 28-thread i7-14700K | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, geforce, input, nvidia, pipeline, ram |  |
| 1038 | Заправка багается с клавиатуры | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 1040 | Frame gen not working on map screen | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 1051 | [Bug]: Focus + Aim cancellation (follow-up to #474/#995) — LookInputBlock relock tears down minigame context | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 1052 | fix(gpu): default thin translator priority to normal on <= 8 logical CPUs (#1007) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, fix, pipeline, rtx, shader |  |
| 1055 | Glitched lighting? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, shaders | bug |
| 1062 | [FEEDBACK] [v0.6.3] AliasPool grew from 542 to 1,627 MB after two DLSS Quality → Performance → Quality cycles  | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, leak, memory, reflex, render |  |
| 1067 | Some outlines or silhouettes are still purple or blue and temporal fix | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifact, leaks, nvidia, ram, render, rtx | bug |
| 1075 | Inability to crack a safe using a borescope | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, rtx, save, vram | bug |
| 1076 | Focus mode (L3 + R3) draws garbage shapes and loses colour | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, ram, rendering, rtx | bug |
| 1077 | GTA 6 – Incorrect Rendering of Mirrors, Glossy Floors, Glasses and Eyes (D3D12) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, fixes, nvidia, ram, shader, visual | bug |
| 1079 | Memory leak Used 120GB Page File During shader compilation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, leak, memory, nvidia, rtx, shader | bug |
| 1081 | fix(window): LARP_WINDOW_POS opens the window on a chosen monitor (keeps VRR on a larger second screen) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, launcher, pipeline, rtx, shader |  |
| 1085 | Missing bloom and sun light rays on the Vodka build | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 1092 | [Feature Request] Implement Reflex 2 and its framewarp feature. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, nvidia, reflex | enhancement |
| 1094 | [Feature] Add a lighting fallback for GTX 16 series GPUs without DXR 1.1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, gtx, memory, ram, startup |  |
| 1108 | Shader container dumps (LARP_CONTAINER_DUMP) and an offline translate example | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, pixel, rtx, shader, vertex |  |
| 1109 | capture: keep one readback buffer for saved frames | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, nvidia, rtx, texture |  |
| 1116 | GTA VI on RTX 50 Series | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, reflex, rendering, rtx, shader, vram | enhancement |
| 1127 | Native DLSS-G 5x/6x on RTX 50 — RTX 5070 runtime evidence and v0.6.3 patch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, input, launcher, nvidia, rtx, settings | enhancement |
| 1137 | Menu Select prompt shows the Sprint key (Shift) instead of the A key (Enter) when SprintMode = tap | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixes, nvidia, rtx, ui |  |
| 1138 | Weapon wheel and radio menu not showing | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug |
| 1141 | perf(shader): emit arcp (0x10) on non-strict 1.0/x fdiv | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixed, nvidia, pipeline, pso, rtx |  |
| 1151 | Dark squares in water from light sources | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1167 | Textures vanishing | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1171 | Problems with assigning buttons and loading textures. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, settings, vram | bug |
| 1172 | Evaluate LanePairs for two more tiled cascade shadow shaders on NVIDIA Wave32 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fail, fixed, nvidia, pipeline, pixel |  |
| 1175 | frame gen shows the real fps instead the generate while using game default TAAU on upscaler | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1186 | Textures Loading Problem | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shaders, texture | bug |
| 1205 | Controller constantly and forever vibrates in game at a low rumble. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1208 | perf(shader): apply Rule::LanePairs to remaining CS_ShadowRenderTiled translations | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, rtx, shader |  |
| 1222 | Custom bindings do not work any more | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, vram | bug,needs-logs |
| 1224 | Shoreline water reflections disappear with Ultra GI in v0.7.0 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings, vram | bug |
| 1227 | road dark spots at night | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, texture, vram | bug |
| 1228 | perf: local optimization set — PGO build support, RT staging, CPU hotpaths | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, pipeline, rtx, shaders |  |
| 1233 | Add NIS as the default DLSS sharpener | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, settings, shader |  |
| 1234 | Cannot complete mission Feng Shui with Cal, the game you play on the Joy system doesn't accept mouse input. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1235 | map: add opt-in cursor fallback for missing or stale waypoint positions | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, input, pipeline, rtx, shader |  |
| 1254 | Unstable subpar performance on Ultrawide monitors | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug |
| 1256 | Delayed geometry/asset streaming during rapid camera cuts in cutscenes (e.g., Intro beach/boat scene) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fail, ram, rtx, vram | bug,needs-logs |
| 1263 | Launcher incorrectly reports MFG-Unlocker as missing on RTX 50 with Streamline installed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, geforce, launcher, nvidia, ram, rtx |  |
| 1267 | Hello dear developers, I am facing a very serious issue: everything on the screen appears in colors like pink  | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pipeline, ram, rtx, shaders | bug |
| 1269 | black squares ray-tracing visual bug | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, launcher, ram, rtx, visual, vram | bug |
| 1275 | Long Pipeline Loading | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, pipeline, ram, rtx | bug |
| 1278 | Document the paid add-on toggles (LARP_OWNED) for third-party launchers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, settings, shader |  |
| 1280 | fix(launcher): don't require MFG-Unlocker on RTX 50 GPUs (#1263) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, launcher, nvidia, pipeline, rendering |  |
| 1288 | Auto (PC) prompts stay on key caps on the first launch after a pipeline recompile | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, pipeline, ram, rtx |  |
| 1301 | Failed to create webview:WebView2 error | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug,needs-logs |
| 1315 | From 23fps to 6 on last mission Chapter 1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 1322 | compilng pipelines | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pipeline, ram, rtx, vram | bug,needs-logs |
| 1326 | Glitchy road textures. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixes, ram, rtx, texture, vram | bug,needs-logs |
| 1329 | perf(gpu): skip redundant D3D12 queries during command recording | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failures, fixed, geforce, rendered, rtx, settings |  |
| 1330 | perf(rt): reuse UAV barriers across ray-tracing batch splits | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failures, fixed, geforce, rtx, settings, shader |  |
| 1331 | Controls seems broken. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1332 | [Bug] NVIDIA Reflex oversleeping (`reflex_ms` > 50 ms) causes FPS drops to ~17.3 fps | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, settings, shader | bug |
| 1335 | [Bug] High `thin_wait_ms` spikes during high draw counts (>100 ms frames) trigger DLSS Frame Generation resets | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, geforce, nvidia, ram, rtx, settings | bug |
| 1336 | Black squares on shadows with DLSS Quality, gone with DLAA (RTX 5070, v0.7.0) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, reflex, render, rtx | enhancement |
| 1337 | Purple edges on buildings, characters and vehicles over water (v0.7.0) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts_repro, dlss, launcher, nvidia, ram, rendering |  |
| 1338 | First-person ADS crosshair missing for the assault rifle (pistol shows one) (v0.7.0) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, render, rtx |  |
| 1339 | Severe frame drops while using the binoculars (v0.7.0) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rendering, rtx |  |
| 1350 | Glass and mirrors, eyes, and glossy surfaces | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 1356 | Keyboard and mouse control regressions | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, ram, rtx, vram | bug |
| 1357 | Scissor lift at VCIA south hangars has no exit key mapped, so game becomes unplayable without controller. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 1367 | Use every core when SMT is off: size translators and in-world shader workers by physical cores | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, launcher, pipeline, rtx, settings, shader |  |
| 1372 | Blocky, hard-edged sun shadows on building pillars in daylight (v0.7.0, RTX 5060 Ti 8 GB, Series S) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, memory, ram, render, rtx | bug,needs-logs |
| 1380 | Version 0.7.0 messed up the key bindings for mouse+keyboard players | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, ui, vram | bug,needs-logs |
| 1385 | Bug | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, rtx, shaders, vram | bug |
| 1389 | fix(gpu): find existing NV profiles by executable name | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, nvidia, pipeline, settings, shader |  |
| 1395 | [Feedback] v0.7.0 · RTX 3070 8 GB · 383.8 ms hitch with 249.8 ms preparation and zero reported GPU or PSO wait | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, launcher, memory, pso, reflex |  |
| 1400 | Share HDR RCAS samples within each 8×8 tile | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, pipeline, rtx, shader |  |
| 1403 | [0.7.0] Holding RMB and pressing B triggers/sticks crouch instead of reload; interaction prompts collapse to S | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, rtx, save, vram | bug |
| 1405 | TEXTURE LATE LOAD - INS , CARS DISSAPEARING, LOW QUALITY MESHES DUE TO CPU RELATED ISSUES AFTER v.0.5.5 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pso, ram, rtx, texture | bug |
| 1413 | Improvements for low end gpus | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, render, rtx, visuals | bug |
| 1417 | Ошибка Breakpoint (0x80000003) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1425 | Reflections and shadows smear during camera movement | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 1431 | Ray-traced local shadows above Low, make Rectangle artifacts on night | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, launcher, ram, rtx, vram | bug |
| 1449 | Optimize playability for 4GB VRAM 3050 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, settings, vram | enhancement |
| 1458 | HUD and Phone texture diseapering while in 1rst person mode. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, texture, vram | bug |
| 1473 | [0.7.0] Interaction prompt keycaps flip R -> Space; R then falls through to crouch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, leak, ram, renders, rtx, vram | bug |
| 1474 | perf(formats): batch tightly packed linear texture rows up to 64 KiB | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | pipeline, rtx, settings, shader, texture |  |
| 1475 | perf(formats): copy aligned mip tail runs using the swizzle table | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, pipeline, rtx, settings, shader, texture |  |
| 1477 | building dissappering in cutscene. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, vram | bug |
| 1479 | SAMSUNG SSD 970/980/990 PRO series textures not loading / game freezing on texture load | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, texture, vram | bug |
| 1496 | Run the D3D12 detile test in an isolated child process | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, nvidia |  |
| 1502 | Sample repeated Streamline MFG status and report RR inputs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | streamline |  |
| 1508 | Report missing mesh shader and DXR 1.1 support in Windows PC Setup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failure, fixtures, rendering, rtx, shader, vram |  |
| 1511 | Shadows during the day are not perfect | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1513 | [Bug] [Performance] [Input] High mouse polling rates causes severe frame pacing issues and GPU underutilizatio | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1531 | Extend the optional indirect guard to the reported lighting dispatch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, nvidia, rtx, ui |  |
| 1532 | Retire late alias views when reservations shrink or change placement | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fail, vram |  |
| 1534 | Reuse completed capture buffers and bound the final mapped row | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, pixel |  |
| 1535 | Batch bounded mip readbacks and reduce texture upload work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, launcher, rtx, texture, ui |  |
| 1536 | Show native DLSS graphics memory guidance on 8 GiB cards | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, memory, nvidia, settings |  |
| 1537 | Explain the rendered frame cap before frame generation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, rendered, settings |  |
| 1541 | Separate spare GPU heaps from unused space in live buffers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | leak, rtx |  |
| 1542 | Reuse cached List7 interfaces for host texture barriers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | rtx, texture |  |
| 1546 | CPU 100% Usage | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, texture, vram | bug |
| 1553 | Ver 0.7 still Ray-traced local shadows above Low, make Rectangle artifacts on night | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, ram, rtx, settings, vram | bug |
| 1566 | shader: compute road normal gradients before divergent material branches | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | pixel, rtx, shader, texture |  |
| 1569 | Game keep changing buttons without changing bindings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1574 | Opt in to DLSS-G HUD and subtitle recomposition on existing UI planes | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failure, launcher, nvidia, rtx, shader |  |
| 1583 | Test uploaded buffer reuse after completed submissions | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | rtx |  |
| 1596 | fix(gpu): reduce color fringes around objects seen against water | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, memory, ram, rtx, save |  |
| 1614 | Broadcast each local shadow tile's atlas entry from its allocating lane | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | flicker, memory, rtx, shaders, visual |  |
| 1618 | 21:9 HUD Rendering incorrect position | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rendering, rtx, vram | bug |
| 1620 | Skip stale DLSS-G HUD-less colour when the stretch draw fails | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, fails, streamline, texture |  |
| 1621 | Keep ultrawide pause submenus on the active HUD scale | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, pixel, rtx, ui |  |
| 1627 | Blocky and pixelated cloud | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1630 | Ultra wide mode bug | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, rtx, settings, vram | bug,needs-logs |
| 1643 | Getting a lot of stutters | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug,needs-logs |
| 1656 | v0.7.0 - Severe VRAM allocation spikes and FPS collapse when switching DLSS modes with Ray Reconstruction enab | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, leak, memory, nvidia, rtx, texture | bug |
| 1663 | Bug with resolution on Ultrawide 21:9 2560x1080 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, renders, rtx, vram | bug |
| 1667 | [BUG] Keybinds doesnt work | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, settings, vram | bug |
| 1673 | Low Performance and high resource consumption in RTX 2050 4GB VRAM and Ryzen 5 7535HS, 16GB RAM | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1676 | CONTROLS AND BUTTONS ISSUE. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, ram, rtx, vram | bug,needs-logs |
| 1688 | perf(gpu): submit mip copy waves from slices of the resolved batch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | pipeline, rtx, settings, shader, texture |  |
| 1691 | DualSense adaptive triggers stop working when Vibration & Haptics Strength is 0 (v0.7.0) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1692 | perf(rt): use inline scratch addresses and fast ordered range lookup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, input, pipeline, rendering, rtx, settings |  |
| 1701 | в машине не работает кнопка shift | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 1709 | Prepare alias tile ranges before queue submission and keep short runs inline | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, geforce, input, rtx, vram |  |
| 1713 | Broken clouds | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1723 | Black artifacts during nighttime | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, flickering, ram, rtx, vram | bug,needs-logs |
| 1727 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, render |  |
| 1728 | Reuse pending pipeline keys to avoid a second scan during quad replay | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, failed, pipeline, rtx, shader, startup |  |
| 1733 | Keep translated shaders alive when cache writes fail | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fail, memory, nvidia, pipeline, shaders |  |
| 1734 | Grainy ground, halo around car/characters and blue fringe near water persist with DLAA, DLSS Quality and Deep  | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, render, rtx |  |
| 1741 | Only 3000> pipelines compiled in 30 minutes of launch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shaders, vram | bug |
| 1763 | Index cross-block EXEC reads for stripped shader branches | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, fixed, nvidia, pipeline, rtx, shader |  |
| 1768 | Recover pipeline workers when memory returns during startup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, memory, pipeline, pso, ram, rtx |  |
| 1771 | doesnt load the game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 1773 | Performance is terrible even at 640x384p. RTX 3060 12GB | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, nvidia, ram, render, rtx, settings | bug,needs-logs |
| 1780 | Cache runtime compute pipelines during Balanced and Full shader preparation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, pipeline, pso, rtx, settings, shader |  |
| 1783 | parashute won't open, Plane controls broken, binding feels bad. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, ram, rtx, vram | bug |
| 1789 | While driving in-game, total CPU usage is pinned at 97–100% on a 6-core/12-thread i5-12400. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, geforce, nvidia, pipeline, ram, render | bug |
| 1791 | Shift, Space when struggling/telling other character to drive not working | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, vram | bug |
| 1794 | Ultrawide: fix oversized pause-map icons and labels at 2560×1080 with an opt-in UI plane | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, rtx, save, settings, shaders |  |
| 1805 | Dynamic Weather Fix prevents scripted hurricane during Freddie's bunker mission | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, ram, rtx, vram | bug |
| 1807 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, renderer |  |
| 1809 | flickering, pixelated black squares everywhere | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | flickering, ram, rtx, vram | bug,needs-logs |
| 1813 | FPS performance struggling and sound stutter issues | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, vram | bug |
| 1815 | Using U/O for gym affects accelerating/reversing cars later | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 1818 | gpu: port async, twin and sparse improvements from Whiskey | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, launcher, nvidia |  |
| 1822 | Launcher: optional "Run as larp.exe" so clip recorders such as Medal recognize the game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, launcher, nvidia, pipeline, rtx, shader |  |
| 1826 | lod: add tree_fix option and untested LOD distance multipliers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, rtx, settings, visualsettings |  |
| 1836 | Delayed texture loading during cutscenes | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, texture, vram | bug |
| 1849 | DLSS5 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss | enhancement |
| 1857 | [v0.7.0] PowerA Fusion Pro repeatedly disconnects at USB device level during menus/cutscenes; keyboard/mouse a | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, input, ram, rtx, settings |  |
| 1858 | Add optional Xbox Color button prompts in Controls | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, memory, pipeline, renderer, rtx, settings |  |
| 1864 | Few issues i wanted to report | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickers, launcher, ram, rendering, vram | bug |
| 1870 | error: Entry 'shaders/replace/d3c330847c597f3c.compute.hlsl' not uptodate. Cannot merge. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shaders, vram | bug,needs-logs |
| 1871 | i can exit elevator | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, vram | bug |
| 1872 | error: Entry 'shaders/replace/d3c330847c597f3c.compute.hlsl' not uptodate. Cannot merge. fatal: Could not rese | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, shaders, vram | bug,needs-logs |
| 1884 | Character lighting and color. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 1886 | Lighting Disappears Depending On Angle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug |
| 1894 | Jason Face Shading Bug | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shaders, vram | bug |
| 1899 | There doesn't appear to be a setting for the experimental Reflex 2 / Frame Warp | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, reflex, vram | bug,needs-logs |
| 1902 | Docs: explain where to enable experimental Reflex 2 Frame Warp | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ngx, nvidia, reflex, settings, ui |  |
| 1931 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, render |  |
| 1939 | Add third-person and vehicle FOV settings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, pipeline, rtx, settings, shader |  |
| 1941 | Управление - настройка | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, vram | bug,needs-logs |
| 1942 | Keep shader cache source inputs identical across Git line-ending settings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, pipeline, rtx, settings, shader |  |
| 1951 | All lights of building's windows are lit. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, shaders, vram | bug |
| 1952 | Slow Pipelines on v7.1.0 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pipeline, ram, vram | bug,needs-logs |
| 1956 | Coordinate overlapping DXIL sweeps by shader hash at startup | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, pipeline, pso, rtx, shader |  |
| 1962 | Update error | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, error, ram, rtx, shaders, vram | bug,needs-logs |
| 1965 | Cannot install 0.7.1 release | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, shaders | bug,needs-logs |
| 1970 | unable to start the game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, ram, rtx, shaders, vram | bug |
| 1971 | Would you accept an optional in-game phone and radio feature? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, input, nvidia | enhancement |
| 1972 | KBM QTEs are impossible in 0.7.1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, input, ram, vram | bug |
| 1973 | i cannot Sprint using controller and the road textures are jittering | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, dlss, ram, texture, vram | bug,needs-logs |
| 1987 | After updating to version 0.7.1, compiling pipelines takes a very long time. In 30 minutes, only 4,000 of them | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, shaders, vram | bug,needs-logs |
| 1995 | Input lag and frame stall when driving a vehicle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, input, ram, rtx, vram | bug,needs-logs |
| 1996 | vodka: Failed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, geforce, launcher, memory, nvidia, renderer |  |
| 2008 | Reduce retained VRAM in small owned-copy heaps | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | memory, reflex, rtx, shader, vram |  |
| 2009 | Reduce redundant object retains during command recording | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | reflex, settings, shader |  |
| 2014 | permanent friezes every 10-15 sec | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 2015 | Audio stuttering or feeling like it is playing back at a slower speed | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 2026 | Controller crushes the audio | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, ram, rtx, vram | bug,needs-logs |
| 2039 | GameSir G7 – Random inversion of both analog sticks | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, vram | bug,needs-logs |
| 2041 | Keyboard Bindings Broken | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, save, vram | bug |
| 2050 | Separate pipeline blob read and creation times in startup cache reports | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, memory, pipeline, pso, rtx, shader |  |
| 2051 | pipeline: more runtime-only switches keep the warm manifest | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, fails, launcher, pipeline, reflex, shader_cache |  |
| 2052 | Fix misleading spatial audio flags and report endpoint initialization time | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, draw, fix, pipeline, pso, rtx |  |
| 2055 | Wyman first mission | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fix, ram, rtx, vram | bug,needs-logs |
| 2062 | Extremely slow pipeline compilation after Full Cache preparation in VODKA 0.7.1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, pipeline, ram, rtx, shaders | bug |
| 2071 | Windows at night on buildings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 2090 | xboxbvhbuilder.dll Unknown file magic | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, gtx, launcher, pixel, ram, shaders | bug,needs-logs |
| 2091 | Translator threads above normal priority: -8% on a fully busy 8-core CPU (data from a sibling port) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixed, render, rtx |  |
| 2092 | Cannot update source due to error in launcher. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shaders, vram | bug,needs-logs |
| 2109 | Report the NVIDIA shader heap profile flag without claiming a fixed size | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, launcher, nvidia, settings, shader |  |
| 2122 | Flickering / Blocky Shadows after 0.7.2 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | flickering, launcher, ram, rtx, vram | bug |
| 2128 | Missing Shader | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shader, vram | bug,needs-logs |
| 2131 | Cannot Leave scissor lift near the mission where you have to steal the red car early in the game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, input, ram, rtx, vram | bug,needs-logs |
| 2135 | [BUG] Visual Artifacts 0.7.2 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, ram, rtx, save, visual | bug |
| 2142 | Black Cubes - Fresh Install | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, vram | bug |
| 2147 | Accelerate shader compilation and reduce redundant pipeline creation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, pipeline, rtx, settings, shader |  |
| 2148 | Black squares around characters and objects | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 2154 | [PERFORMANCE] v0.7.2 - Best fps so far | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, launcher, rtx, visual | enhancement |
| 2166 | GTA 6 – Graphics Rendering Issues and Black Rectangular Artifacts in VODKA 0.7.2 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, geforce, launcher, nvidia, ram, rtx | bug |
| 2167 | black squares on the screen | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, vram | bug,needs-logs |
| 2170 | input: cruise throttle with Alt + mouse wheel for keyboard driving | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | input, pipeline, rendering, rtx, settings, shader |  |
| 2171 | v0.7.2: black block/square artifacts go away with `LARP_PROMOTE_BINDINGS=0` (RTX 4070 SUPER, Series X, 1440p) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, launcher, pipeline, ram, reflex |  |
| 2173 | V0.7.2 black squares all over the screen | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 2185 | [Windows, NVIDIAGPU] Weird reflections on any reflective surface | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, texture, vram | bug |
| 2191 | graphical glitch: floating black squares during normal gameplay | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, nvidia, ram, rtx, vram | bug |
| 2208 | [0.7.2.] How to enable DLSS 5 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss | enhancement |
| 2210 | Audio and frame stuttering in 0.7.2 was fine in previous | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug,needs-logs |
| 2216 | [v0.7.2] Black pixel artifacts and missing shader binding files after update | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pixel, ram, rtx, settings, shader | bug |
| 2220 | BLACK SQUARES ALL OVER EVERYTHING. WAS NOT PRESENT IN PREVIOUS VERSION [VODKA v0.7.1] | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, rtx, vram | bug |
| 2230 | dark blocky shadow | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, shaders, vram | bug |
| 2241 | Support for 5120x2160 resolution? (a.k.a. ultrawide 4K or 5K2K) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, vram | enhancement |
| 2245 | Report | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, ram, rtx, visual | enhancement |
| 2249 | VODKA 0.7.2 – Flickering squares and visual artifacts on ground textures and foliage (RTX 4080 SUPER) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, launcher, ram, rtx, shader, visual | bug |
| 2250 | Black artefacts on the screen | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, flickering, ram, rtx, save | bug,needs-logs |
| 2254 | No sound without Windows Spatial sound | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | audio, dlss, ram, vram | bug,needs-logs |
| 2255 | DLSS 5 Neural Rendering is unavailable on NVIDIA RTX workstation GPUs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, launcher, nvidia, rendering, rtx, settings |  |
| 2256 | fix(gpu): add 128 KiB lead lines for low element=12 fed-heap SRVs | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | error, failed, fix, rtx |  |
| 2261 | Verify Windows shader package hashes without PowerShell module discovery | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, nvidia, shader |  |
| 2264 | Reflection smearing/doubling | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, save, vram | bug |
| 2267 | Can't update from Launcher ! | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug,needs-logs |
| 2271 | Flickering textures after update & DLSS 5 not working because of drivers version | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, ram, rtx, vram | bug |
| 2285 | Feature request: option to disable/reduce the yellow tint (color grading) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, render, rtx, settings, visual | enhancement |
| 2287 | Port larp-more-better's performance work and visual options (list + measurements inside) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, memory, ram, render, rtx | enhancement |
| 2290 | docs: clarify DLSS 5 workstation exclusions and driver requirements | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fixtures, geforce, rendered, rtx, texture |  |
| 2292 | [v0.7.3] Lucia's arms, shoulders and back render dark reddish-brown while her face is normal (RTX 5070 Ti) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, nvidia, ram, render, rtx, save |  |
| 2295 | Artefacts | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 2298 | gpu: respect DXCache cooldown after scheduled working-set scans | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia |  |
| 2301 | Severe stutters on v0.7.3 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shader, vram | bug |
| 2318 | Flickering of uniform colors of soldiers | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, ram, rtx, vram | bug |
| 2323 | DLSS 5 Neural Rendering adds a white/gray veil over the scene (RTX 4090, openNR path) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, ram, rendering, rtx | bug |
| 2324 | docs: walk through enabling DLSS 5 in the Windows launcher | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, geforce, launcher, rendering, rtx |  |
| 2330 | Prepare recorded pipeline states without running a title | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failure, pipeline, pso, rtx, settings, shader |  |
| 2331 | Buildings AA/Transparency visual bug/glitch | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, fix, ram, rtx, visual, vram | bug |
| 2333 | Visual GPU hallucinations (artifacts) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, ram, rtx, visual, vram | bug |
| 2337 | Statters 5060ti 8gb | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug |
| 2339 | [v0.7.3] openNR Neural Rendering fails verification on RTX 3080 Ti ("Cannot verify all local copies of nvngx_d | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, ram, rendering, rtx | bug |
| 2345 | docs: explain first-launch pipeline compilation | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, pipeline, rtx, shader |  |
| 2351 | dlss-nr: accept FAT/exFAT file identity and log why verification fails (#2339) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, error, fails, pipeline, shader |  |
| 2352 | thin: restore always-above-normal translator priority by default (#2301) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | hitches, pipeline, rtx, shader |  |
| 2360 | Assign DLSS 5 Neural Rendering to the F6 Key | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, neural rendering, rendering | enhancement |
| 2362 | In ultra wide (3440 x 1440) the map is stretched | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug,needs-logs |
| 2365 | feat(input): switch first person from a controller via the game's native prompt | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, input, pipeline, rendering, rtx, settings |  |
| 2367 | Optimized for laptop | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, settings, visual, vram | enhancement |
| 2370 | Incorrect lightning in interiors | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug |
| 2371 | [v0.7.3] Severe stutter and frametime spikes when driving into Vice City (Series X, RTX 5070 Ti) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, launcher, nvidia, ram, rtx, settings |  |
| 2373 | Add a Lens flare switch that skips the flare's draws | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, launcher, pipeline, rtx, settings, shaders |  |
| 2374 | perf(gpu/descriptor): lock-free view_at reads through a paged seqlock | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, geforce, memory, nvidia, pipeline, rtx |  |
| 2378 | Title: Repeatable 170–340 ms gpu_wait_ms stalls + +408 MB Geometry spike during gas station refueling minigame | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, draw, hitch, ram, vram | bug,needs-logs |
| 2379 | 0.7.3 - Preparing shaders via launcher actually destroys them | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, pipeline, ram, rtx, shaders, vram | bug |
| 2380 | v0.7.3 FPS regressed since v0.7.2 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | ram, rtx, save, vram | bug,needs-logs |
| 2383 | [v0.7.3] Persistent blocky reflections and temporal smearing on reflective surfaces | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacts, dlss, pipeline, ram, rtx, settings | bug |
| 2387 | Updater aborts when the saves folder is a junction or symlink | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram |  |
| 2391 | Logical errors in moments where a character interacts with surrounding objects. | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, shader, vram | bug |
| 2394 | Add customizable controller hotkeys for in-game actions | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, dlss, launcher, neural rendering, rendering, settings |  |
| 2398 | Lens flare effect not showing | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 2401 | Doesn't want to install | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, vram | bug,needs-logs |
| 2404 | [v0.7.3] Visual Black Squares instead of shadows | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, visual, vram | bug |
| 2411 | visual bug in any overlay menu | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, settings, visual, vram | bug |
| 2426 | игра вылетает спустя 20-30 минут игры | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug |
| 2429 | (0.7.3) Tree LOD and texture flickering | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, ram, rtx, stutters, texture | bug |
| 2432 | rsync.cpp:660[setDynamicMFGParams] RSYNC: setDynamicMFGParams failed with status 1 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 2441 | have a lot of bug, can you see my log? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, save, shaders, vram | bug,needs-logs |
| 2445 | Per-shader opt-out from promoted bindings (breaks ReShade RenoDX HDR add-on since v0.7.2) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failure, pipeline, pixel, rtx, shader, ui | enhancement |
| 2448 | 0.7.3. Flickering objects and shadows (+black squares) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, ram, rtx, vram | bug |
| 2455 | Avoid re-locking the translation queue for batches already in flight | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, input, pso, reflex, rtx, save |  |
| 2460 | Combine both Wave32 halves before classifying a Full local shadow tile | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fixed, pso, rtx, save, settings, shaders |  |
| 2467 | bad framerate | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, vram | bug |
| 2469 | Keep promoted CBV scratch fills across barriers that write nothing they read | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, fails, flicker, memory, rtx, settings |  |
| 2470 | v0.7.3: CPU "preparing" time ~2-3 ms/frame higher than v0.7.0 on RTX 4090, title thread saturates | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | draw, geforce, launcher, nvidia, pipeline, ram |  |
| 2471 | Shadow flickering and wrong or black colors on characters, clothing and buildings | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickering, launcher, ram, rtx, vram | bug |
| 2472 | I cannot hear the in game conversations and dialogues, can anyone help me? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, pixel, ram, rtx, shader_replace | bug |
| 2477 | Ray Tracing / Reflection Feedback or Trails | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickers, launcher, ram, rtx, shaders | bug |
| 2483 | Let LARP_PIPELINE_MEMORY_LIMIT=off lift the low-memory compile throttle | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, memory, pipeline, ram, rtx, texture |  |
| 2484 | 0.7.3 - Hurricane rain drops are missing. (vanished as of 0.7.2) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, rtx, vram | bug |
| 2492 | Hands render though body's | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, ram, render, rtx, vram | bug |
| 2493 | Aumento extremo no de CPU depois da versão 0.7.3 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug,needs-logs |
| 2503 | Textures get stuck on a low resolution after aiming and zooming. Works fine on v0.7.1, broken on v0.7.2 and v0 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, launcher, nvidia, ram, rtx, shaders | bug |
| 2508 | ~65-157ms frame hitches & Streamline/DLSS-G timer resets on RTX 5070 Laptop | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, launcher, nvidia, pipeline, ram, rtx | bug |
| 2512 | perf(shader): deduplicate dx.op.discard calls and strip dead storeOutput select arms | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, pixel, rtx, save, shader |  |
| 2513 | Severe texture streaming issues and CPU-related performance degradation on i5-12400 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, nvidia, ram, rtx, texture, vram | enhancement |
| 2514 | Whistle function not working? | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug |
| 2524 | Bug: Jason's outfit flickers / flashes in-game | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, flickers, launcher, nvidia, ram, rtx | bug |
| 2531 | dlss-nr: add live style, strength, detail and preset controls (default to natural style) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, ngx, pipeline, rendering |  |
| 2535 | performance drop - Pegassi Towers Residence | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, save, vram | bug |
| 2544 | The game closed unexpectedly | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, ram, rtx, vram | bug |
| 2548 | feat(launcher): expose Deferred Render Lists and Texture Memory Compaction | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | config, dlss, launcher, memory, render, texture |  |
| 2549 | RT Moving Shadows Bug, Microstutters (100ms 0.01% lows, 60ms 1% lows) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacting, dlss, launcher, ram, rtx, vram | bug |
| 2560 | Reflex 2 experimental support | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, reflex | enhancement |
| 2562 | There is no option to choose on native blackwell CNN model for mfg/fg | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss | enhancement |
| 2563 | dlss 5 is missing from the launcher to be able to selected (only model) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher | enhancement |
| 2564 | [v0.7.3][openNR] RTX 4060 Laptop drops to 0.8–1.9 base FPS after Neural Rendering starts | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | geforce, memory, nvidia, ram, rendering, rtx | bug |
| 2572 | Blurry low res textures with low quality foliage | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, ram, rtx, vram | bug,needs-logs |
| 2579 | [v0.7.3] Dark band at the bottom of the screen with DLSS (RTX 5080) | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, rtx, shaders | bug |
| 2580 | [Bug] Chapter 3 'Meet the Heders': cannot reverse car out of truck container (keyboard & Xbox controller LT un | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | controller, geforce, input, nvidia, rtx |  |
| 2581 | Keep the warm manifest when toggling send-as-prepared | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | fails, pipeline, rtx, shader |  |
| 2589 | White Strips Lighting artifacting on 0.7.3 on RTX 5090 and 9800x3D 64 gigs of ram | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | artifacting, dlss, ram, rtx, settings, visual | bug,needs-logs |
| 2590 | Can't see in game stats when pressing down on the D-Pad while the fps counter is open (shift position of stats | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | nvidia, ram, vram | bug |
| 2598 | fix(launcher): prefer native DLSS 2x on GeForce RTX 40 and 50 series | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, fix, geforce, launcher, renderer, rtx |  |
| 2605 | feat(shader,gpu): translation-parity diagnostics for sampler gaps and the wave64 tail | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, failed, pipeline, rendering, shader |  |
| 2607 | Remove cache entries no run has used for 30 days | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | failed, pipeline, rtx, shader |  |
| 2608 | launcher: find Neural Rendering settings when searching for DLSS5 | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, rendering, settings |  |
| 2610 | launcher: flag missing DLSS 5 runtimes on Play when Neural Rendering is enabled | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, launcher, neural rendering, rendering, rtx, settings |  |
| 2612 | Clothes glitching | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | dlss, memory, nvidia, pipeline, ram, rtx | bug,needs-logs |
| 2614 | launcher: simplify the desktop layout and emphasize the Play action | ELIGIBLE-NVIDIA | P2-NVIDIA/Intel-feature | launcher, rtx, settings |  |
| 163 | Add save profiles: separate sets of saves, picked on the Play screen | ELIGIBLE-SHADER | P3-memory | config, leak, save, shaders |  |
| 164 | [0.5.1] Mid-distance ground renders pitch black and highlights blow out in gameplay (Series X, RTX 4070 Ti) | MIXED | P3-memory | amd, geforce, launcher, nvidia, pipeline, ram |  |
| 192 | [BUG CLOTHING] [v0.5.2] Incorrect clothing texture rendering — Fitted Tank variants | MIXED | P3-memory | amd, geforce, launcher, nvidia, ram, rtx | bug |
| 203 | No haptic feedback on xbox controller | MIXED | P3-memory | amd, launcher, nvidia, ram, rtx, vram | bug |
| 240 | v0.5.3 & v0.5.4: stutter still grows after ~5 min of gameplay (follow-up to #224, the fix didn't solve it) | MIXED | P3-memory | dlss, nvidia, ram, rtx, save, vram | bug |
| 316 | vodka: Fix and verify failed (see the log) | MIXED | P3-memory | amd, config, launcher, memory, radeon, rx 9060 |  |
| 412 | regions: tell windows that read a taken buffer from grid-cell neighbours (#212) | ELIGIBLE-GENERAL | P3-memory | memory |  |
| 423 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 435 | perf(gpu): merge heapfeed queues outside shard locks and avoid split allocations | ELIGIBLE-GENERAL | P3-memory | failures, input |  |
| 441 | perf(gpu): inline short host list snapshots and avoid redundant sendprep sorts | ELIGIBLE-GENERAL | P3-memory | failures |  |
| 448 | Since v0.5.3: FPS gets stuck at half the cap (15 of 30), F10 cap change fixes it | MIXED | P3-memory | dlss, nvidia, ram, rtx, save, vram | bug |
| 460 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 511 | Port LarpCeption's CPU-side scheduling work (join wake, job futex, lighting split + LPT, kept-mip floor) | ELIGIBLE-SHADER | P3-memory | memory, render |  |
| 516 | fix(mips): keep a floor of kept mip textures over budget (LARP_KEPT_FLOOR_MB) | ELIGIBLE-SHADER | P3-memory | fix, memory, texture, vram |  |
| 539 | Hospital cutscene runs at 12-14 fps: submissions wait ~45 ms/frame for the card (RTX 3060 Ti, Series S) | MIXED | P3-memory | amd, geforce, nvidia, ram, rtx, texture |  |
| 608 | Controller Support Extension + others | MIXED | P3-memory | amd, launcher, ram, rtx, vram | enhancement |
| 639 | Error: no table of the pieces' functions for this build (pieces): streamed buffers cannot be bound | MIXED | P3-memory | amd, launcher, nvidia, pixel, ram, rtx | bug,needs-logs |
| 668 | vodka: Setting the NVIDIA shader heap failed (see the log) | MIXED | P3-memory | amd, controller, launcher, memory, nvidia, rtx |  |
| 702 | Out of VRAM / memory (0xC0000409) | MIXED | P3-memory | arc b5, b580, memory, nvidia, ram, shaders | bug |
| 798 | [FEEDBACK REPORT] [ v0.6.1 ] — RTX 3070 8G: REFLEX 2 EXPERIMENTAL SUCCESS // DLSS-G presentation desync // VRA | MIXED | P3-memory | amd, draw, geforce, leak, memory, nvidia | bug |
| 799 | Glitch Shaders | MIXED | P3-memory | fsr, gtx, launcher, nvidia, ram, shaders | bug |
| 811 | v0.6.2: recurring driving hitches in deferred-list submission at Series S 1080p | MIXED | P3-memory | amd, geforce, nvidia, pipeline, pso, ram | bug,needs-logs |
| 901 | ultrawide: add a fit_stretch option to keep in-game screens unsqueezed (#621) | ELIGIBLE-GENERAL | P3-memory | failure, launcher, memory |  |
| 921 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 961 | fix(gpu): eliminate VRAM leaks and stale resource pinning | ELIGIBLE-SHADER | P3-memory | draw, leaks, memory, pipeline, texture, vram |  |
| 967 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 971 | fix(gpu): fix 8 GB heap sizing, D3D12MA compaction/trim, and fixed-tile routing | ELIGIBLE-SHADER | P3-memory | fail, fix, texture, vram |  |
| 975 | fix(gpu): strengthen VRAM budget enforcement, shadow demotion, and idle trimming | ELIGIBLE-GENERAL | P3-memory | memory, ram, vram |  |
| 1060 | diag(cardmem): log card memory per pool around the title's frame resets | MIXED | P3-memory | dlss, leak, linux, memory, proton, render |  |
| 1080 | [Graphics] Blocky square artifacts on vegetation when zooming in | MIXED | P3-memory | artifacts, dlss, launcher, nvidia, ram, rendered | bug |
| 1083 | Ultrawide (21:9) – Incorrect HUD scaling and menu background rendering. | MIXED | P3-memory | amd, dlss, nvidia, ram, rendering, rtx | bug |
| 1090 | gpu: bound the drawn-pipeline history to its newest keys | ELIGIBLE-SHADER | P3-memory | error, pipeline, pso, ram, save, shader |  |
| 1096 | Add optional layered ultrawide loading artwork modes | ELIGIBLE-GENERAL | P3-memory | fails, memory, startup |  |
| 1098 | shader: resolve clip and cull channels once per position export | MIXED | P3-memory | error, rx 7800, shader |  |
| 1136 | the lights on the building in the city are flickering in distance during the night | MIXED | P3-memory | amd, flickering, fsr, launcher, ram, vram | bug |
| 1140 | Feature request for 0.7.0 | ELIGIBLE-SHADER | P3-memory | fixes, hitches, texture, vram | enhancement |
| 1145 | rmb lmb bug sport | ELIGIBLE-GENERAL | P3-memory | ram, vram | bug |
| 1173 | Launcher unable to start game (Play ended with exit code 1 (0x00000001) | MIXED | P3-memory | dlss, memory, ram, rtx, shader_replace, vram | bug,needs-logs |
| 1200 | Ultrawide map | ELIGIBLE-GENERAL | P3-memory | ram, vram | bug,needs-logs |
| 1209 | perf(gpu): avoid premature flush_pending in heapfeed put_direct | ELIGIBLE-GENERAL | P3-memory | failed, memory |  |
| 1217 | Visual Glitches when generating shadows and reflections | MIXED | P3-memory | dlss, fsr, gtx, launcher, ram, visual | bug |
| 1218 | optimisation for hdd disks ? | ELIGIBLE-GENERAL | P3-memory | ram, stuttering | enhancement |
| 1226 | Allow choosing any amount of cpu threads! | ELIGIBLE-GENERAL | P3-memory | ram | enhancement |
| 1236 | v0.7.0: VRAM fills after ~6 min in-world, the GPU starts paging and base fps falls 34 → 10; an earlier streami | MIXED | P3-memory | dlss, linux, memory, nvidia, proton, ram |  |
| 1265 | fix(gpu): share the alias pool's host copies on 12 GB cards | MIXED | P3-memory | dlss, memory, pipeline, radeon, rtx, save |  |
| 1274 | Weird shadow glitch with lines on the floor *dlaa at 2k | ELIGIBLE-GENERAL | P3-memory | launcher, ram, vram | bug |
| 1284 | vodka: Failed | MIXED | P3-memory | amd, controller, launcher, memory, nvidia, render |  |
| 1298 | vodka: Failed | MIXED | P3-memory | amd, controller, launcher, memory, nvidia, render |  |
| 1328 | [Bug] Water droplets appear on vehicles in sunny weather (`weather_fix` key ignored) | ELIGIBLE-SHADER | P3-memory | launcher, ram, visual, vram | bug |
| 1352 | 手柄连接不上、设置里的“着色器替换”显示需要修复 | ELIGIBLE-GENERAL | P3-memory | launcher, ram, vram | bug |
| 1363 | Black screen (but ui fully working) | MIXED | P3-memory | amd, fsr, launcher, ram, rx580, vram | bug |
| 1365 | [v0.7.0] Severe FPS drop from 30 to 13 when Discord streaming — RTX 5070 Laptop 8GB / VRAM pressure | MIXED | P3-memory | amd, draw, geforce, memory, nvidia, pipeline | bug |
| 1369 | (6700XT) Sunlight not working accurately | ELIGIBLE-GENERAL | P3-memory | launcher, ram, vram | bug |
| 1375 | Edge/reflection flickering since v0.6.3, still on v0.7.0 | MIXED | P3-memory | dlss, flickering, fsr, launcher, ram, rtx | bug |
| 1402 | fix(framegen): keep the 4K HUD separate and pass UI alpha to DLSS-G | MIXED | P3-memory | dlss, draw, fix, fsr, input, pixel |  |
| 1408 | feat(launcher): warn when the graphics driver's shader cache drive is low | MIXED | P3-memory | amd, launcher, memory, nvidia, shader |  |
| 1412 | DLSS Glow Around Edges of Surfaces | MIXED | P3-memory | dlss, fsr, ram, rtx, vram | bug,needs-logs |
| 1426 | larp-gpu: read back all card-backed mip levels with one copy list and one wait | ELIGIBLE-SHADER | P3-memory | error, memory, texture |  |
| 1451 | sparse: name every buffer class in the LARP_RT_WHOLE log | ELIGIBLE-SHADER | P3-memory | artifacts, memory |  |
| 1463 | Rotating the view causes flashes | ELIGIBLE-GENERAL | P3-memory | launcher, ram, vram | bug,needs-logs |
| 1468 | [v0.7.0] Texture compaction: 36,000 failed relocations and zero moves over 9,000 frames (RTX 3070 Ti 8 GB) | MIXED | P3-memory | dlss, draw, failed, memory, nvidia, ram |  |
| 1469 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 1478 | VRAM leak? | ELIGIBLE-GENERAL | P3-memory | leak, memory, vram | enhancement |
| 1490 | Reduce work and allocation in shader bitcode encoding | ELIGIBLE-SHADER | P3-memory | shader |  |
| 1493 | Probe texture slice ranges lazily and merge upload reads in place | ELIGIBLE-SHADER | P3-memory | input, texture |  |
| 1539 | Document placing the decoded texture cache on an SSD | ELIGIBLE-SHADER | P3-memory | settings, texture, vram |  |
| 1555 | Test GPU object reference counts at zero and after reuse | ELIGIBLE-GENERAL | P3-memory |  |  |
| 1560 | Warn when a separate driver shader cache volume is low on space | MIXED | P3-memory | amd, fixed, launcher, pipeline, ram, shader |  |
| 1572 | Black artifacts | MIXED | P3-memory | amd, artifacts, ram, rtx, vram | bug,needs-logs |
| 1586 | SDL run time and Gym LMB and RMB delay in clicking | ELIGIBLE-GENERAL | P3-memory | controller, ram, vram | bug,needs-logs |
| 1594 | Use the full reporting interval for object and descriptor averages | ELIGIBLE-GENERAL | P3-memory |  |  |
| 1601 | RT local shadows above "low" cause flickering dark blocks on indoor walls (v0.7.0) | MIXED | P3-memory | amd, artifact, flickering, geforce, nvidia, ram | bug |
| 1606 | Black artifacts on windows, in reflections | MIXED | P3-memory | amd, artifacts, fsr, ram, rx 9060, shaders | bug,needs-logs |
| 1613 | Mask ultrawide binocular streaks behind an opt-in setting | ELIGIBLE-SHADER | P3-memory | draw, failures, memory, pipeline, shader, ui |  |
| 1623 | HDR10 picture looks flatter/washed out than larp rc4 with identical HDR calibration; persists with frame gener | MIXED | P3-memory | amd, geforce, linux, nvidia, pipeline, proton | bug |
| 1674 | Achievements? | ELIGIBLE-GENERAL | P3-memory | memory | enhancement |
| 1678 | fix(gpu): stop compaction refusing the same textures every look (#1468) | ELIGIBLE-SHADER | P3-memory | failed, fix, memory, texture |  |
| 1686 | [8 GB] Mission The End of the Road: 250-300 ms GPU frame time, VRAM 7.1-8.3 GB of 6.9 GB, 3 fps, restart does  | MIXED | P3-memory | amd, geforce, launcher, nvidia, pipeline, ram |  |
| 1694 | weird square artifacts on water edges | MIXED | P3-memory | artifacts, draw, launcher, ram, rx6800, vram | bug |
| 1703 | Skip duplicate CPU texture copies after level zero is complete | ELIGIBLE-SHADER | P3-memory | input, texture, vram |  |
| 1738 | perf(shader): sink fault URem into cold branch, expand fsub FMA contraction, and coalesce raw UAV loads/stores | MIXED | P3-memory | amd, dlss, draw, failed, memory, nvidia |  |
| 1745 | Pause shader and pipeline cache writes near disk floor | ELIGIBLE-SHADER | P3-memory | memory, pipeline, rendering, shader |  |
| 1746 | black texture and lights | MIXED | P3-memory | fsr, gtx, launcher, ram, texture, vram | bug |
| 1749 | Share archive paths across queued texture cache writes | ELIGIBLE-SHADER | P3-memory | shutdown, texture |  |
| 1751 | "VehicleAutoCenter = off" did not take effect after disables mouse and keyboard input | MIXED | P3-memory | amd, dlss, launcher, ram, vram | bug |
| 1770 | DLSS Upscaler Restarting During Cutscene Camera Transitions | MIXED | P3-memory | dlss, neural rendering, ram, rendering, stutter, vram | bug,needs-logs |
| 1785 | Extend the bounded cut predictor with exact mesh and pixel pairs | ELIGIBLE-SHADER | P3-memory | hitch, memory, pixel, settings |  |
| 1793 | shader | MIXED | P3-memory | fsr, launcher, ram, shader, vram | bug |
| 1803 | vodka: Failed | MIXED | P3-memory | amd, controller, launcher, memory, nvidia, render |  |
| 1819 | Keep shader stages and DXIL handles inline during pipeline preparation | ELIGIBLE-SHADER | P3-memory | pipeline, pso, shader |  |
| 1837 | gpu: add opt-in shadow/window VRAM caps and LARP_ALIAS_TILED=force for Wine NVIDIA | MIXED | P3-memory | failed, linux, nvidia, pipeline, proton, rtx |  |
| 1838 | pipeline: add opt-in LARP_PIPELINE_HOLD=drawn and cold graphics PSO LRU eviction | MIXED | P3-memory | linux, memory, nvidia, pipeline, proton, pso |  |
| 1855 | vodka: Failed | MIXED | P3-memory | amd, controller, launcher, memory, nvidia, render |  |
| 1859 | settings.ini values outside a knob's discrete list are silently ignored (runs at default, only a WARN in the l | MIXED | P3-memory | amd, dlss, launcher, nvidia, ram, rtx |  |
| 1865 | 0.7.1, setting ray tracing local shadows to medium, high, or ultra results in blocky stepped shadows | ELIGIBLE-SHADER | P3-memory | flicker, launcher, ram, vram | bug |
| 1868 | Title: kbm: keyboard & mouse play over bindings.ini, rebased on 0.8.0 | ELIGIBLE-GENERAL | P3-memory | fixes, memory |  |
| 1877 | GTA 6 GTX 1080 NO TEXTURE | MIXED | P3-memory | fsr, gtx, launcher, ram, texture, vram | bug |
| 1880 | Getting some weird artifacts | MIXED | P3-memory | artifacts, fsr, ram, rx 9060, vram | bug |
| 1882 | DLSS framegen doesn't work | MIXED | P3-memory | dlss, fsr, ram, rtx, streamline, vram | bug,needs-logs |
| 1891 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 1900 | [v0.7.1] FPS collapses to 2–12 in the navy shootout after picking up Lucia, starting when the cops arrive (RTX | MIXED | P3-memory | amd, draw, geforce, memory, nvidia, pipeline |  |
| 1919 | Warn about limited Windows commit capacity in PC Setup | ELIGIBLE-GENERAL | P3-memory | launcher, memory, ram |  |
| 1930 | idk i cant install | ELIGIBLE-SHADER | P3-memory | launcher, ram, shaders, vram | bug,needs-logs |
| 1933 | Avoid a second hash lookup when evicting decoded DirectStorage blocks | ELIGIBLE-GENERAL | P3-memory | hitch, memory |  |
| 1934 | Visual bug: Sharp straight-edge cutoff in boat water wake/foam behind stern | MIXED | P3-memory | amd, fsr, geforce, launcher, nvidia, ram | bug |
| 1936 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 1937 | Kettlebell swings stop counting after 2 reps, then the character keeps swinging with no trigger input | MIXED | P3-memory | dlss, input, nvidia, ram, rtx, vram | bug |
| 1944 | Rendering issues that appeared after the update | MIXED | P3-memory | amd, launcher, nvidia, ram, rendering, rtx | bug |
| 1966 | Add native support for community voice packs | ELIGIBLE-SHADER | P3-memory | audio, fix, memory, pipeline, rendering, shaders |  |
| 1976 | Please optimize for 6gb vram cards | ELIGIBLE-GENERAL | P3-memory | stutters, vram | enhancement |
| 1983 | Shimmering buildings. Improper illumination of the fog. RX 9070xt | ELIGIBLE-SHADER | P3-memory | flicker, launcher, ram, vram | bug |
| 1989 | Obrigado meu amigo | ELIGIBLE-GENERAL | P3-memory | ram | enhancement |
| 1991 | Vram don't stops gettin higher and light bug | MIXED | P3-memory | launcher, ram, rx 6600, vram, xess | bug |
| 2003 | [Feedback] v0.7.1 RTX 3070 · DLSS 3× and Reflex 2 · 540–680 ms hitches with 516–611 ms in deferred command lis | MIXED | P3-memory | dlss, draw, launcher, memory, pso, reflex |  |
| 2006 | Index longer sparse heap lists before texture compaction scans | ELIGIBLE-SHADER | P3-memory | fix, settings, texture, vram |  |
| 2021 | Black Horizontal Rectangular Artifacts on Glass Surfaces with Shadows | MIXED | P3-memory | artifacts, fsr4, launcher, ram, vram | bug |
| 2022 | Texture Bug | MIXED | P3-memory | fsr, ram, rx 6600, save, texture, vram | bug |
| 2034 | Reduce memory used by cached GPU root arguments | MIXED | P3-memory | draw, macos, memory, pipeline, ram, rtx |  |
| 2048 | Reduce peak memory when reading pipeline history | MIXED | P3-memory | draw, macos, memory, pipeline, save, settings |  |
| 2057 | Bound temporary memory when merging CPU and GPU buffer changes | MIXED | P3-memory | dlss, macos, memory, pipeline, ram, rendering |  |
| 2066 | Reduce temporary memory and CPU time when packaging DXIL shaders | MIXED | P3-memory | macos, memory, pipeline, pso, ram, settings |  |
| 2085 | Reduce CPU time and memory used to check shader lane masks | MIXED | P3-memory | input, macos, memory, rtx, shader, startup |  |
| 2093 | Artifacts/flickering on glass | MIXED | P3-memory | artifacts, flickering, fsr4, launcher, ram, rx 9070 | bug |
| 2094 | 8 gb vram running out in vice city | MIXED | P3-memory | launcher, ram, rx 6600, vram, xess | bug |
| 2099 | RT Local Shadows Fix - Mostly | MIXED | P3-memory | amd, artifacts, dlss, fix, nvidia, rendering |  |
| 2125 | Reduce peak memory when loading the game executable and DLLs | MIXED | P3-memory | fixture, input, macos, memory, pipeline, rendering |  |
| 2126 | launcher: show per-app dedicated GPU memory in Windows PC Setup | ELIGIBLE-GENERAL | P3-memory | launcher, memory, shutdown |  |
| 2134 | Reduce memory used by shader variants | MIXED | P3-memory | failures, macos, memory, pipeline, rendering, settings |  |
| 2138 | shader problem | ELIGIBLE-SHADER | P3-memory | ram, shader, vram | bug |
| 2140 | Texture bug | ELIGIBLE-SHADER | P3-memory | launcher, ram, texture, vram | bug |
| 2146 | Guns not showing in gun store | ELIGIBLE-GENERAL | P3-memory | ram, vram | bug |
| 2172 | Reduce peak memory when saving the pipeline manifest | MIXED | P3-memory | failed, macos, memory, pipeline, settings, shader |  |
| 2174 | Shaders compilation | ELIGIBLE-SHADER | P3-memory | launcher, ram, shaders, vram | bug |
| 2175 | world not rendering? | MIXED | P3-memory | fsr, launcher, ram, rendering, vram | bug |
| 2177 | black shaders and textures in the beach | MIXED | P3-memory | launcher, ram, rx 6600, shaders, vram, xess | bug |
| 2205 | Asset & texture streaming completely choked since v0.6+ (plenty of free VRAM/SSD headroom) | ELIGIBLE-SHADER | P3-memory | launcher, ram, texture, vram | bug |
| 2213 | vodka: Failed | MIXED | P3-memory | amd, error, geforce, launcher, memory, nvidia |  |
| 2229 | Reduce temporary memory when merging GPU descriptor changes | MIXED | P3-memory | draw, failed, macos, memory, pipeline, settings |  |
| 2231 | Sand flickering | MIXED | P3-memory | flickering, fsr, launcher, ram, vram | bug |
| 2239 | Reduce CPU overhead for small mip texture batches | MIXED | P3-memory | failed, macos, memory, pipeline, settings, shader |  |
| 2268 | Visual glitch underneath vehicles | MIXED | P3-memory | dlss, fsr, launcher, ram, rtx, visual | bug |
| 2275 | High frame time (ms) spikes and micro-stutters despite good FPS on RTX 3050 4GB | MIXED | P3-memory | amd, geforce, nvidia, rtx, stutters, vram | enhancement |
| 2280 | Low Available RAM up to 1 worker | ELIGIBLE-SHADER | P3-memory | failed, ram, shaders, vram | bug,needs-logs |
| 2282 | pipeline: show available MiB beside the shader worker limit | ELIGIBLE-SHADER | P3-memory | pipeline, ram, shader |  |
| 2306 | overlay: show how far VRAM usage exceeds the DXGI budget in F9 | ELIGIBLE-SHADER | P3-memory | failed, memory, rendering, vram |  |
| 2327 | Ignore zero VRAM budgets in streaming pressure decisions | ELIGIBLE-GENERAL | P3-memory | vram |  |
| 2328 | Avoid temporary host-list vectors in submission paths | ELIGIBLE-GENERAL | P3-memory |  |  |
| 2329 | Release completed allocator leases outside command-list pool locks | ELIGIBLE-GENERAL | P3-memory |  |  |
| 2376 | Speed-Adaptive Texture Streaming and Peripheral LOD | ELIGIBLE-SHADER | P3-memory | memory, mipmap, rendering, stutters, texture, vram | enhancement |
| 2382 | Controller and button compatibility failure | MIXED | P3-memory | amd, controller, radeon, ram, rtx, vram | bug,needs-logs |
| 2403 | Allow cpu worker ram limit able to be turned OFF | ELIGIBLE-SHADER | P3-memory | pipeline, ram | enhancement |
| 2419 | There are no characters | ELIGIBLE-SHADER | P3-memory | artifacts, launcher, ram, vram | bug |
| 2436 | Missing and moving terrain artifacts near open water, 7900XTX | MIXED | P3-memory | amd, artifacts, fsr, launcher, radeon, ram | bug |
| 2440 | Avoid allocating sort keys for short deferred list batches | ELIGIBLE-GENERAL | P3-memory |  |  |
| 2449 | Visual glitches in focus mode while meditating | MIXED | P3-memory | amd, ram, rtx, visual, vram | bug |
| 2453 | Return unpublished single descriptors to the correct batch after an upload refusal | ELIGIBLE-SHADER | P3-memory | failure, fix, pipeline, shader, visual |  |
| 2454 | Avoid a temporary level vector when completing streamed mip changes | ELIGIBLE-SHADER | P3-memory | pipeline, shader, texture |  |
| 2456 | [Bug] Minimap/HUD jitter with DLSS Frame Generation 2x | MIXED | P3-memory | amd, dlss, fsr, input, ram, rdna | bug |
| 2482 | Abnormally 1% and 0.1% Low Frametime Values on Startup or Upscaler Change | MIXED | P3-memory | dlss, launcher, ram, rtx, visual, vram | bug |
| 2525 | First Time Shader scanning 370000 files and only processing 53000 shaders after 32 minutes | MIXED | P3-memory | fsr, launcher, ram, rx 9070, shader, vram | bug |
| 2527 | [v0.7.3][RTX 5060 Laptop] Dark band-like water surface with stair-stepped tile edges that shift when the camer | MIXED | P3-memory | amd, dlss, nvidia, ram, rtx, vram | bug |
| 2547 | feat(hle): add VODKA's options to the game's own Settings menu | MIXED | P3-memory | launcher, linux, memory, nvidia, pipeline, proton |  |
| 2552 | pipeline: count paging-file growth room as commit headroom (#1657) | MIXED | P3-memory | failed, linux, memory, pipeline, proton, ram |  |
| 2554 | Fix falling rain: weather particle draws read zeros | MIXED | P3-memory | amd, draw, fix, linux, memory, pipeline |  |
| 2558 | vodka: Failed | MIXED | P3-memory | amd, controller, launcher, memory, nvidia, render |  |
| 2565 | pipeline: LARP_LEAN_SHADERS to run listed programs unpromoted (and turn the sun-tile guard off) | MIXED | P3-memory | amd, dlss, fixes, linux, memory, nvidia |  |
| 2586 | Shadow flickering and wrong or black colors on characters, clothing and buildings | MIXED | P3-memory | amd, fsr, geforce, launcher, nvidia, pipeline | bug |
| 2606 | Black squares in water | ELIGIBLE-GENERAL | P3-memory | launcher, ram, vram | bug |
| 5 | RT reflections: Jason's body missing in glass reflections (only hair/cap/beard visible) | ELIGIBLE-SHADER | P4-shader/visual | fixes, shaders |  |
| 78 | LOADİNG FİX | ELIGIBLE-SHADER | P4-shader/visual | fi̇x, shaders | enhancement |
| 274 | feat(overlay): Simplified and Traditional Chinese for the in-game overlays (F9 / F10) | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendered, settings, ui |  |
| 298 | Add Persian localization for the launcher and overlays | MIXED | P4-shader/visual | launcher, linux, pipeline, renderer, settings |  |
| 303 | Fix wrapped 5K lighting tiles and checkerboard vehicle reflections | MIXED | P4-shader/visual | dlss, fix, fsr, pipeline, pixel, rtx |  |
| 425 | perf(shader): reduce DXIL optimization and bitcode writing time | MIXED | P4-shader/visual | amd, failed, settings, shader |  |
| 437 | feat(overlay): add adjustable opacity | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, settings |  |
| 482 | fix(shader): replace non-ASCII em-dash in 940c2635dc1312f4.compute.hlsl | ELIGIBLE-SHADER | P4-shader/visual | error, fails, fix, shader |  |
| 487 | feat(settings): optional painted F10 menu look (menu_look) | ELIGIBLE-SHADER | P4-shader/visual | controller, input, render, settings |  |
| 514 | perf(subrender): split the lighting phase three ways and schedule heaviest phases first | ELIGIBLE-SHADER | P4-shader/visual | draw, fix, render |  |
| 521 | feat(launcher): add named settings profiles | ELIGIBLE-SHADER | P4-shader/visual | fails, launcher, settings, shader |  |
| 563 | Support SV_Barycentrics interpolation modes | ELIGIBLE-SHADER | P4-shader/visual | input, shader |  |
| 572 | Warm pipeline manifest is discarded by settings that don't affect pipelines (upscaler, DLSS preset…) | MIXED | P4-shader/visual | config, dlss, fsr, launcher, pipeline, reflex |  |
| 574 | Stabilize ray-traced sun shadows with nearest-hit traversal | ELIGIBLE-SHADER | P4-shader/visual | artifact, fixed, pixel, shaders, startup |  |
| 604 | MESH SHADER ! Pascal support | ELIGIBLE-SHADER | P4-shader/visual | shader | enhancement |
| 618 | feat(overlay): let players choose the F9 panel corner | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendering, settings |  |
| 628 | fix(launcher): warn about incomplete bundled shader packs | ELIGIBLE-SHADER | P4-shader/visual | fix, launcher, renderer, shader, ui |  |
| 658 | feat(window): allow selecting the game display at launch | ELIGIBLE-SHADER | P4-shader/visual | render |  |
| 671 | build: separate PGO training and verify WaveMatch shader packages | MIXED | P4-shader/visual | audio, launcher, linux, nvidia, pipeline, shader |  |
| 672 | fix(gpu): keep frame waits on the original tick deadline | MIXED | P4-shader/visual | dlss, fix, launcher, macos, pipeline, rtx |  |
| 753 | Blocky sunlight and flickering shadows in the opening prison bathroom, colored squares when changing global il | ELIGIBLE-SHADER | P4-shader/visual | flickering |  |
| 759 | feat(input): offer gentler low-strength DualSense rumble | ELIGIBLE-SHADER | P4-shader/visual | input, launcher, pipeline, settings |  |
| 760 | Add opt-in Simplified Chinese to in-game overlays | ELIGIBLE-SHADER | P4-shader/visual | failed, launcher, pipeline, settings |  |
| 790 | Show how many mods loaded while the game loads | ELIGIBLE-SHADER | P4-shader/visual | failed, launcher, pipeline |  |
| 831 | docs: correct the shader guide's log lines and document the CLI, runtimes, settings.ini and manual build | MIXED | P4-shader/visual | fixed, reflex, settings, shader, xess |  |
| 839 | fix(launcher): add a processor check for AVX2 (#815) and fix five bindings, pagefile and MFG settings bugs | MIXED | P4-shader/visual | avx2, launcher, linux, save, settings, shaders |  |
| 860 | perf: 3060 measurements, settings that worked, and three flag-gated layer patches (shader dumps + cheap livery | MIXED | P4-shader/visual | dlss, fsr, pipeline, rtx, settings, shader |  |
| 864 | feat(overlay): draw the F9 panel and pipeline banner in Chinese (v0.6.3) | ELIGIBLE-SHADER | P4-shader/visual | draw, launcher, pipeline, settings, shader, ui |  |
| 904 | gpu: split large indirect dispatches into eight parts (#502, #508) | ELIGIBLE-SHADER | P4-shader/visual | draw, fixes, render |  |
| 972 | Offer DLSS frame generation up to 6x where Streamline reports it (RTX 50) | MIXED | P4-shader/visual | dlss, fsr, launcher, nvidia, pipeline, rtx |  |
| 973 | Document the F10 workaround for flickering daylight strips | MIXED | P4-shader/visual | dlss, flickering, proton, rendering, rtx, settings |  |
| 996 | shaders: complete ray tracing support and RT shadows (v0.6.3) | ELIGIBLE-SHADER | P4-shader/visual | pipeline, shaders |  |
| 1000 | fix(launcher): translate save import and preset confirmation messages | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendered, save, settings |  |
| 1036 | feat(launcher): add custom environment variables option (#1026) | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, save, shaders |  |
| 1047 | Ultrawide Shadow Artifacts and HUD Fix | ELIGIBLE-SHADER | P4-shader/visual | artifacts, fix | enhancement |
| 1054 | Add Standard and Classic key layouts, expand vehicle controls and fix taskbar focus loss | ELIGIBLE-SHADER | P4-shader/visual | input, launcher, pipeline, settings |  |
| 1066 | Fix shader load hoisting and Wine buffer descriptors | MIXED | P4-shader/visual | fix, linux, shader |  |
| 1068 | Port larp fixes and features: shader fixes, FOV, screen effect and HDR settings, Discord presence, screen choi | MIXED | P4-shader/visual | amd, audio, launcher, pipeline, settings, shader |  |
| 1074 | Predefined visual fidelity presets in the launcher | ELIGIBLE-SHADER | P4-shader/visual | fixes, launcher, settings, visual | enhancement |
| 1089 | Color Improvement Option / Filters for better in-game visuals | ELIGIBLE-SHADER | P4-shader/visual | visuals | enhancement |
| 1093 | fix(map): show only the map's own cursor ring, not the Windows arrow with it | ELIGIBLE-SHADER | P4-shader/visual | fix, pipeline, shader |  |
| 1101 | Skuza, pay attention to this PR | ELIGIBLE-SHADER | P4-shader/visual | shader | enhancement |
| 1111 | feat(settings): add object detail distance steps between 1 and 1.5 (#626) | MIXED | P4-shader/visual | fails, launcher, linux, pipeline, rtx, settings |  |
| 1148 | feat(input): play the title's trigger effects on Xbox Impulse Triggers | ELIGIBLE-SHADER | P4-shader/visual | input, launcher, pipeline, settings, shader |  |
| 1181 | fix(launcher): translate three backend messages the UI showed raw or wrong | ELIGIBLE-SHADER | P4-shader/visual | error, failed, launcher, pipeline, shader |  |
| 1197 | Run the sun's tiled shadow passes with paired lanes (-0.5 to -0.7 ms on RTX 5080) | MIXED | P4-shader/visual | dlss, failure, linux, nvidia, proton, rtx |  |
| 1207 | fix(shader): stop IsInf/IsZero class checks from disabling FAST_MUL_LEGACY | ELIGIBLE-SHADER | P4-shader/visual | failed, fix, shader |  |
| 1219 | feat(overlay): localize the F10 settings menu in all launcher languages | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, render, settings, shader, ui |  |
| 1225 | Fix blocky sun shadows on faces and stale sky tiles in fog | MIXED | P4-shader/visual | amd, dlss, fail, fix, nvidia, pipeline |  |
| 1264 | Fix (Audio): Fix for Realtek Audio EQ being bypassed | ELIGIBLE-SHADER | P4-shader/visual | audio, config, fails, render |  |
| 1271 | fix(settings): LARP_UPSCALER_SCALE accepts the upscaler mode words | MIXED | P4-shader/visual | amd, dlss, failed, input, nvidia, pipeline |  |
| 1272 | fix(gpu/descriptor): keep sampler heap linear fallbacks and size the null-fill block to the fill | MIXED | P4-shader/visual | amd, failed, fix, nvidia, pipeline, proton |  |
| 1276 | fix(hle): run the storage workers level with the list translators | MIXED | P4-shader/visual | audio, dlss, draw, error, pipeline, radeon |  |
| 1281 | feat(mnk): add menu-only MenuTabLeft and MenuTabRight bindings (#1261) | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, settings, shader, ui |  |
| 1283 | feat(gameinput): add DualSense rumble gain and motor mirroring (#1087) | ELIGIBLE-SHADER | P4-shader/visual | controller, pipeline, shader, startup |  |
| 1287 | Add HDR peak brightness, black level, brightness and HUD brightness settings | MIXED | P4-shader/visual | dlss, launcher, linux, neural rendering, pipeline, pixel |  |
| 1289 | Dlss5 v0.7.0 | ELIGIBLE-SHADER | P4-shader/visual | fix, pipeline, rendering, settings, shader |  |
| 1314 | fix(gpu): preserve warm pipeline manifests across launch contexts | ELIGIBLE-SHADER | P4-shader/visual | input, pipeline, render, save, settings, shader |  |
| 1344 | Speed up PostFX shader name checks before cache lookup | ELIGIBLE-SHADER | P4-shader/visual | input, rendering, shader, startup |  |
| 1379 | feat(launcher): add Old cache cleanup setting and update prompt (#1273) | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, settings, shaders |  |
| 1381 | feat(launcher): add a headless Play shortcut for Playnite and other front-ends | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, save, shader |  |
| 1396 | fix(gpu): hit-test menu slider against rendered backbuffer size | ELIGIBLE-SHADER | P4-shader/visual | failed, fix, rendered, settings |  |
| 1409 | Improvement for low end gpus | ELIGIBLE-SHADER | P4-shader/visual | fix, render, visuals | enhancement |
| 1418 | feat(): Adding Discord Rich Presence to the launcher, needs to… | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, rendering, settings, shader |  |
| 1428 | fix(loader): recover a frame batch take when the context pool is empty | MIXED | P4-shader/visual | error, fix, launcher, linux, pipeline, rtx |  |
| 1432 | hle: map swapped mouse buttons before the sample reads them | ELIGIBLE-SHADER | P4-shader/visual | failed, fixed, pipeline, shader |  |
| 1440 | fix(input): turn the input method off for the game window (#1433) | ELIGIBLE-SHADER | P4-shader/visual | fix, input, pipeline, rendering, shader |  |
| 1492 | Test pager releases between sampling and waiter registration | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 1500 | Check glass prepass IDs against the shader RDNA2 classifier | ELIGIBLE-SHADER | P4-shader/visual | failed, shader |  |
| 1501 | Keep scaled HUD rendering available at 4K | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendering, settings, ui |  |
| 1503 | Collect exposure readbacks without cloning every written texture | ELIGIBLE-SHADER | P4-shader/visual | texture |  |
| 1504 | Reuse decoded graphics states during drawn-shader preparation | ELIGIBLE-SHADER | P4-shader/visual | fixture, pipeline, shader, startup |  |
| 1514 | Advanced toggle to bypass non-NVIDIA adapter checks for DLSS / RR / FG (NeuralHub / NGX wrapper support) | MIXED | P4-shader/visual | amd, dlss, error, launcher, ngx, nvidia | enhancement |
| 1521 | Test a valid-looking pipeline hint at the reader chunk boundary | ELIGIBLE-SHADER | P4-shader/visual | draw, failed, fixture, input, pipeline |  |
| 1523 | Test placed texture descriptor address width and mip generations | ELIGIBLE-SHADER | P4-shader/visual | failed, texture |  |
| 1525 | Fold literal zero in legacy shader products and preserve non-finite sign masks | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 1526 | Keep automatic Play bound to the requested shader inputs | ELIGIBLE-SHADER | P4-shader/visual | fixes, launcher, settings, shader |  |
| 1528 | Run runtime and shader integration tests in one Cargo command | ELIGIBLE-SHADER | P4-shader/visual | failure, launcher, shader, startup |  |
| 1529 | Keep pipeline progress responsive when the worker queue is busy | ELIGIBLE-SHADER | P4-shader/visual | pipeline, startup |  |
| 1538 | Keep HDR paper white changes out of pipeline cache identity | ELIGIBLE-SHADER | P4-shader/visual | pipeline, settings, shader, visual |  |
| 1540 | Show the GPU budget at each texture pressure transition | ELIGIBLE-SHADER | P4-shader/visual | texture |  |
| 1554 | Limit classifier override cache changes to the three affected shaders | MIXED | P4-shader/visual | amd, draw, nvidia, pipeline, rtx, shaders |  |
| 1559 | Make per-driver native PSO caches opt-in and retain shared warm-up hits by default | MIXED | P4-shader/visual | amd, proton, pso, rtx, settings, startup |  |
| 1561 | Round NVIDIA point samples for the min/max shadow pyramid | MIXED | P4-shader/visual | geforce, launcher, nvidia, radeon, rendered, rtx |  |
| 1571 | Port seamless controller + KB/M input and dynamic HUD prompt switching from larp v1.3.1 | ELIGIBLE-SHADER | P4-shader/visual | controller, flicker, input | enhancement |
| 1579 | Hide stale shader results when preparation inputs change | ELIGIBLE-SHADER | P4-shader/visual | failure, shader |  |
| 1588 | fix(hle): keep the title's idle-priority threads above the driver's background compiler | MIXED | P4-shader/visual | dlss, fix, fsr, hitches, rtx, rx 9070 |  |
| 1590 | Keep explicit ray-tracing overrides in launcher runs | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 1593 | Reuse pending write indexes and bounded submission snapshots | ELIGIBLE-SHADER | P4-shader/visual | texture |  |
| 1617 | Reduce CPU work decoding warm pipeline manifest keys | ELIGIBLE-SHADER | P4-shader/visual | input, pipeline, startup |  |
| 1641 | overlay/launcher: add Simplified Chinese F10 menu, CJK font rendering, and LARP_OVERLAY_LANG | MIXED | P4-shader/visual | config, launcher, rdna, rendering, settings |  |
| 1652 | Weather: season override, Rain Fix and F10 weather/time options | ELIGIBLE-SHADER | P4-shader/visual | launcher, save, settings, shader |  |
| 1669 | Shaders loading ETA | ELIGIBLE-SHADER | P4-shader/visual | shaders | enhancement |
| 1670 | Hide misleading render size estimates when Ultrawide selects the output | ELIGIBLE-SHADER | P4-shader/visual | fixed, launcher, render |  |
| 1682 | Uncapped UI framerate | ELIGIBLE-SHADER | P4-shader/visual | fix, render, ui | enhancement |
| 1685 | Reject DXBC parts that overlap the container header | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 1690 | Validate DXIL program offsets and layouts | ELIGIBLE-SHADER | P4-shader/visual | fixed, shader |  |
| 1700 | Native settings menu: lists and rows that show what they depend on (on top of #1404) | MIXED | P4-shader/visual | controller, dlss, fixes, fsr, neural rendering, rendering |  |
| 1705 | gameinput: turn sustained USB DualSense menu rumble into a single tap | ELIGIBLE-SHADER | P4-shader/visual | audio, draw, input, renderer, settings, texture |  |
| 1726 | Reuse successful offline pipeline checks across identical translations | MIXED | P4-shader/visual | amd, failed, input, launcher, pipeline, rtx |  |
| 1730 | Skip fractional coverage calculations for whole-scale overlay text | ELIGIBLE-SHADER | P4-shader/visual | pixel, rendered |  |
| 1742 | Cache descriptor list use on each host pipeline | ELIGIBLE-SHADER | P4-shader/visual | pipeline, shader |  |
| 1743 | Use a single first-bind lookup for PSO reporting and retention | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, pso |  |
| 1744 | Reuse shader store analysis after indirect draws | ELIGIBLE-SHADER | P4-shader/visual | pipeline, pso, shader |  |
| 1750 | Wake the texture cache writer only when its queue becomes nonempty | ELIGIBLE-SHADER | P4-shader/visual | shutdown, texture |  |
| 1756 | Fix photo mode PNG export | ELIGIBLE-SHADER | P4-shader/visual | fix, pipeline, save, settings, shader |  |
| 1762 | Count queue contention against bounded pipeline waits | ELIGIBLE-SHADER | P4-shader/visual | pipeline |  |
| 1764 | fix(input): FollowPadLayout = 0 presses and labels pad buttons as written | ELIGIBLE-SHADER | P4-shader/visual | controller, input, pipeline, settings, shader |  |
| 1765 | Add optional "Stream-friendly Borderless" (no Direct Flip) display mode for DLSS Frame Gen / MFG capture | MIXED | P4-shader/visual | dlss, fixes, fsr, nvidia, rendered, settings | enhancement |
| 1767 | Recover quad pipeline preload priority from exact usage history | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, shader |  |
| 1778 | Look up a preloaded quad pipeline before cloning its shader list | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, shader |  |
| 1779 | Avoid synchronously loading draw history when reporting pipeline stalls | ELIGIBLE-SHADER | P4-shader/visual | draw, pipeline, shader |  |
| 1786 | Skip the draw history writer for previously persisted pipeline keys | ELIGIBLE-SHADER | P4-shader/visual | draw, failed, pipeline, startup |  |
| 1795 | perf(shader): use transitive finiteness analysis for legacy_mul in class-checking shaders | ELIGIBLE-SHADER | P4-shader/visual | pixel, shader |  |
| 1821 | PresentMon Integration and Automated Benchmarking | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendering, save, settings | enhancement |
| 1827 | feat(overlay): add optional vehicle speedometer overlay (LARP_SPEEDOMETER) | ELIGIBLE-SHADER | P4-shader/visual | pixel, renderer |  |
| 1828 | Skip the rectangle lookup for ordinary non-indexed draws | ELIGIBLE-SHADER | P4-shader/visual | draw, failed, pipeline |  |
| 1831 | feat(settings): streamline launcher and in-game settings with integrated controller calibration | MIXED | P4-shader/visual | dlss, input, launcher, linux, nvidia, pipeline |  |
| 1839 | dlssfg: add direct NGX DLSS-G with dedicated present_queue GPU-fence pacer | MIXED | P4-shader/visual | amd, dlss, failed, fsr, linux, nvidia |  |
| 1847 | Add opt-in D3D12 frame capture and offline replay with RenderDoc | MIXED | P4-shader/visual | linux, renderdoc, shutdown |  |
| 1850 | perf(shader): keep CS_GenerateShadowMasks* body wave-local on Wave32 (~58x faster in hair close-ups) | MIXED | P4-shader/visual | amd, dlss, failed, fixes, linux, nvidia |  |
| 1862 | Add Nintendo Switch button prompts in Controls | ELIGIBLE-SHADER | P4-shader/visual | draw, input, launcher, renderer, settings, shader |  |
| 1875 | kbm: optional LmbMelee, fire key melees unless LT is held | ELIGIBLE-SHADER | P4-shader/visual | controller, input, pipeline, settings, shader |  |
| 1887 | overlay: add panel_corner setting (LARP_PANEL_CORNER) for F9 corner placement | ELIGIBLE-SHADER | P4-shader/visual | launcher, pipeline, settings |  |
| 1903 | Launcher: show cumulative playtime on the Play page | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 1918 | Estimate remaining shader preparation time in the launcher | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 1921 | Accept a launch-time resolution preset in vodka run | ELIGIBLE-SHADER | P4-shader/visual | fail, launcher, shader, startup |  |
| 1923 | Defer dynamic season sync during scripted weather handoffs | ELIGIBLE-SHADER | P4-shader/visual | fix, save, shader |  |
| 1924 | Offer DLSS startup recovery after an NVIDIA NGX access violation | MIXED | P4-shader/visual | dlss, fsr, launcher, ngx, nvidia, settings |  |
| 1960 | Compare PresentMon captures with a standalone frame-time report | ELIGIBLE-SHADER | P4-shader/visual | error, hitches, launcher, rendering, shader |  |
| 1967 | settings: grouped graphics presets, one search and clearer launcher tabs | MIXED | P4-shader/visual | controller, dlss, draw, launcher, linux, nvidia |  |
| 2027 | feat(input): port smooth_steering from larpcity/larp#4329 | ELIGIBLE-SHADER | P4-shader/visual | fixes, input, pipeline, settings, shader |  |
| 2061 | gpu/pipeline: shadow draws wait for their pipeline (LARP_SHADOW_WAIT) | MIXED | P4-shader/visual | draw, failed, fixes, pipeline, radeon, rdna |  |
| 2064 | Name the game DLLs missing from the game folder | ELIGIBLE-SHADER | P4-shader/visual | error, launcher, pipeline, shader, startup |  |
| 2079 | Extra CPU Threads | ELIGIBLE-SHADER | P4-shader/visual | rendering | enhancement |
| 2086 | fix(launcher): check for a missing Agility SDK before launch | ELIGIBLE-SHADER | P4-shader/visual | fix, launcher, shaders |  |
| 2100 | gpu: support an optional rendered FPS ceiling via LARP_MAX_FPS | ELIGIBLE-SHADER | P4-shader/visual | launcher, rendered, settings |  |
| 2102 | Keep storage and test changes out of translated shader cache keys | ELIGIBLE-SHADER | P4-shader/visual | settings, shader |  |
| 2104 | Offer whole-number frame caps from 20 to 60 FPS in the launcher and F10 | MIXED | P4-shader/visual | launcher, linux, rendered, settings |  |
| 2106 | Add optional saturation control for 8-bit SDR scenes | ELIGIBLE-SHADER | P4-shader/visual | shader, ui, visual |  |
| 2121 | Expose stream-friendly borderless capture in Windows graphics settings | MIXED | P4-shader/visual | config, dlss, launcher, linux, pixel, settings |  |
| 2137 | fix(pipeline): reuse the warm manifest across overlay language changes | MIXED | P4-shader/visual | failed, launcher, linux, pipeline, settings, shader |  |
| 2150 | launcher: distinguish missing shader binding metadata from missing sh… | ELIGIBLE-SHADER | P4-shader/visual | launcher, shader |  |
| 2162 | gpu: allow isolating promoted shader replacements during artifact tes… | ELIGIBLE-SHADER | P4-shader/visual | artifact, save, settings, shader, visual |  |
| 2182 | Implement HDR-LARP fixes by sov87 to fix the games HDR tonemapping | ELIGIBLE-SHADER | P4-shader/visual | fixes, visuals | enhancement |
| 2233 | pipeline: reuse the warm manifest when upscaler SDK folders move | MIXED | P4-shader/visual | dlss, failed, fsr, pipeline, render, settings |  |
| 2321 | launcher: show core-relative paths for missing or damaged runtime files | MIXED | P4-shader/visual | failure, launcher, renderer, rx 570, startup |  |
| 2325 | Add pure-Rust gyro aiming (DS4/DualSense/SDL3, gravity fusion, activation, accel) | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, settings, shader |  |
| 2334 | launcher: add five independent Quality & World presets | MIXED | P4-shader/visual | draw, launcher, linux, settings, texture, visual |  |
| 2384 | Better wired DualSense and Edge feedback with guided launcher tests | ELIGIBLE-SHADER | P4-shader/visual | config, launcher, pipeline, settings |  |
| 2410 | fix(ultrawide): draw the borderless letterbox in one window under Wine | MIXED | P4-shader/visual | dlss, draw, fix, fsr, launcher, linux |  |
| 2412 | fix(gameinput): raise poll thread priority to ABOVE_NORMAL on Windows | MIXED | P4-shader/visual | controller, failed, input, linux, shader |  |
| 2443 | DualSense: enhanced adaptive triggers with an F10 Triggers page | ELIGIBLE-SHADER | P4-shader/visual | controller, launcher, pipeline, settings, shader |  |
| 2452 | launcher: add Xbox and PlayStation controller navigation | MIXED | P4-shader/visual | input, launcher, linux, settings, visuals |  |
| 2485 | Name the compiler and the fix when DXC is too old for HLSL 2021 | ELIGIBLE-SHADER | P4-shader/visual | error, fails, launcher, shaders |  |
| 2495 | Fix full trigger pulls and rumble for the new Steam Controller | ELIGIBLE-SHADER | P4-shader/visual | controller, fix, pipeline, rendering, shader |  |
| 2510 | fix(ultrawide): opt-in UI plane at the ultrawide UI size for the pause map (LARP_UW_MAP=plane) | MIXED | P4-shader/visual | amd, fix, launcher, pipeline, rtx, settings |  |
| 2511 | perf(shader): unwrap legacy_mul zero guards whose users all map NaN to 0 | ELIGIBLE-SHADER | P4-shader/visual | shader |  |
| 2517 | pipeline: 16-shard packfile cache & smooth ETA timer | ELIGIBLE-SHADER | P4-shader/visual | failed, pipeline, shaders |  |
| 2522 | Keep the last good on-foot pad layout instead of falling back to Classic (#1304) | ELIGIBLE-SHADER | P4-shader/visual | controller, fixes, pipeline, settings, shader |  |
| 2541 | feat(hle): third-person FOV settings, on foot and in a vehicle | ELIGIBLE-SHADER | P4-shader/visual | failed, pipeline, settings, shader |  |
| 2553 | settings: list the keys this version doesn't know, and mark them in settings.ini (#1999) | MIXED | P4-shader/visual | antilag, fails, launcher, pipeline, settings, shader |  |
| 2585 | Fix flickering dark strips on water in the tiled local-light pass | MIXED | P4-shader/visual | amd, dlss, failure, fix, flickering, nvidia |  |
| 4 | No controller Input | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher |  |
| 59 | Ultrawide, but without the Ultrawide mod | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 61 | Adding Support for Arabic Translation Mods | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 77 | feature request: add setting in launcher to generate a quick play desktop shortcut | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings | enhancement |
| 86 | Modern GUI menu like Larp | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings | enhancement |
| 160 | Save profiles: keep separate sets of saves and switch between them in the launcher | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, save | enhancement |
| 214 | Feature Request: Merge upstream DualSense speaker, haptics and Bluetooth improvements | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher, settings | enhancement |
| 217 | Add native DLSS 5×, 6× and Dynamic Multi Frame Generation | MIXED | P5-launcher/UX/diagnostics | dlss, fixed, fsr, launcher, nvidia, rtx |  |
| 261 | [Feature]: Support for Multi-Monitor Setups | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics |  | enhancement |
| 297 | DLSS frame generation: allow 5x and 6x where Streamline reports them (RTX 50) | MIXED | P5-launcher/UX/diagnostics | dlss, fsr, launcher, linux, rtx, settings |  |
| 305 | Support native truekeys | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 342 | Add optional TrueKeys keyboard and mouse support to the launcher | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixes, input, launcher | enhancement |
| 382 | build: treat empty inherited CARGO_* variables as unset in build-release.ps1 | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, fails, launcher |  |
| 395 | A way to disable mouse/keyboard inputs (besides menu stuff like F9/F10) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input | enhancement |
| 401 | launcher: add MMCSS health check to PC Setup | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher |  |
| 413 | launcher: HDR peak brightness and paper white options (#318) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config, input, launcher |  |
| 434 | Current Prompts option misleading | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher | enhancement |
| 440 | perf(gpu): fix words_for TLS shape-cache bypass / double hash and cut descriptor hot-path allocs & div | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | failures, fix |  |
| 500 | [Feature] Open/close the F10 menu with a controller combo (View + Menu / Create + Options) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, settings |  |
| 501 | feat: local achievements (notices, in-game list, no network) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input, save, settings |  |
| 544 | feat(dualsense): PS5 DualSense behaviour through SDL | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher, settings |  |
| 568 | Radio Button on Keyboard PC | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics |  | enhancement |
| 579 | Keyboard settings from larpcity | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings | enhancement |
| 582 | feat: add GTA+ unlock option | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 617 | feat(input): toggle the settings menu with controller shortcuts | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, settings |  |
| 636 | feat(input): support controller-only gameplay while keeping menu keys | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input |  |
| 660 | feat(launcher): add a quick play desktop shortcut | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, launcher, settings |  |
| 736 | (Launcher) Add an import option for exe icon. | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 789 | mouse wheel zoom for binoculars and scopes (working patch on v0.6.1) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixed, input, settings | enhancement |
| 808 | FPS Graph Location, Size, Opacity Selection In Launcher | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 810 | Add option to choose monitor | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings | enhancement |
| 867 | feat(launcher): add optional Discord Rich Presence | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 874 | Can not sprint when hold down botton SHIFT | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings | enhancement |
| 897 | mnk: add a doubletap SprintMode (#321) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixes, launcher, settings |  |
| 899 | mnk: take the first key when a single-key action lists several (#712, #496) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input, launcher, save |  |
| 934 | Plane controls | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings | enhancement |
| 963 | Optional Discord Rich Presence (RPC) toggle | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings | enhancement |
| 1026 | Add option to set custom enviroment variables in launcher | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1072 | Add Lithuanian launcher language (lt locale) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config, launcher, ui |  |
| 1084 | kbm: keyboard & mouse play over bindings.ini (key prompts, menu mouse, vehicle keys, per-mode layouts) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, fixes, input |  |
| 1087 | DualSense rumble in grass — cause and fix (larp-frontier RC11.2) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, config, fix | enhancement |
| 1120 | feat: choose the monitor for borderless fullscreen | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 1121 | Add an option to select release versions to install from in the launcher | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1126 | RecompLauncher support | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 1150 | Tiny QOL for launcher: remember maximize state | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1231 | HDR HUD nits control | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1242 | RecompLauncher support | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 1261 | Menu-only keys for menu tab switching (e.g. MenuTabLeft = Q, MenuTabRight = E) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fix, input, ui | enhancement |
| 1279 | Switch Joycon On-Screen Button Prompts/UI | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | ui | enhancement |
| 1341 | Add a Performance overlay type setting to the launcher and F10 menu | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 1354 | Add membership boosts option | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings | enhancement |
| 1361 | feat(input): navigate the phone with the mouse wheel and confirm with Shift while driving | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher |  |
| 1382 | Save file swap from previous launcher | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, save | enhancement |
| 1387 | buttons delay in gym minigames | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher | bug |
| 1404 | VODKA's settings as a tab of the game's own settings menu (LARP_NATIVE_MENU=1, build 1.0.2.1) | ELIGIBLE-SHADER | P5-launcher/UX/diagnostics | audio, draw, save, settings |  |
| 1446 | Add a discord register games | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1467 | Playtime Counter | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1482 | Feature Request: Add 2560x1080 (21:9) resolution support | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings | enhancement |
| 1497 | Document a workaround for local shadow rectangles | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 1506 | Fix mouse and controller input around the game menu | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, settings |  |
| 1519 | Anchor frame-event waits and poll timeouts to the sampled clock | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | hitch_frame_wait |  |
| 1582 | Reuse bounded copy plans and skip redundant step scans | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, ui |  |
| 1591 | Protect external bindings edits from stale launcher saves | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, save, settings |  |
| 1600 | fix(mnk): recapture escaped mouse cursor and preserve Space/jump input | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | controller, input, launcher |  |
| 1638 | 2 actions have the same button? | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config | enhancement |
| 1648 | fix(controls): match GTA VI Default scheme and add Standard/Classic presets | MIXED | P5-launcher/UX/diagnostics | controller, launcher, rdna, settings |  |
| 1696 | Resolution options in F10 menu | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings | enhancement |
| 1706 | test(core): cover repository escape through Windows junctions | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config |  |
| 1717 | test(loader): cover malformed relocation block bounds | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | config |  |
| 1725 | fix(gameinput): keep DualSense trigger resistance when vibration strength is 0 | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, launcher, settings |  |
| 1806 | Mouse features | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings | enhancement |
| 1833 | Enable Exit Game under Pause → Game on build 1.0.2.1 | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input, launcher, save |  |
| 1846 | [Launcher]: the bottom left "check updates" button is broken and doesnt update the launcher. | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fix, launcher | enhancement |
| 1888 | settings: list ignored settings.ini values in startup summary (#1859) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings, startup |  |
| 1892 | DualSense Controller Audio and Vibration - Root Cause and Fix (Common to VODKA / larp Branches) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, controller, launcher | enhancement |
| 1897 | GTA online/extra features  | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | startup | enhancement |
| 1908 | Use the mouse wheel on the vehicle radio wheel and the phone | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixes, launcher |  |
| 1909 | Customizable FPV binding | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 1914 | Make the first-person camera shortcut configurable | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings |  |
| 1947 | settings: clamp out-of-list numeric settings.ini values to nearest choice | MIXED | P5-launcher/UX/diagnostics | dlss, failed, fixes, fsr, settings, xess |  |
| 1954 | Add Vietnamese launcher language | MIXED | P5-launcher/UX/diagnostics | config, launcher, linux, settings |  |
| 1978 | Could you add a Chinese language option to the F10 menu? | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics |  | enhancement |
| 1985 | Add quality presets and profiles | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher |  |
| 1994 | Read mouse buttons as logical when primary and secondary are swapped | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fail |  |
| 2012 | Custom FPS limit (28 for example) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, ui | enhancement |
| 2013 | fix(scripts): accept a runtime DLL that an installed driver's catalog also lists | MIXED | P5-launcher/UX/diagnostics | failure, fix, launcher, nvidia, xess |  |
| 2103 | Add unlimited host frame pacing without overriding the simulation timer | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher |  |
| 2105 | Add opt-in DualSense rumble mirroring and gain for HID and SDL | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 2107 | Remember the launcher’s maximized state across sessions | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, startup |  |
| 2153 | gpu: isolate translator priority from power throttling for A/B tests | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixed, settings, startup |  |
| 2266 | RecompLauncher support | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 2283 | launcher: retry a reset connection once before reading an update down… | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, failures, launcher |  |
| 2316 | launcher: isolate ignored settings.ini entries in Logs | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings, ui |  |
| 2320 | launcher: find the frame-rate cap by FPS limit and target | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher, settings, ui |  |
| 2388 | launcher: skip the pre-update save backup when saves is a link | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, launcher, save |  |
| 2415 | gameinput: select DualSense rumble mode by firmware and handle start/stop | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | audio, input, settings |  |
| 2490 | launcher: mirror update fallback always fails — asset 302 lands on lucia.st, not in allowed_update_url | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | error, fails, launcher |  |
| 2491 | launcher: updater ignores the Windows system proxy (reqwest built without the system-proxy feature) | MIXED | P5-launcher/UX/diagnostics | error, launcher, macos, settings |  |
| 2520 | launcher: retry the main window visible when hidden WebView2 creation fails | MIXED | P5-launcher/UX/diagnostics | controller, error, launcher, linux, rtx |  |
| 2530 | launcher: allow lucia.st mirror redirect host in allowed_update_url (#2490) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fail, fixes, launcher |  |
| 2567 | Request to add native input and F10 menu language switching | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | input | enhancement |
| 2578 | Can i change framerate to 25? couldn't change through cvar | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 2583 | RecompLauncher support | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | settings |  |
| 2587 | Cheats Menu | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | launcher | enhancement |
| 2595 | Can't see in game stats when pressing down on the D-Pad (shift position of stats) | ELIGIBLE-GENERAL | P5-launcher/UX/diagnostics | fixed | enhancement |
| 108 | missing resolution | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 116 | "Could you please add a Mandy mode toggle?" | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 120 | Photos made in phone are  stretched in ultrawide resolution | ELIGIBLE-GENERAL | P6-performance | fix | enhancement |
| 162 | DualShock4 support | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 177 | Dedicated map key | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 238 | KB+M controls in menus/map currently interfere with the photo studio mode | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 250 | v0.5.3+ Breaks camera with TrueKeys | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 287 | Add mods/trainers install support | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 290 | ultrawide issue | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 332 | Story softlock at 50% completion | ELIGIBLE-GENERAL | P6-performance | controller | enhancement |
| 339 | Xbox Controller | ELIGIBLE-GENERAL | P6-performance | controller | enhancement |
| 347 | Pls fix Reflection Ray Tracing! | ELIGIBLE-GENERAL | P6-performance | fix | enhancement |
| 359 | enhance the save functionality | ELIGIBLE-GENERAL | P6-performance | save | enhancement |
| 436 | Ultrawide 16:9 HUD Elements | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 447 | docs: describe build-deps.ps1, the Rust host toolchain and GNU builds | ELIGIBLE-GENERAL | P6-performance |  |  |
| 493 | Moving the FPS counter | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 512 | perf(hle): wake job workers when the main thread joins an unfinished task graph (LARP_JOIN_WAKE) | ELIGIBLE-GENERAL | P6-performance |  |  |
| 513 | perf(hooks): SysDependency worker wake/sleep through WaitOnAddress instead of events (LARP_JOB_FUTEX) | ELIGIBLE-GENERAL | P6-performance |  |  |
| 538 | More Ultrawide screen options | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 550 | Is there a way to enable sound from the dualsense while using a computer with 7.1 channel speakers? | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 577 | MAKE A FOV adjuster 30-120 or 50-120 in first person | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 595 | Mod Request: Remove the snake from Jason's House | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 619 | [Feature Request] Analog trigger controls for keyboard & mouse minigames | ELIGIBLE-GENERAL | P6-performance | input | enhancement |
| 643 | Allow ray tracing to be turned OFF | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 678 | perf(gpu): reuse submission buffers and stop at the first unfinished flight | ELIGIBLE-GENERAL | P6-performance |  |  |
| 684 | Gas pedal takes forever to start moving the car | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 697 | gta vi modding fluxer | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 704 | Feature Request: Photo Mode Local Saving | ELIGIBLE-GENERAL | P6-performance | error, save | enhancement |
| 738 | Rebind Aircraft gas and brake | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 750 | 2gb nvprofile for 12gb cards | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 772 | 照片导出 | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 778 | Show CPU & GPU Temperatures in the F9 Overlay | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 830 | fix(ci): catch remote scripts piped into iex and stop counting release links as attached logs | ELIGIBLE-GENERAL | P6-performance | fix |  |
| 852 | Mandy love mod | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 879 | Controller key mouse? | ELIGIBLE-GENERAL | P6-performance | controller | enhancement |
| 922 | Option to revert graphical downgrades/go back to retail graphics | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 948 | PS5 touchpad support | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 955 | Shave down original built-in animation input lag | ELIGIBLE-GENERAL | P6-performance | input | enhancement |
| 966 | Toggle compilation progress overlay at runtime | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1002 | Make DualSense haptics actually work | ELIGIBLE-GENERAL | P6-performance | audio, controller, fix |  |
| 1015 | Option To Turn Off Lens Flare | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1028 | Automatically hide mouse cursor in menus | ELIGIBLE-GENERAL | P6-performance | controller | enhancement |
| 1061 | key binds for airplanes | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1086 | DualSense speaker at 5.1 / 7.1 — cause and fix (larp-frontier RC11.2) | ELIGIBLE-GENERAL | P6-performance | audio, controller, fix | enhancement |
| 1154 | fix(ci): catch remote scripts piped into iex in the anti-malware guard | ELIGIBLE-GENERAL | P6-performance | fails, fix |  |
| 1160 | rt: keep ALLOW_COMPACTION on in-place AS updates on non-NVIDIA hosts | MIXED | P6-performance | amd, nvidia, radeon, rdna, rx 7800 |  |
| 1164 | Parashute won't open, Plance controls broken, binding sucks in 7.00, please fix.  | ELIGIBLE-GENERAL | P6-performance | fix | enhancement |
| 1179 | Old keybinds | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1215 | 16:9 HUD title, even at ultrawide resolutions. | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1220 | [0.7.0]Fight Keyboard bind not working properly. | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1334 | First Person Mode Unable to Reverse Back | ELIGIBLE-GENERAL | P6-performance | save | enhancement |
| 1370 | Support for 16:9 | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1398 | Recheck the streaming budget under the pager lock | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1399 | Use the full reporting interval for Submit Ahead averages | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1401 | Reduce atomic increments on full pager releases | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1423 | larp-gpu: make Object::release return the post-decrement count from one atomic op | ELIGIBLE-GENERAL | P6-performance | failure |  |
| 1424 | larp-gpu: wrap the setnames ring with a mask instead of a modulo (LIMIT is a power of two) | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1488 | Anxious for Ultimate-pre-release version selector | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1510 | Add total playtime tracker | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1520 | Reuse presentation plane lists in frame generation | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1522 | Exercise configured upload gaps and staging stripe coverage | ELIGIBLE-GENERAL | P6-performance | fail |  |
| 1545 | Upscaling and auto exposure | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1567 | RDNA1 SUPPORT PLEASE | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1584 | Keep DirectStorage readers asleep for empty and status-only submissions | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1671 | Extend sequential mip storage completions in place | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1672 | Bump outcome/VI-Ultrawide to the newest version | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1708 | fix(formats): reject empty ABC class name segments | ELIGIBLE-GENERAL | P6-performance | fix, input |  |
| 1715 | Cache repeated HDR10 overlay colours without scanning ahead | ELIGIBLE-SHADER | P6-performance | pixel |  |
| 1720 | Feature request: Option to disable analog trigger ramp (TriggerMode::Scripted) in minigames (e.g. gym) | ELIGIBLE-GENERAL | P6-performance | failed | enhancement |
| 1729 | Reuse smoothed overlay glyphs across panel redraws | ELIGIBLE-GENERAL | P6-performance | input |  |
| 1845 | Run isolated A/B scenarios with a shared controller script | MIXED | P6-performance | controller, failure, input, linux |  |
| 1851 | Feature Request: Photo Mode Local Saving Support | ELIGIBLE-GENERAL | P6-performance | error, save | enhancement |
| 1879 | More granular PC controls/bindings | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 1915 | Honor VehicleAutoCenter off during controller-only play | ELIGIBLE-GENERAL | P6-performance | controller |  |
| 1916 | Allow instant mouse triggers in paired minigames | ELIGIBLE-GENERAL | P6-performance |  |  |
| 1945 | Medal Compatibility Request | ELIGIBLE-GENERAL | P6-performance | stutters | enhancement |
| 1964 | please support ipad resuloation | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2016 | Fps limit | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2019 | Keyboard Button Mapping | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2028 | Keyboard steering snaps to full lock on short taps | ELIGIBLE-GENERAL | P6-performance | fixed |  |
| 2042 | Extended Keyboard Bindings for Vehicle Functions | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2045 | Lower mouse sensitivity through scopes | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2063 | Full FOV Slider implementation from Larp - not just 1st person | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2097 | 游戏内F10 功能菜单可以更新出一个中文的版本吗 | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2124 | Update fails in AmericaLauncher | ELIGIBLE-GENERAL | P6-performance | fails | bug,needs-logs |
| 2127 | gpu: count startup pipelines completed before the progress thread runs | MIXED | P6-performance | proton, startup |  |
| 2132 | I'm on the latest VODKA version. | ELIGIBLE-GENERAL | P6-performance |  |  |
| 2133 | On Windows, I reviewed PC Setup. | ELIGIBLE-GENERAL | P6-performance |  |  |
| 2165 | saving in missions | ELIGIBLE-GENERAL | P6-performance | save | enhancement |
| 2215 | host: avoid downgrading larp-relay/larp-land from HIGHEST to ABOVE_NORMAL in boost_mmcss_games | ELIGIBLE-GENERAL | P6-performance | fails, startup |  |
| 2218 | NITRO NOT WORKING car | ELIGIBLE-GENERAL | P6-performance | fix | enhancement |
| 2247 | Test mesh root signatures on older Windows system serializers | ELIGIBLE-GENERAL | P6-performance | error, fails |  |
| 2257 | Disable controller vibrations when using keyboard. | ELIGIBLE-GENERAL | P6-performance | controller | enhancement |
| 2260 | Skip DirectStorage payload checksums for records beyond the cache cap | ELIGIBLE-GENERAL | P6-performance |  |  |
| 2270 | Custom Save Directory | ELIGIBLE-GENERAL | P6-performance | save | enhancement |
| 2303 | gameinput: mute controller feedback while keyboard or mouse is active | ELIGIBLE-GENERAL | P6-performance | controller, fixes, input |  |
| 2309 | [OPINION] Any AAA+ title | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2313 | keys not working while on tractor | ELIGIBLE-GENERAL | P6-performance | fix | enhancement |
| 2368 | Please lower danger for malicious activity, right now it is flagged as high risk potential. | ELIGIBLE-GENERAL | P6-performance | fixed | enhancement |
| 2488 | add gamescope support or command prefix please! | ELIGIBLE-GENERAL | P6-performance |  | enhancement |
| 2518 | Please remove VSH5 / promoted bindings | ELIGIBLE-GENERAL | P6-performance | stutters | enhancement |
| 2519 | Auto Hide mouse pointer | ELIGIBLE-GENERAL | P6-performance | controller, input | enhancement |
| 2545 | Walk keybind for M+KB players | ELIGIBLE-GENERAL | P6-performance |  | enhancement |

## Excluded items (skipped)

| # | Item | Category | Matched | Type |
|---|---|---|---|---|
| 204 | Add NVIDIA Linux/Proton support | EXCLUDED-LINUX | linux, proton | PR |
| 455 | Work around AMD shader compiler crashes with local compute replacements | EXCLUDED-AMD | amd, radeon, rx 7600 | PR |
| 527 | fix(amd): stop the RDNA 2 device removal on entering the world (LARP_NO_LIVE_QUADS, 1M view heap) | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, proton, radv, rdna, rx 6700 | PR |
| 623 | FSR 3.1 frame generation: fix the car smear, its doubled shadow and the screen-edge band (port larp #3968, #39 | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | PR |
| 964 | fix(amd): recover from amdxc64 faults during pipeline creation (#735) | EXCLUDED-AMD,EXCLUDED-XESS | amd, rdna, rx 6950, xess | PR |
| 1058 | fix(cardmem): keep VRAM headroom under Wine/Proton so the card does not fill up | EXCLUDED-LINUX | linux, proton | PR |
| 1100 | gpu: group user constants before views on multi-stage Radeon pipelines | EXCLUDED-AMD | amd, radeon, rx 7800 | PR |
| 1102 | gpu: opt in to FidelityFX DX12 swap-chain pacing for Radeon FSR 2x | EXCLUDED-AMD | amd, fsr, radeon, rx 7800 | PR |
| 1103 | feat(linux): add experimental Proton port | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, proton | PR |
| 1114 | gpu: add opt-in Radeon Anti-Lag 2 pacing before input polling | EXCLUDED-AMD,EXCLUDED-XESS | amd, anti-lag, fsr, radeon, rx 7800, xess | PR |
| 1115 | gpu: allow opt-in ordered tiled alias pools on native Radeon | EXCLUDED-AMD | amd, radeon, rx 7800 | PR |
| 1117 | gpu: preserve exact FSR Native AA dimensions and expose budgeted Series S presets | EXCLUDED-AMD | fsr, rx 7800 | PR |
| 1122 | gpu: add opt-in Radeon PARC working-set reporting and trimming | EXCLUDED-AMD | amd, radeon, rx 7800 | PR |
| 1128 | gpu: add opt-in rotation-only late reprojection on native Radeon | EXCLUDED-AMD | radeon, rx 7800 | PR |
| 1130 | Required Shader Replacements For AMD | Fixes Face Geometry And Water Reflections Issue | EXCLUDED-AMD | amd, rdna | PR |
| 1135 | gpu: add opt-in paired D3D12 PIX events for Radeon diagnostics | EXCLUDED-AMD | amd, fsr, radeon, rx 7800 | PR |
| 1149 | gpu: experiment with hit-distance-guided reflection outlier rejection on Radeon | EXCLUDED-AMD | amd, fsr, radeon, rx 9000 | PR |
| 1157 | shader: NaN/Inf-safe Fast-FP (0x19) on RX 6000/7000 and full Fast-FP on RDNA 4 | EXCLUDED-AMD | amd, rdna, rx 6000 | PR |
| 1162 | shader: fold repeated branch test behind not-found join on AMD (larp-amd #1026) | EXCLUDED-AMD | amd, radeon, rdna | PR |
| 1163 | gpu/shader: hold freed buffer slots in release builds and guard ResourceHeap t255 loads (larp-amd #209) | EXCLUDED-AMD | amd, radeon, rdna, rx 9070 | PR |
| 1193 | framewarp: support XeSS frame generation | EXCLUDED-XESS | xess | PR |
| 1221 | Added instructions for enabling NTSYNC support in Linux | EXCLUDED-LINUX | linux | PR |
| 1388 | docs(linux): RADV_DEBUG=bvh4 to try for RDNA 4 GPU loss with ray tracing | EXCLUDED-AMD,EXCLUDED-LINUX | amdgpu, linux, mesa, radeon, radv, rdna | PR |
| 1495 | Document an optional RADV facial-animation shader trial | EXCLUDED-AMD,EXCLUDED-LINUX | linux, radv | PR |
| 1499 | Use exact native FSR render dimensions on Series X | EXCLUDED-AMD | fsr | PR |
| 1556 | Pace FSR frames from the first Present call | EXCLUDED-AMD | fsr | PR |
| 1577 | Offer automatic mip bias and seed early FSR and XeSS samplers | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | PR |
| 1604 | FSR 3.1 frame generation fixes for the screen edges, the car and its shadow | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, radeon, rdna, rx 7900 | PR |
| 1629 | shader/gpu: fix RADV facial animation on wave64 (larp #183, #5459) | EXCLUDED-AMD,EXCLUDED-LINUX | proton, radv | PR |
| 1631 | gpu: native AMD FidelityFX FSR FG Swap Chain Proxy and HUD-less UI capture | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | PR |
| 1632 | shader: fix RX 9070 XT / RX 7000 0x887A0006 hangs (unsafe kills_go_on exclusions + AMD split_join) | EXCLUDED-AMD | amd, rdna, rx 9070 | PR |
| 1651 | feat(launcher): enable native Linux in-app auto-updates via vodka-linux-x86_64.tar.gz | EXCLUDED-LINUX | linux, wayland | PR |
| 1658 | Catch piped download-and-run lures in the anti-malware guard | EXCLUDED-LINUX | linux | PR |
| 1797 | shader(amd): fix RDNA 2 psychedelic/mosaic artifacts on translucent surfaces | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton, radeon, radv, rdna | PR |
| 1901 | Linux launcher: expose DLSS and Streamline runtime folders | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton | PR |
| 1912 | Linux launcher: offer a host input fallback for Bluetooth DualShock 4 pads | EXCLUDED-LINUX | linux, proton | PR |
| 1922 | Add a Bottles batch launcher to the Linux package | EXCLUDED-LINUX | linux, proton | PR |
| 1928 | shader: leave the tinted car glass at the kill on AMD hosts | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, radv, rdna, rx 6000 | PR |
| 1940 | Keep fixed-size FSR dispatch resource lists inline | EXCLUDED-AMD | fsr | PR |
| 1948 | amd: keep native live quads and car glass prepass on RDNA 2 under Wine/RADV | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, mesa, proton, radeon, radv | PR |
| 1981 | linux: skip /var/home/* in expose_paths for symlinked home | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, radeon | PR |
| 2035 | Port Radeon FSR and Anti-Lag features | EXCLUDED-AMD | amd, anti-lag, fsr, radeon | PR |
| 2043 | fix(gpu): don't freeze the game while FSR frame generation is set up | EXCLUDED-AMD | amd, fsr | PR |
| 2084 | gpu: unlock 2x-6x XeSS frame generation via Universal MFG-Unlocker | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, intel arc, radeon, rdna, rx 6750 | PR |
| 2089 | gpu: size pipeline workers by CPU cores, SMT and memory on RDNA 3 | EXCLUDED-AMD | amd, rdna | PR |
| 2101 | Linux launcher: add per-game Wayland, HDR, MangoHud and KDE options | EXCLUDED-LINUX | linux, proton, wayland | PR |
| 2108 | Add 2560×1080 to the shared resolution presets and Linux launcher | EXCLUDED-LINUX | linux | PR |
| 2110 | Verify the pinned XeLL DLL against its Windows hardware publisher | EXCLUDED-XESS | xess | PR |
| 2158 | fix(launcher): fix Linux AppImage Quick Play, hybrid NVIDIA detection, 8-bit exit truncation, and procfs ESRCH | EXCLUDED-LINUX | linux | PR |
| 2186 | linux: discover installed FSR runtimes for direct launches | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton | PR |
| 2192 | gpu: skip FSR context creation and dispatch on a removed device | EXCLUDED-AMD | fsr | PR |
| 2198 | shader: isolate AMD glass discard handling for windows and tinted car… | EXCLUDED-AMD | amd, rdna, rx 6000 | PR |
| 2204 | gpu: pace FSR frames from the first show instead of generation start | EXCLUDED-AMD | fsr | PR |
| 2214 | Reuse the FSR present queue and coalesce DirectStorage cache writer notifications | EXCLUDED-AMD | fsr | PR |
| 2274 | Avoid transient allocations in FSR frame generation and overlay cache hits | EXCLUDED-AMD | fsr | PR |
| 2294 | Preserve v0.7.3 shader cache hits across the optional AMD glass policy | EXCLUDED-AMD | amd | PR |
| 2322 | docs(linux): pass session options through the desktop launcher | EXCLUDED-LINUX | linux, proton | PR |
| 2353 | launcher(linux): detect the NVIDIA card beside an active integrated GPU | EXCLUDED-AMD,EXCLUDED-LINUX | amd, drm, fsr, linux, radeon | PR |
| 2375 | fix(gpu): stop the VRAM creep on Linux/RADV by retiring pooled command allocators | EXCLUDED-AMD,EXCLUDED-LINUX | amdgpu, fsr, linux, mesa, proton, radeon | PR |
| 2425 | Add DLSS (NGX) frame generation for Wine/Proton (no Streamline) | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, proton | PR |
| 2500 | Keep the NVIDIA sampler order under Wine/Proton | EXCLUDED-LINUX | proton | PR |
| 2533 | launcher: enable reqwest system-proxy feature for Windows/macOS updater (#2491) | EXCLUDED-LINUX | macos | PR |
| 2539 | gpu: pace FSR frame generation through AMD's replacement swap chain | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, linux, proton, rdna, rx 9070 | PR |
| 2573 | shader: keep a wave32 pixel program's lane number below 32 on 64-lane host waves (window glass bands on AMD) | EXCLUDED-AMD | amd, radv, rdna, rx 7800 | PR |
| 3 | Linux support | EXCLUDED-LINUX | linux | IS |
| 11 | The blue outline by the water. TEST ON: NVIDIA GeForce 3070 Ti (8Gb), RAM: 32 Gb DDR4, CPU: AMD Ryzen 7 5800X  | EXCLUDED-AMD | amd | IS |
| 106 | Red gun smoke at night / in interiors (VODKA 0.4.15) | EXCLUDED-AMD | amd | IS |
| 147 | Linux/Proton version? | EXCLUDED-LINUX | linux, proton, wayland | IS |
| 167 | No ray tracing GI and/or shadows during cutscenes inside vehicles/planes | EXCLUDED-XESS | xess | IS |
| 204 | Add NVIDIA Linux/Proton support | EXCLUDED-LINUX | linux, proton | IS |
| 211 | Delayed NPC LOD transitions and missing geometry during the opening Vice City cutscene | EXCLUDED-AMD | amd | IS |
| 230 | [Performance] Severe FPS degradation during extended gameplay (10-7 FPS → 2 FPS) | EXCLUDED-AMD | fsr | IS |
| 254 | When in a vehicle the shown shortcuts are wrong. | EXCLUDED-AMD | amd | IS |
| 255 | Game crashes approximately 3 seconds after the cutscene starts – AMD Radeon RX 9070 XT 16GB (Latest VODKA Vers | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 256 | Distant small-text textures blurry at DLSS/FSR Quality and below (fine at Native/Ultra Quality); mip bias stay | EXCLUDED-AMD | fsr | IS |
| 324 | Add Russian localization to the in-game overlay | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 351 | Weird shadows\black lines and performance drop after changing the upskaler | EXCLUDED-AMD | amd | IS |
| 403 | mip_bias: make LARP_MIP_BIAS=auto apply to the samplers the title keeps (#256) | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 455 | Work around AMD shader compiler crashes with local compute replacements | EXCLUDED-AMD | amd, radeon, rx 7600 | IS |
| 491 | performance drop | EXCLUDED-XESS | xess | IS |
| 525 | Process exited with code -2005270523. | EXCLUDED-LINUX | proton | IS |
| 527 | fix(amd): stop the RDNA 2 device removal on entering the world (LARP_NO_LIVE_QUADS, 1M view heap) | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, proton, radv, rdna, rx 6700 | IS |
| 535 | cpu usage randomly drop and fps drop huge amount | EXCLUDED-XESS | xess | IS |
| 621 | [v0.5.5] Ultrawide fit_cave compresses in-game laptop / console interfaces to one side | EXCLUDED-AMD | amd | IS |
| 623 | FSR 3.1 frame generation: fix the car smear, its doubled shadow and the screen-edge band (port larp #3968, #39 | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 661 | Unlimited frame-rate cap (and LARP_FRAME_RATE above 60) | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 665 | Play ended with exit code 1 (0x00000001) | EXCLUDED-AMD | radeon | IS |
| 669 | perf(gpu): skip expired GPU ranges when coalescing heap uploads | EXCLUDED-LINUX | macos | IS |
| 670 | perf(streaming): batch mip eviction accounting by frame and submission | EXCLUDED-LINUX | macos | IS |
| 693 | perf(rt): test scratch reuse and report geometry pairing eligibility | EXCLUDED-LINUX | proton | IS |
| 734 | Series X 3840x2160: city fps falls, then 0x8007000E / int3 +0x4da6315; 2560x1440 output is black | EXCLUDED-AMD | amd | IS |
| 735 | RDNA 2 (RX 6950 XT): 0xC0000005 in amdxc64.dll during pipeline compilation (Prepare Shaders + world entry) | EXCLUDED-AMD | amd, radeon, rdna, rx 6950 | IS |
| 775 | Ghosting / smearing at Ultra Quality (0.77) and Native-DLAA (1.0) only; FSR 3.1 is clean at the same scales; p | EXCLUDED-AMD | fsr | IS |
| 850 | Pressing anykey or mouse button makes onscreen keyboard keys revert to gamepad buttons | EXCLUDED-AMD | rx 3080 | IS |
| 873 | AMD 6900XT | EXCLUDED-AMD | amd | IS |
| 877 | Vodka support linux. | EXCLUDED-LINUX | linux | IS |
| 878 | [0.6.2-0.6.3]AMD 9070XT host GPU device removed ... | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 887 | AMD RX7600 - CRASH SHADER PREPARATION | EXCLUDED-AMD | amd, rx7600 | IS |
| 913 | Add optional GTA V PC flight keys (PcFlight) | EXCLUDED-AMD | amd | IS |
| 928 | no textures | EXCLUDED-AMD | fsr | IS |
| 938 | VODKA: sm86 XeSS frame generation cannot be enabled — FG stays on the built-in Streamline / DLSS-G path | EXCLUDED-XESS | xess | IS |
| 958 | A AMD merece um fork como este! | EXCLUDED-AMD | amd | IS |
| 964 | fix(amd): recover from amdxc64 faults during pipeline creation (#735) | EXCLUDED-AMD,EXCLUDED-XESS | amd, rdna, rx 6950, xess | IS |
| 969 | Daylight flashes in horizontal tiles with F10 shadow overrides on Series X (RTX 5090, Proton) | EXCLUDED-LINUX | proton | IS |
| 990 | Excessive Glare and Overly Bright Light Sources | EXCLUDED-XESS | xess | IS |
| 994 | Colorful lines on certain surfaces | EXCLUDED-XESS | xess | IS |
| 1011 | XeSS FG: XeLL never delays the game tick, so the wait moves to the GPU and input feels laggy | EXCLUDED-XESS | xess | IS |
| 1018 | Trigger rumble felt on LarpCity v1.3.1 but not on VODKA v0.6.3 (same pad, same XInput path, same hook state) | EXCLUDED-AMD | amd, fsr | IS |
| 1024 | [v0.6.3] Vehicle collisions followed by GPU relay timeout and NVIDIA Xid 109 under Proton | EXCLUDED-LINUX | proton, wayland | IS |
| 1050 | [Linux/Proton] NVIDIA 620.85.02: device removed 3 s–3 min into gameplay, 580.196.07 stable 65+ min (A/B) | EXCLUDED-LINUX | linux, proton, wayland | IS |
| 1056 | [Linux/Proton] Deterministic Xid 109 + Xid 31 in compute lists at world entry (RTX 3080, 615.78.08); per-loop  | EXCLUDED-LINUX | linux, proton, wayland | IS |
| 1058 | fix(cardmem): keep VRAM headroom under Wine/Proton so the card does not fill up | EXCLUDED-LINUX | linux, proton | IS |
| 1063 | GPU hang / device removal on Linux (Proton) – RTX 3060 – "copies of positions" RT pass fails to compile (E5005 | EXCLUDED-LINUX | linux, proton | IS |
| 1070 | Frame generation (DLSS and FSR) crashes on RTX 3080 Laptop; stable with FG off | EXCLUDED-AMD | amd, fsr | IS |
| 1082 | feat(dualsense): LARP_DS_RUMBLE=v2|off and LARP_DS_TRIGGER_RUMBLE=off | EXCLUDED-LINUX | linux | IS |
| 1099 | gpu: honor the secondary console sampler LOD bias | EXCLUDED-AMD | rx 7800 | IS |
| 1100 | gpu: group user constants before views on multi-stage Radeon pipelines | EXCLUDED-AMD | amd, radeon, rx 7800 | IS |
| 1102 | gpu: opt in to FidelityFX DX12 swap-chain pacing for Radeon FSR 2x | EXCLUDED-AMD | amd, fsr, radeon, rx 7800 | IS |
| 1103 | feat(linux): add experimental Proton port | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, proton | IS |
| 1107 | [Linux][Radeon RX 6700 XT] Broken mouths in cutscenes + title crash after 22m26s (exit code 3) - v0.7.0 | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 1114 | gpu: add opt-in Radeon Anti-Lag 2 pacing before input polling | EXCLUDED-AMD,EXCLUDED-XESS | amd, anti-lag, fsr, radeon, rx 7800, xess | IS |
| 1115 | gpu: allow opt-in ordered tiled alias pools on native Radeon | EXCLUDED-AMD | amd, radeon, rx 7800 | IS |
| 1117 | gpu: preserve exact FSR Native AA dimensions and expose budgeted Series S presets | EXCLUDED-AMD | fsr, rx 7800 | IS |
| 1119 | gpu: avoid locking on repeated copy fence checks for tile mappings | EXCLUDED-AMD | radeon, rx 7800 | IS |
| 1122 | gpu: add opt-in Radeon PARC working-set reporting and trimming | EXCLUDED-AMD | amd, radeon, rx 7800 | IS |
| 1128 | gpu: add opt-in rotation-only late reprojection on native Radeon | EXCLUDED-AMD | radeon, rx 7800 | IS |
| 1129 | No shadows or reflections rendering for RX 6800 | EXCLUDED-AMD | fsr, rx 6800 | IS |
| 1130 | Required Shader Replacements For AMD | Fixes Face Geometry And Water Reflections Issue | EXCLUDED-AMD | amd, rdna | IS |
| 1135 | gpu: add opt-in paired D3D12 PIX events for Radeon diagnostics | EXCLUDED-AMD | amd, fsr, radeon, rx 7800 | IS |
| 1139 | No shadows or reflections rendering for RX 6800 XT | EXCLUDED-AMD,EXCLUDED-XESS | rx 6800, xess | IS |
| 1142 | Compiling pipelines stuck at 3 pipelines from the end | EXCLUDED-AMD | amd, fsr | IS |
| 1144 | [v0.7.0] RX 6750 XT (RDNA 2): no crash, but FSR frame generation stutters badly and Series S clamps FSR Native | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 6750 | IS |
| 1146 | larp-gpu: smaller whole buffers where reserved ones are off (LARP_WINE_NO_SPARSE) | EXCLUDED-LINUX | linux, proton | IS |
| 1149 | gpu: experiment with hit-distance-guided reflection outlier rejection on Radeon | EXCLUDED-AMD | amd, fsr, radeon, rx 9000 | IS |
| 1155 | Textures struggle to load on high speeds with a car (Radeon) | EXCLUDED-AMD | fsr, radeon, rx 9070 | IS |
| 1157 | shader: NaN/Inf-safe Fast-FP (0x19) on RX 6000/7000 and full Fast-FP on RDNA 4 | EXCLUDED-AMD | amd, rdna, rx 6000 | IS |
| 1162 | shader: fold repeated branch test behind not-found join on AMD (larp-amd #1026) | EXCLUDED-AMD | amd, radeon, rdna | IS |
| 1163 | gpu/shader: hold freed buffer slots in release builds and guard ResourceHeap t255 loads (larp-amd #209) | EXCLUDED-AMD | amd, radeon, rdna, rx 9070 | IS |
| 1168 | AMD 9060XT Crash | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 1177 | Sun / lightning problem (Radeon) | EXCLUDED-AMD | fsr, radeon | IS |
| 1178 | smoke and shadow problems | EXCLUDED-XESS | xess | IS |
| 1182 | [AMD RDNA3] Shadow artifacts on RX 7900 XTX (v0.7.0 experimental Radeon): geometric water shadows, sun/asphalt | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 7900, xess | IS |
| 1185 | Crash on cinematic audio init (XMA/Opus decoder) with DLSS SR + MFG Unlocker on Linux/Proton | EXCLUDED-LINUX | linux, proton | IS |
| 1190 | World is Invisible [RX 5070 XT] | EXCLUDED-AMD | amd, radeon, rx 5070 | IS |
| 1191 | [AMD RDNA 4] FSR Frame Generation causes stuttering and tearing despite higher FPS | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 1193 | framewarp: support XeSS frame generation | EXCLUDED-XESS | xess | IS |
| 1196 | [AMD RDNA2] RX 6600M 8 GB: 1080p FSR Quality, frame generation off — ~21 fps median, card memory over the Wind | EXCLUDED-AMD | amd, fsr, radeon, rdna | IS |
| 1198 | [v0.7.0 / RX 9060 XT] Instant 0x80000003 assertion at startup (+0x19f4f58), Series X and S, FG on and off, ult | EXCLUDED-AMD | amd, fsr, radeon, rx 9060 | IS |
| 1203 | [Linux/Proton] v0.7.0: NVRM intermapRegisterDmaMapping burst at world entry on RTX 4060 8 GB (620.85.02); #746 | EXCLUDED-LINUX | linux, proton, wayland | IS |
| 1204 | [v0.6.3/v0.7.0] 0xC0000005 at image+0x5247a5d (read 0x18) after store licence checks when loading from menu | EXCLUDED-LINUX | proton | IS |
| 1210 | perf(gpu): disable EcoQoS throttling on lander/relay and add LARP_LATE_MOST override | EXCLUDED-AMD | amd | IS |
| 1211 | Game stops responding to controls after changing frame rate to 60 | EXCLUDED-AMD | amd, fsr | IS |
| 1212 | [0.7.0][Linux/Proton] GPU hang (Xid 109 CTX SWITCH TIMEOUT) ~1 s after world entry, all pipelines prepared | EXCLUDED-LINUX | linux, proton | IS |
| 1214 | AMD build, bugged shadows and water reflections | EXCLUDED-AMD | amd, radeon, rx 7600 | IS |
| 1221 | Added instructions for enabling NTSYNC support in Linux | EXCLUDED-LINUX | linux | IS |
| 1232 | erro 0xC0000005 após em 10 segundos de aberto | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 1239 | [Bug]: Severe stutter at airport on RTX 3060 Ti 8GB (v0.7.0, Series S, XeSS FG) | EXCLUDED-XESS | xess | IS |
| 1252 | perf(loader): patch monitorx/mwaitx and insertq in place on hosts without them | EXCLUDED-AMD | amd | IS |
| 1253 | v0.7.0 crashes seconds after world load on 4 GB RTX 3050 Laptop (Linux / Proton) | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton, radeon, wayland | IS |
| 1257 | v0.7.0 experimental Crash (0xC0000005 in AMD shader compiler): Update your AMD Radeon driver, try Series S, an | EXCLUDED-AMD | amd, radeon, rx 7800 | IS |
| 1258 | My tree and book become white | EXCLUDED-AMD | fsr | IS |
| 1268 | blue and rainbow lines around water | EXCLUDED-XESS | xess | IS |
| 1286 | Frame generation: keep the HUD and layer panels out of interpolation ("HUD apart") | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 1293 | Can't seem to get DLSS or FSR working [Cachyos, GE-PROTON 11-18, vkd3d-1.1-5800-g91320c7] | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton | IS |
| 1296 | perf(gpu): raise the title's mip job limits by the frames it misses | EXCLUDED-AMD | rx 9070 | IS |
| 1297 | Texture bug on AMD GPU. | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, rx 6600, xess | IS |
| 1300 | Severe FPS drop (4-8 FPS) and streamed pool saturation in gameplay on RX 6600 | EXCLUDED-AMD | amd, fsr, radeon, rx 6600 | IS |
| 1303 | Everything looks over saturated and strange | EXCLUDED-AMD | amd | IS |
| 1304 | v0.7.0: Dynamic `active pad sources` remapping flip-flops controls mid-gameplay & duplicates prompts (request  | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton | IS |
| 1307 | Linux path on Navi 14 (RX 5500M): D3D12 device created, title crashes immediately (Breakpad minidump) | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, mesa, proton, radeon, radv | IS |
| 1316 | Version 0.7.0 – AMD Radeon 6650XT: in-game lighting is abnormal, with black patches/blocks. | EXCLUDED-AMD | amd, fsr, radeon | IS |
| 1318 | request for adding mfg support using optiscaler | EXCLUDED-AMD | amd, radeon, rx 9060 | IS |
| 1319 | AMD + Linux -- Crashing on VRAM Full | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, fsr, linux, rx 7600, wayland | IS |
| 1340 | Please make vodka run in bottles for linux | EXCLUDED-LINUX | linux | IS |
| 1342 | Square Block sunlight issue | EXCLUDED-AMD | fsr, rx 6800 | IS |
| 1349 | All log lines are marked as "ERR" | EXCLUDED-AMD | fsr | IS |
| 1355 | Black Textures + Dark shadows + Glitchty Textures | EXCLUDED-XESS | xess | IS |
| 1362 | Still crash on Intel Arc B-series GPU | EXCLUDED-LINUX,EXCLUDED-XESS | arc b5, b580, intel arc, proton, xess | IS |
| 1364 | Add macOS support to VODKA | EXCLUDED-LINUX | linux, macos | IS |
| 1368 | VODKA 0.7.0 — Broken foliage shadows and missing object shadows | EXCLUDED-AMD | amd | IS |
| 1384 | [Bug] Screen jitter and erratic DualSense rumble when opening phone while driving (v0.7.0) | EXCLUDED-AMD | amd | IS |
| 1388 | docs(linux): RADV_DEBUG=bvh4 to try for RDNA 4 GPU loss with ray tracing | EXCLUDED-AMD,EXCLUDED-LINUX | amdgpu, linux, mesa, radeon, radv, rdna | IS |
| 1390 | Severe FSR visual artifacts (light overexposure, pixelated glow, screen flicker) + permanent character mouth a | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 1407 | Run ray-traced programs without inline ray queries on GPUs below tier 1.1 | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton, radeon, rdna | IS |
| 1411 | [v0.7.0][RX 7600] Multi-second gameplay freezes with an empty pipeline queue | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 7600, xess | IS |
| 1415 | [AMD RDNA 4 / 6C12T] Slow texture streaming at high driving speed, 50-60ms prep_ms spikes, and missing 16x ani | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 9060, xess | IS |
| 1416 | Clarify CPU submission time, base frame rate and async compute logs | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux | IS |
| 1420 | [Linux/Proton] Title crash (0xC0000005) in the Island Dreams dive, always via +0x257035e → +0x221c29c (v0.7.0  | EXCLUDED-LINUX | linux, proton | IS |
| 1422 | Texture shimmer and blocky mip patches at 1440p on RDNA 2 (RX 6700 XT) - Series X, FSR Quality | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 6700 | IS |
| 1427 | [AMD / RDNA 3.5] Severe performance bottleneck (3–7 FPS) on Radeon 890M (ASUS ROG Xbox Ally X) in VODKA v0.7.0 | EXCLUDED-AMD | amd, fsr, radeon, rdna | IS |
| 1429 | RX 6600 8 GB (RDNA2): card memory over the Windows budget in 108/132 summaries, water keeps no reflections and | EXCLUDED-AMD | amd, fsr, radeon, rx 6600 | IS |
| 1430 | AMD RX 5700 XT (RDNA 1) — Missing textures and unsupported mesh shader pipelines | EXCLUDED-AMD | amd, radeon, rdna, rx 5700 | IS |
| 1447 | AMD | Lighting from sun is incorrect (squared edges, no lightning applied to characters and world) | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr4, radeon, xess | IS |
| 1448 | Falha na placa AMD RX9060xt 8vram | EXCLUDED-AMD | amd, fsr | IS |
| 1450 | [Linux, AMDGPU] Window/glass reflections break at certain angles | EXCLUDED-AMD,EXCLUDED-LINUX | amdgpu, fsr, linux, mesa, rx 6800 | IS |
| 1455 | RX 580 support? | EXCLUDED-AMD | rx 580 | IS |
| 1459 | vodka crashes on Linux (CachyOS) | EXCLUDED-LINUX | linux | IS |
| 1472 | AMD RX 9070 XT – Crash during first in-game cutscene (0x887A0005) | EXCLUDED-AMD | amd, radeon, rx 9070 | IS |
| 1481 | [RDNA 2 / RX 6800 XT] Missing textures in Chapter 1 and ~20 FPS native cap on Series X profile (v0.7.0) | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 6800 | IS |
| 1483 | Shadows look wrong | EXCLUDED-AMD | amd, fsr | IS |
| 1495 | Document an optional RADV facial-animation shader trial | EXCLUDED-AMD,EXCLUDED-LINUX | linux, radv | IS |
| 1499 | Use exact native FSR render dimensions on Series X | EXCLUDED-AMD | fsr | IS |
| 1509 | [AMD RDNA2] RX 6600M 8 GB: Series X profile at native 1080p — ~3.5 fps, then GPU device removed (0x887A0006) a | EXCLUDED-AMD | amd, fsr, radeon, rdna | IS |
| 1518 | Offer 2560×1080 without advertising unsupported Series S native mode | EXCLUDED-LINUX | linux | IS |
| 1527 | Pause frame generation and hide inactive options under TAAU | EXCLUDED-AMD | fsr | IS |
| 1543 | [Controls] Can't punch while grappling an NPC on keyboard (works in CNF Community) | EXCLUDED-AMD | amd | IS |
| 1550 | [Graphics][Radeon] Outdoor lighting looks overcast and shows rectangular bright patches | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 6750, xess | IS |
| 1551 | shimmer at the side of front car glass | EXCLUDED-AMD | fsr | IS |
| 1552 | Game cannot run | EXCLUDED-AMD | amd, rx 9070 | IS |
| 1556 | Pace FSR frames from the first Present call | EXCLUDED-AMD | fsr | IS |
| 1565 | V0.8.0 | EXCLUDED-XESS | xess | IS |
| 1568 | [AMD RDNA3] RX 7900 XTX: device hung (0x887A0006) on the first world frame, every launch; DRED stops on a barr | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 7900, xess | IS |
| 1577 | Offer automatic mip bias and seed early FSR and XeSS samplers | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 1578 | Preserve secondary LOD bias and offer minimum anisotropic filtering | EXCLUDED-AMD | rx 6700 | IS |
| 1585 | Image and performance issues on AMD | EXCLUDED-AMD | amd, fsr, rx 6600 | IS |
| 1599 | Image and performance issues on AMD | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 1604 | FSR 3.1 frame generation fixes for the screen edges, the car and its shadow | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, radeon, rdna, rx 7900 | IS |
| 1605 | RX 9070 XT – Reproducible startup crash (0x80000003) after successful first session | EXCLUDED-AMD | amd, fsr, radeon, rx 9070 | IS |
| 1615 | Use the spare lines before loose windows for RGB32 buffer views | EXCLUDED-AMD | radeon | IS |
| 1622 | AMD/RX9060XT(8GB) |error code **0x887A0005** | EXCLUDED-AMD | amd, fsr | IS |
| 1625 | Reject non-finite dispatch planes and field of view before frame generation | EXCLUDED-AMD | fsr | IS |
| 1629 | shader/gpu: fix RADV facial animation on wave64 (larp #183, #5459) | EXCLUDED-AMD,EXCLUDED-LINUX | proton, radv | IS |
| 1631 | gpu: native AMD FidelityFX FSR FG Swap Chain Proxy and HUD-less UI capture | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 1632 | shader: fix RX 9070 XT / RX 7000 0x887A0006 hangs (unsafe kills_go_on exclusions + AMD split_join) | EXCLUDED-AMD | amd, rdna, rx 9070 | IS |
| 1633 | gpu: enable even frame pacing by default (LARP_EVEN_PACING) | EXCLUDED-AMD | rdna | IS |
| 1636 | hle: default AimVignette off and support LARP_NO_AIM_VIGNETTE | EXCLUDED-AMD | rdna | IS |
| 1637 | [RX 9070 XT] Physical crackling from PC case stops immediately when GTA VI is paused | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 1639 | Chapter 1 Last Mission QTE Keyboard bug | EXCLUDED-AMD | amd, radeon | IS |
| 1644 | perf(gpu): preserve DCC/HTILE on SRV layouts (opt-in) and drop replaced ownedslab heaps off-lock | EXCLUDED-AMD | amd, rdna | IS |
| 1645 | perf(gpu,hle): auto-enable GPU_UPLOAD direct fed heap, add task-graph join wakeup & adaptive wait polling | EXCLUDED-AMD | rdna | IS |
| 1646 | feat(display): add live FreeSync and G-SYNC pacing to Graphics and F10 | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 1647 | perf(hle,gpu): DirectStorage adaptive staging & worker cap, sharded texevent pool & 60s arena retention | EXCLUDED-AMD | rdna | IS |
| 1651 | feat(launcher): enable native Linux in-app auto-updates via vodka-linux-x86_64.tar.gz | EXCLUDED-LINUX | linux, wayland | IS |
| 1653 | [Radeon / v0.7.0] FPS recovers after sleeping until daylight and drops again after sleeping until night | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 6750, xess | IS |
| 1655 | Feedback to Experimental AMD Radeon Support | EXCLUDED-AMD | amd, fsr, radeon | IS |
| 1658 | Catch piped download-and-run lures in the anti-malware guard | EXCLUDED-LINUX | linux | IS |
| 1662 | Vodka" Test Report (AMD) Graphic Quality and Performance Stability | EXCLUDED-AMD,EXCLUDED-XESS | amd, radeon, xess | IS |
| 1664 | [Linux][Radeon RX 6600 / RDNA 2] Crash after ~11 s: null deref in d3d12core.dll — host view heap (1,000,000) i | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 1665 | RX 6800 Artefacts | EXCLUDED-AMD | fsr, rx 6800 | IS |
| 1668 | Visuals problem on linux | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, mesa, proton | IS |
| 1679 | [Report] v0.7.0 on Linux + Radeon RX 9070 XT (RADV): playable at 30 fps, but card memory grows past --card-bud | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, mesa, proton, radeon | IS |
| 1683 | perf(list): run the title's recording threads at its job threads' level | EXCLUDED-AMD | rx 7900 | IS |
| 1684 | FPS DROP AFTER ABOUT 30 min of playing | EXCLUDED-AMD,EXCLUDED-XESS | fsr, rx 6600, xess | IS |
| 1695 | [0.7.0][Linux/Proton] GPU hang (Xid 109 CTX SWITCH TIMEOUT) ~1 s after world entry, all pipelines prepared | EXCLUDED-LINUX | linux, proton | IS |
| 1698 | [v0.7.0] Distorted protagonist faces on Radeon under Proton (RX 9070, RADV) | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, mesa, proton, radeon | IS |
| 1704 | [v0.7.0] Constant ~100 ms frame stalls (2/s), p99 36->101 ms with all layer timers ~6 ms and gpu_wait_ms=0 | EXCLUDED-AMD | amd | IS |
| 1721 | Somehow super low fps | EXCLUDED-AMD | fsr, rx 7800 | IS |
| 1731 | [v0.7.0][Windows] Stack overflow / 0xC0000005 after selecting Play in the title menu, even with FG off | EXCLUDED-AMD | amd | IS |
| 1735 | Graphical issues | EXCLUDED-AMD | fsr, rx 6650 | IS |
| 1752 | [AMD RDNA 4] GPU page fault (0x887A0006) after ~75 min, while card memory is at budget and the layer moves mem | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 9070, xess | IS |
| 1759 | macOS / CrossOver (D3DMetal): run hangs ~4 s after start, before first present — title-main blocked, all threa | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, macos, xess | IS |
| 1760 | [v0.7.0][Linux/RADV][RX 9070 XT] 3-8 s gameplay freezes: VRAM use passes --card-budget, then amdgpu evicts ~4- | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 1766 | High CPU usage and freezing | EXCLUDED-AMD | amd, fsr4, rx 9060 | IS |
| 1775 | Lighting Graphical Glitch RDNA 2 | EXCLUDED-AMD | fsr, rdna | IS |
| 1784 | Textures low Quality when driving | EXCLUDED-AMD | fsr | IS |
| 1787 | Crash while running away from cops - Log - RX 9070 XT | EXCLUDED-AMD | fsr, rx 9070 | IS |
| 1788 | Linux shimmers and jaw problems. | EXCLUDED-LINUX | linux | IS |
| 1796 | RDNA 2 (RX 6700 XT / Linux RADV): psychedelic/glowing checkerboard mosaic on translucent surfaces | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, mesa, proton, radeon, radv | IS |
| 1797 | shader(amd): fix RDNA 2 psychedelic/mosaic artifacts on translucent surfaces | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton, radeon, radv, rdna | IS |
| 1800 | [v0.7.0][AMD] World runs at 2x speed when frame_rate is raised above the title's 30 — the game clock follows a | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 9070, xess | IS |
| 1802 | [Linux/Proton] Opening cutscene almost completely black on RTX 5080, in-game brightness already at max (v0.7.0 | EXCLUDED-LINUX | linux, proton, wayland | IS |
| 1808 | BLACK SCREEN | EXCLUDED-AMD | fsr | IS |
| 1810 | Host access violation 0xc0000005 at vodka.exe+0xbaefed (bad pointer read) during gameplay under Linux/Proton,  | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton | IS |
| 1811 | RX 6900 XT: blocky black shadow/terrain artifacts | EXCLUDED-AMD | amd, fsr, radeon, rx 6900 | IS |
| 1814 | [0.7.0][Linux/Proton] GPU hang (Xid 109) 47 min in, after a gas-cylinder explosion in the hospital mission; RT | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton | IS |
| 1825 | Linux: no game output at all from linux/run.sh under Proton Experimental | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 1832 | [Radeon RX 7600] Random GPU hang (0x887A0006 / TDR) after 20–40 min — DRED: stuck in mesh-shader ExecuteIndire | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 7600 | IS |
| 1840 | [Linux/Proton] v0.7.0 on RTX 4090: in-world hitches up to 767 ms waiting on pipelines (pso_wait_ms) after the  | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton, wayland | IS |
| 1842 | Acknowledge interactive capture requests with the target frame number | EXCLUDED-LINUX | linux | IS |
| 1843 | Track frame times and GPU waits in a bounded session timeline | EXCLUDED-LINUX | linux | IS |
| 1844 | Include pass labels and cross-queue fence context in DRED reports | EXCLUDED-LINUX | linux | IS |
| 1848 | Export an offline HTML and JSON timeline for diagnostic sessions | EXCLUDED-LINUX | linux | IS |
| 1853 | amd rx 6900 xt crash | EXCLUDED-AMD | amd, rx 6900 | IS |
| 1854 | hooks: add opt-in ped mip-cap protection and world mip hysteresis (LARP_MIP_CAP_MODE) | EXCLUDED-LINUX | linux, proton | IS |
| 1861 | [Linux/NVIDIA] Random GPU hang | EXCLUDED-LINUX | linux | IS |
| 1866 | [Linux/NVIDIA] Consistent crash-on-startup, right after the game window opens | EXCLUDED-LINUX | linux, proton | IS |
| 1881 | gpu: read the hair colour tables' copy at recording (hair flashes grey at 30 fps) | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux | IS |
| 1883 | Amd driver crash | EXCLUDED-AMD,EXCLUDED-XESS | amd, xess | IS |
| 1885 | STRONG FPS DROPS AFTER ABOUT 15 MINUTES OF PLAYTIME | EXCLUDED-AMD,EXCLUDED-XESS | fsr, rx 6600, xess | IS |
| 1889 | [Linux/Proton, NVIDIA] Crash: Hang then watchdog kill at +0x2215c35 after 15–30 min: title worker spins on an  | EXCLUDED-LINUX | linux, proton | IS |
| 1895 | Add ANR frame generation as a fourth frame generator | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 1901 | Linux launcher: expose DLSS and Streamline runtime folders | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton | IS |
| 1904 | DualShock 4 over Bluetooth under Proton is taken for a wired pad (bluetooth=false), so rumble does nothing | EXCLUDED-LINUX | linux, proton | IS |
| 1905 | [v0.7.1] Severe GPU frametime regression on 8 GB RDNA 2 (RX 6600M): `on the GPU` jumps from 0–1.5 ms to 15–38  | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 6000, xess | IS |
| 1911 | Visual Bugs and artifacts (FULL AMD) | EXCLUDED-AMD | amd | IS |
| 1912 | Linux launcher: offer a host input fallback for Bluetooth DualShock 4 pads | EXCLUDED-LINUX | linux, proton | IS |
| 1922 | Add a Bottles batch launcher to the Linux package | EXCLUDED-LINUX | linux, proton | IS |
| 1926 | [AMD RDNA 4] RX 9070 XT: tinted car glass/sunroof mosaic from LARP_KILLS_GO_ON in pixel program c5d4ff74b695d1 | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 1928 | shader: leave the tinted car glass at the kill on AMD hosts | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, radv, rdna, rx 6000 | IS |
| 1935 | RDNA 2/3 Frame Generation Still Not Working As vodka-rdna | EXCLUDED-AMD | fsr, rdna, rx 6600 | IS |
| 1938 | Windows in all cars are tinted black instead of transparent | EXCLUDED-AMD | fsr | IS |
| 1940 | Keep fixed-size FSR dispatch resource lists inline | EXCLUDED-AMD | fsr | IS |
| 1948 | amd: keep native live quads and car glass prepass on RDNA 2 under Wine/RADV | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, mesa, proton, radeon, radv | IS |
| 1949 | Cannot add proton ENV on new linux launcher: Launch options wanted, Code given. | EXCLUDED-LINUX | linux, proton | IS |
| 1953 | Reuse grouped GPU copy-back ranges when only one flight writes | EXCLUDED-AMD | fsr | IS |
| 1955 | [Intel Arc] Device removed (0x887A0005 / 0x887A0006) while creating mesh shader pipelines - v0.7.0, B580, driv | EXCLUDED-AMD,EXCLUDED-XESS | arc b5, b580, fsr, intel arc | IS |
| 1957 | Rainbow/glitter rendering artifacts on AMD RX 6700 XT (RDNA 2) under Linux | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, mesa, proton, radeon, rdna | IS |
| 1958 | Broken Textures, Specifically some shadowy areas on AMD Card | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 1975 | Wrap wave32 graphics lane IDs on wider host waves | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, proton, radv, rx 7900 | IS |
| 1977 | Test guarded GPU writes across hot block expiry on Wine | EXCLUDED-LINUX | proton | IS |
| 1979 | [AMD RDNA 4] Device removed (0x887A0006): DRED page fault in recently freed placed buffer heap "CardTilesFixed | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, proton, radeon, radv | IS |
| 1980 | Preserve retained pages during XMem remapping under Wine | EXCLUDED-LINUX | linux, proton | IS |
| 1981 | linux: skip /var/home/* in expose_paths for symlinked home | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, radeon | IS |
| 1986 | Measure repeated packed-index decoding during ray tracing updates | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, proton, radv, rx 7900 | IS |
| 1988 | After 1,5h play, game drops from 30 to 10fps w/o fg | EXCLUDED-AMD,EXCLUDED-XESS | amd, xess | IS |
| 1990 | Crash on intel arc b580 12gb log down below | EXCLUDED-XESS | arc b5, b580, intel arc | IS |
| 1993 | Report frame generation waits separately on long frames | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, proton, radv, rx 7900 | IS |
| 1997 | 启动即崩：unimplemented import XboxBvhBuilder.dll!??0XboxBvhBuilder(ID3D12Device11) — 0xC0000409（v0.7.0, series-s） | EXCLUDED-AMD | amd | IS |
| 1998 | 启动即崩：unimplemented import XboxBvhBuilder.dll!??0XboxBvhBuilder(ID3D12Device11) — 0xC0000409（v0.7.0, series-s） | EXCLUDED-AMD | amd | IS |
| 2000 | Белые текстуры ГТА 6 | EXCLUDED-AMD | fsr | IS |
| 2005 | 进不到游戏 | EXCLUDED-AMD | amd, fsr | IS |
| 2010 | get-runtimes.ps1: XeSS always fails verification — libxell.dll is signed by Microsoft (WHCP), not Intel | EXCLUDED-XESS | xess | IS |
| 2020 | Linux report: RX 9070 XT / SteamOS 3.9.8 — works, ~50% faster than LarpCity v1.3.1. | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, mesa, proton, radeon, radv | IS |
| 2025 | [AMD RDNA4] RX 9070 GRE 12 GB: 1% low hitches on foot, wrong vehicle glass reflections at 1080p, driving stutt | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 2030 | [v0.7.1][AMD RDNA 4 / RX 9070 XT] Device removed (0x887A0006) 1.5-5 min after world entry - DRED: page fault o | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 9070, xess | IS |
| 2031 | RX 9070 XT: DXGI_ERROR_DEVICE_HUNG (0x887A0006) after variable gameplay time | EXCLUDED-AMD | amd, fsr, radeon, rx 9070 | IS |
| 2035 | Port Radeon FSR and Anti-Lag features | EXCLUDED-AMD | amd, anti-lag, fsr, radeon | IS |
| 2037 | Reduce CPU time spent reading XMA frames | EXCLUDED-LINUX | macos | IS |
| 2038 | [Linux][v0.7.1] Crash 0x80000003 during gameplay – RTX 3070 Laptop | EXCLUDED-LINUX | linux, proton | IS |
| 2040 | Measure packed index decoding on ray tracing refits | EXCLUDED-AMD,EXCLUDED-LINUX | amd, macos, proton | IS |
| 2043 | fix(gpu): don't freeze the game while FSR frame generation is set up | EXCLUDED-AMD | amd, fsr | IS |
| 2044 | Reuse idle DirectStorage read buffers during decompression | EXCLUDED-LINUX | macos | IS |
| 2047 | [v0.7.1][Linux/Proton] GPU hang (Xid 109 CTX SWITCH TIMEOUT) ~15 min into gameplay while lazily building pipel | EXCLUDED-LINUX | linux, proton | IS |
| 2049 | Linux/Radeon: 20 s "no frame begun" stalls with 0 lists queued end in watchdog crash at +0x23cf683; workspace  | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, mesa, proton, radeon | IS |
| 2054 | Greenish textures when launching the game in Rx 9070 XT | EXCLUDED-AMD | amd, fsr, rx 9070 | IS |
| 2058 | Black patches on terrain (dirt/rock/forest floor) on RX 6800 with 0.7.1; not present on 0.7.0 with the PR #120 | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, rdna, rx 6800, xess | IS |
| 2059 | [Linux/AMD] v0.7.1 perf report - RX 9060 XT 16GB under Proton: 45-60 fps (Series X + RT, no FG), VRAM at budge | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, mesa, proton, radeon | IS |
| 2065 | [LINUX] [PIPELINE] Inconsistency on pipeline cache with VISE | EXCLUDED-LINUX | linux | IS |
| 2069 | Reduce CPU time spent copying volume textures | EXCLUDED-LINUX | macos | IS |
| 2070 | Game Crush at the initial run after setting. ARC B580 GPU | EXCLUDED-XESS | arc b5, b580, xess | IS |
| 2073 | Radeon RX 6000 (RDNA 2): ~2x GPU frame time regression in v0.7.1 vs. 18918459 | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 6000 | IS |
| 2077 | [0.7.1][RX 9070 XT] New GPU-wait hitches (~33 ms gpu_wait) not present in 0.7.0 — rolled back to 0.7.0 | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 2080 | [0.7.1][Linux/Proton] Xid 109 every 2-36 min: 12 submissions in flight forever, GPU starved at ~108 W, memory  | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | linux, proton, rdna, xess | IS |
| 2083 | [Linux/AMD] VODKA crashes with VKD3D-Proton fault (exit code 5) on Radeon RX 7600 | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, mesa, proton, radeon | IS |
| 2084 | gpu: unlock 2x-6x XeSS frame generation via Universal MFG-Unlocker | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, intel arc, radeon, rdna, rx 6750 | IS |
| 2088 | [v0.7.1][Linux/RADV][RX 7900 XT] GPU hang after 60 min: gfx_0.0.0 ring timeout, ring reset fails, no page faul | EXCLUDED-AMD,EXCLUDED-LINUX | amdgpu, drm, fsr, linux, mesa, proton | IS |
| 2089 | gpu: size pipeline workers by CPU cores, SMT and memory on RDNA 3 | EXCLUDED-AMD | amd, rdna | IS |
| 2098 | Add Prepare Pipelines: replay the title's recorded pipelines without starting the game | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux | IS |
| 2101 | Linux launcher: add per-game Wayland, HDR, MangoHud and KDE options | EXCLUDED-LINUX | linux, proton, wayland | IS |
| 2108 | Add 2560×1080 to the shared resolution presets and Linux launcher | EXCLUDED-LINUX | linux | IS |
| 2110 | Verify the pinned XeLL DLL against its Windows hardware publisher | EXCLUDED-XESS | xess | IS |
| 2115 | Reduce CPU time spent finding GPU upload blocks | EXCLUDED-LINUX | macos | IS |
| 2119 | Offer 2752×2064 for 4:3 remote play on 13-inch iPad Pro | EXCLUDED-LINUX | linux | IS |
| 2130 | [v0.7.2] Unable to throw grenades or any throwable items using DualSense | EXCLUDED-AMD | amd | IS |
| 2136 | Linux keeps crashing during prologue | EXCLUDED-LINUX | linux, proton | IS |
| 2139 | [v0.7.1][Windows][RX 7900 XT] Deterministic GPU hang at Gellhorn water-side road — watchdog 0xc0000005 at +0x2 | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 7900, xess | IS |
| 2141 | Crashing right before the game loads on Intel Arc B580 | EXCLUDED-XESS | arc b5, b580, intel arc | IS |
| 2143 | Reduce allocations when building GPU root signatures | EXCLUDED-LINUX | macos | IS |
| 2149 | Reduce CPU time spent hashing GPU descriptor keys | EXCLUDED-LINUX | macos | IS |
| 2151 | feat: pin VODKA_HOST_HASH, drain ByteGate, and detect Xwayland XAUTHORITY | EXCLUDED-LINUX | linux, wayland, x11 | IS |
| 2155 | Reuse freed ranges in the owned-copy slab heaps (rebase of #1441 onto v0.7.2) | EXCLUDED-LINUX | proton | IS |
| 2158 | fix(launcher): fix Linux AppImage Quick Play, hybrid NVIDIA detection, 8-bit exit truncation, and procfs ESRCH | EXCLUDED-LINUX | linux | IS |
| 2163 | Preserve localized DXGI removal reasons and report driver internal errors | EXCLUDED-XESS | intel arc | IS |
| 2164 | abnormal god ray flickering, way too bright lights and "white screen" bugs on Intel ARC B580 on linux build 0. | EXCLUDED-LINUX,EXCLUDED-XESS | arc b5, b580, intel arc, linux, mesa, proton | IS |
| 2168 | FSR FG does not work correctly or does not work at all. | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 2180 | [Linux / Steam Deck] FSR upscaling and Frame Generation do not appear to work correctly in VODKA 0.7.1 | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, proton, radv | IS |
| 2184 | [AMD] device removed (0x887A0006) then 0xc0000005 write 0x0 at +0x23cf683 during play | EXCLUDED-AMD | amd, fsr, radeon, rx 7900 | IS |
| 2186 | linux: discover installed FSR runtimes for direct launches | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, proton | IS |
| 2192 | gpu: skip FSR context creation and dispatch on a removed device | EXCLUDED-AMD | fsr | IS |
| 2193 | Reduce CPU time spent preparing GPU copy-backs | EXCLUDED-LINUX | macos | IS |
| 2196 | Rainbow Particles | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, mesa, rx6800 | IS |
| 2198 | shader: isolate AMD glass discard handling for windows and tinted car… | EXCLUDED-AMD | amd, rdna, rx 6000 | IS |
| 2200 | please intel arc b580 support | EXCLUDED-XESS | arc b5, b580, intel arc | IS |
| 2201 | Ele pede para mim Direct3d 12 mas já esta instalado | EXCLUDED-AMD | rx 570 | IS |
| 2202 | floating black squares during normal gameplay | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 2203 | Weird graphical glitches on sand around bodies of water | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, xess | IS |
| 2204 | gpu: pace FSR frames from the first show instead of generation start | EXCLUDED-AMD | fsr | IS |
| 2206 | [AMD RDNA 3] Pitch-black mirror-like terrain/sand tiles with stepped checkerboard edges on beach (v0.7.2) | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 7800 | IS |
| 2209 | gpu: keep partially overlapping shoreline textures separate with extr… | EXCLUDED-AMD | amd | IS |
| 2214 | Reuse the FSR present queue and coalesce DirectStorage cache writer notifications | EXCLUDED-AMD | fsr | IS |
| 2232 | [Linux][Radeon RX 6700 XT / RDNA 2 / RADV] Startup crash fixed by vkd3d-proton 3.2 DLLs (#1664); five crash si | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 2238 | RX 7900 XTX: v0.7.2 exits with DXGI_ERROR_DEVICE_HUNG on the first frame after loading; v0.7.0 reaches gamepla | EXCLUDED-AMD | amd, fsr, radeon, rx 7900 | IS |
| 2243 | feat(overlay): opt-in mouse-to-display turn latency for Frame Warp (LARP_LATENCY=1) | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 2248 | Add a one-button F10 city driving benchmark | EXCLUDED-AMD | fsr | IS |
| 2258 | Reduce CPU time spent checking ray tracing heap addresses | EXCLUDED-LINUX | macos | IS |
| 2259 | Stabilize sparse alpha reflections and half-resolution shadow reconstruction | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux, proton | IS |
| 2269 | Graphics Quality Selection | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 2274 | Avoid transient allocations in FSR frame generation and overlay cache hits | EXCLUDED-AMD | fsr | IS |
| 2284 | FSR FG - tearing, bad frame pacing | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 2294 | Preserve v0.7.3 shader cache hits across the optional AMD glass policy | EXCLUDED-AMD | amd | IS |
| 2308 | VODKA 0.7.3 – Diagnostic Report | ASUS ROG Xbox Ally X (AMD Radeon 890M) | EXCLUDED-AMD | amd, fsr, radeon | IS |
| 2315 | AMD 6650 XT crash or fps drops massively | EXCLUDED-AMD | amd, rx 6650 | IS |
| 2317 | [v0.7.3][Linux launcher] RTX card not detected with an active integrated GPU: Reflex, unlocker and 3×/4× frame | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, drm, fsr, linux, proton | IS |
| 2322 | docs(linux): pass session options through the desktop launcher | EXCLUDED-LINUX | linux, proton | IS |
| 2335 | Around bodies of water I get a huge black stepped/blocky shadow over the water | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 9070, xess | IS |
| 2338 | black circle on water | EXCLUDED-AMD | amd, rx 9070 | IS |
| 2343 | shaders/artifact rendering bug AMD platform | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 2346 | 0.7.2 went pretty bad | EXCLUDED-AMD,EXCLUDED-XESS | fsr, rx 9070, xess | IS |
| 2348 | problema en la estabilidad, se cierra inesperadamente | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 2349 | Port larp's OptiScaler (fgtools) support: XeSS frame generation above 2x on NVIDIA/AMD (XeFG 3x never activate | EXCLUDED-AMD,EXCLUDED-XESS | amd, intel arc, xess | IS |
| 2353 | launcher(linux): detect the NVIDIA card beside an active integrated GPU | EXCLUDED-AMD,EXCLUDED-LINUX | amd, drm, fsr, linux, radeon | IS |
| 2355 | [v0.7.3] (Linux) The game closed unexpectedly | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, mesa, proton, rx 9070 | IS |
| 2358 | [Bug / Memory Leak] v0.7.3: Severe VRAM leak in named by no pool (6.8 GB) causing VRAM overflow (17.1 / 16.0 G | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, mesa, radeon, radv | IS |
| 2369 | [v0.7.3] Severe terrain/ground mesh vertex corruption (stretched mounds & black holes) on AMD RX 7900 XT | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 7900 | IS |
| 2375 | fix(gpu): stop the VRAM creep on Linux/RADV by retiring pooled command allocators | EXCLUDED-AMD,EXCLUDED-LINUX | amdgpu, fsr, linux, mesa, proton, radeon | IS |
| 2385 | [Linux] Streamline spams "setDynamicMFGParams failed with status 1" every frame | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, linux, xess | IS |
| 2389 | Graphics driver reset | EXCLUDED-AMD | fsr, rx 9060 | IS |
| 2390 | The game closed unexpectedly | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amdgpu, fsr, linux, mesa, xess | IS |
| 2395 | Device Hung | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 9070, xess | IS |
| 2397 | Feature Request: Dump all runtime related files in designated folder | EXCLUDED-AMD | fsr | IS |
| 2400 | Just a question, please help :D | EXCLUDED-AMD | amd, fsr, rx 6600 | IS |
| 2402 | [v0.7.3][Linux/RADV][RX 6800 XT] Windows-only AMD translator workarounds on under Proton: GPU page fault (SQC  | EXCLUDED-AMD,EXCLUDED-LINUX | amd, amdgpu, fsr, linux, mesa, proton | IS |
| 2407 | [v0.7.0][RX 6750 XT RDNA2] Tuning campaign results: 20-30 fps swings, hitches, XeSS default slower than FSR, s | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 6750, xess | IS |
| 2408 | STUTTERS EVEN MORE ON 0.7.3 AMD CARD | EXCLUDED-AMD | amd, fsr | IS |
| 2409 | [RX 9070 XT] Deterministic Frame-0 DXGI_ERROR_DEVICE_HUNG (0x887A0006) when LARP_FSR_PATH is unset (TAAU fallb | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 9070, xess | IS |
| 2416 | [v0.7.3 / RX 9070 XT] Device removed during 4K startup; Prepare Shaders stalls after AMD compiler faults | EXCLUDED-AMD | amd, radeon, rdna, rx 9070 | IS |
| 2418 | [Linux/Proton] 0xC0000005 in larp-image on world stream + exit code 3 with DLSS/Streamline (RTX 2070 SUPER, GE | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, proton | IS |
| 2422 | VR headsets (experimental): depth-based stereo, headset link and head tracking (LARP_VR) | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux, proton | IS |
| 2425 | Add DLSS (NGX) frame generation for Wine/Proton (no Streamline) | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, proton | IS |
| 2427 | [v0.7.3][Linux/NVIDIA] Image freezes while audio and gameplay continue — NVKMS allocation and XWayland buffer  | EXCLUDED-LINUX | drm, linux, proton, wayland | IS |
| 2428 | [Performance] Progressive FPS degradation over extended gameplay on RX 9070 XT (4K Native + XeSS FG) | EXCLUDED-AMD,EXCLUDED-XESS | fsr, rx 9070, xess | IS |
| 2430 | Linux error with DLSS Frame gen 2x | EXCLUDED-LINUX | linux | IS |
| 2433 | [RX 9070 XT] Screen-space horizontal scanline flickering on sealed / plastic-wrapped translucent props (persis | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 9070 | IS |
| 2437 | [Rendering] Black stipple/dotted artifacts on glass and transparent cup with FSR + Series X (RX 9060 XT) | EXCLUDED-AMD | amd, fsr, radeon, rx 9060 | IS |
| 2442 | FPS Increase: Cache Clearing + VODKA 0.7.2 | EXCLUDED-AMD | amd | IS |
| 2447 | Find packaged FidelityFX on direct Windows launches when LARP_FSR_PATH is unset | EXCLUDED-AMD,EXCLUDED-LINUX | amd, fsr, linux | IS |
| 2450 | Avoid a second priority mark when closing premarked command lists | EXCLUDED-AMD | fsr | IS |
| 2458 | feat(overlay): add Windows GDI CJK glyph rasterizer and opt-in zh-CN localization for F9/F10 overlays | EXCLUDED-LINUX | linux, proton | IS |
| 2462 | RX 7600 (RDNA 3), Series S + RT: device removed 101 s after world entry (0x887A0006), refused 182 MB raw UAV,  | EXCLUDED-AMD | amd, fsr, rdna, rx 7600 | IS |
| 2464 | Fit the sniper scope to the screen height on ultrawide | EXCLUDED-AMD,EXCLUDED-LINUX | amd, linux | IS |
| 2465 | v0.7.3 - Water reflection BUG | EXCLUDED-AMD,EXCLUDED-XESS | fsr, xess | IS |
| 2475 | [Bug][AMD RDNA 2] Distance-dependent pitch-black rendering on wet sand, mud, and puddles (RX 6800 XT) | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rdna, rx 6800, xess | IS |
| 2476 | RX 9070 XT: reproducible device removed (0x887A0006) in late-story cutscene (drive to Key Lento after the esca | EXCLUDED-AMD | amd, fsr, radeon, rx 9070 | IS |
| 2479 | [v0.7.3][Windows][RX 9060 XT 16 GB] GPU device removed (0x887A0005) twice while parked in the city, Series X + | EXCLUDED-AMD | amd, fsr, radeon, rx 9060 | IS |
| 2489 | perf: faster title copies under Wine, and LARP_CORES=split | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, mesa, proton, radv, rx 9070 | IS |
| 2497 | [Linux] Unified Tauri launcher (WebKitGTK) holds ~200 MiB VRAM while gaming — causes NV_ERR_NO_MEMORY on 8 GB  | EXCLUDED-LINUX,EXCLUDED-XESS | linux, proton, wayland, xess | IS |
| 2500 | Keep the NVIDIA sampler order under Wine/Proton | EXCLUDED-LINUX | proton | IS |
| 2502 | Black screen at play. | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | fsr, linux, x11, xess | IS |
| 2505 | Crashing while loading (AMD) | EXCLUDED-AMD | amd | IS |
| 2506 | Bug Report Draft: 8 GB VRAM Overflow on AMD RX 6650 XT (DXGI budget ~6.6 GB) — named by no pool spike with LAR | EXCLUDED-AMD | amd, rx 6650 | IS |
| 2509 | Reuse the warm manifest when tuning RT pool size or alias overlap | EXCLUDED-LINUX | linux, proton | IS |
| 2516 | AMD RX 9070 XT: black water with stepped, tile-like edges that change with camera movement | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, radeon, rx 9070, xess | IS |
| 2529 | Experimental: make `LARP_RT=off` usable (port of Darner's ray-tracing-off fill-ins) | EXCLUDED-AMD | fsr | IS |
| 2532 | Severe FPS collapse to 1-15fps when leaving an interior (bar) — GPU idles, game CPU spikes to 300-880ms/frame | EXCLUDED-AMD | amd | IS |
| 2533 | launcher: enable reqwest system-proxy feature for Windows/macOS updater (#2491) | EXCLUDED-LINUX | macos | IS |
| 2534 | Add native 5120x2160 preset and preserve wide lighting tile coordinates | EXCLUDED-AMD | amd | IS |
| 2536 | Buggy Mouse And Keyboard Controls | EXCLUDED-AMD | fsr, rx 9070 | IS |
| 2537 | The game closed unexpectedly | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, linux, radeon, radv, rx 9070 | IS |
| 2539 | gpu: pace FSR frame generation through AMD's replacement swap chain | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, linux, proton, rdna, rx 9070 | IS |
| 2540 | [VODKA 0.7.3] Crash immediately after loading save – RX 9060 XT | EXCLUDED-AMD | amd, fsr, radeon, rx 9060 | IS |
| 2543 | [v0.7.3][Linux/Wine][RTX 5080 Laptop] GPU device removed (0x887A0005) after ~3h50m of gameplay; host adapter m | EXCLUDED-AMD,EXCLUDED-LINUX,EXCLUDED-XESS | amd, fsr, linux, proton, wayland, xess | IS |
| 2555 | Residual issues (glitches) following an update | EXCLUDED-AMD | amd, radeon | IS |
| 2556 | Lots of black/glitchy textures in nature/fields | EXCLUDED-AMD | rx 7900 | IS |
| 2559 | The game closed unexpectedly | EXCLUDED-LINUX | linux | IS |
| 2566 | Toggleable Frame Pacer | EXCLUDED-AMD,EXCLUDED-XESS | amd, fsr, xess | IS |
| 2570 | Feature Request: Add Software Ray Tracing Support (LARP_SOFT_RT) for GPUs Without Hardware RT | EXCLUDED-AMD | fsr | IS |
| 2571 | gpu: apply sun-tile unpromoted compute guard across all GPU vendors (#2516) | EXCLUDED-AMD | amd, rdna, rx 9070 | IS |
| 2573 | shader: keep a wave32 pixel program's lane number below 32 on 64-lane host waves (window glass bands on AMD) | EXCLUDED-AMD | amd, radv, rdna, rx 7800 | IS |
| 2582 | [0.7.3][Linux/RADV RX 6600] Bright floor reflections overlap the player when rotating the camera in a dark gar | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, radv, rdna, rx 6600 | IS |
| 2584 | Crash (amd) | EXCLUDED-AMD | amd, radeon | IS |
| 2588 | FPS Drop | EXCLUDED-AMD | amd, fsr, rx 6600 | IS |
| 2594 | AMD Ray Regeneration , Anti Lag 2 Support and hardware flip metering for AMD FG 4.0.2 | EXCLUDED-AMD | amd, anti lag | IS |
| 2597 | Add opt-in Wooting analog driving and WASD navigation in F10 | EXCLUDED-LINUX | linux, proton | IS |
| 2601 | [v0.7.3][Linux/RADV][RX 9070 XT] FSR frame generation never starts: 4.0.1 context fails with FidelityFX 6, no  | EXCLUDED-AMD,EXCLUDED-LINUX | fsr, linux, mesa, proton, radv, rx 9070 | IS |
| 2603 | Series S, RX 7600 8 GB: fps down to 12 after 15-20 min (dips to 10), paging stuck at level 4 | EXCLUDED-AMD | amd, fsr, radeon, rdna, rx 7600 | IS |
| 2611 | Crash on Intel Arc B570 | EXCLUDED-AMD,EXCLUDED-XESS | arc b5, b570, fsr, intel arc, xess | IS |
