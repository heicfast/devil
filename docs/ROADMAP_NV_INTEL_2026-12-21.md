# NVIDIA & Intel Optimization Roadmap — post-rc.2-sync sessions

Sequenced so each session lands a coherent, compile-verified, per-commit
group. Every item cites its vodka source; exclusions follow the fork's
platform rescoping (Windows 11 + NVIDIA RTX + Intel CPU only).

## Session N+1 — finish the launcher (the user-visible half)
1. TS strip: runtimePlan.ts (xess/fsr → DLSS-only resolution),
   graphics-presets/presets/sections/types/render/budget/controls/
   runner-settings/pages/*; remove dead locale keys in en + 13 locales
   (localization test enforces key parity — update all locales in one pass).
2. Re-port PR #4939 (VSync/Allow tearing mutual exclusion) onto the rc.2
   launcher's settings shape.
3. Regenerate the pnpm lockfile; run `node --test tests/*.test.mjs` and the
   launcher crate check (`cargo check --target x86_64-pc-windows-gnu`) to
   green; verify get-runtimes wiring (fsr/xess gone, MFG-Unlocker/DLSS5/
   Streamline/SDL3 remain).
4. Core-side settings the new launcher writes: port rain-fix default flip
   (6cbc42c8 + def5a82c legacy migration), yellow-cast (ce38f2db), DLSS 5
   live controls (#2531), letterbox removal (a5c12d3a), Walk key (e5f57700).

## Session N+2 — NVIDIA/DLSS cluster (RTX 20→50 breadth)
ac7cda8f (Blackwell runs NVIDIA's signed NR model directly when NGX omits
feature 18), 9bb13502 (RTX PRO 5000 48/72GB recognition), 2d9c4a55 (VRAM
headroom for stacked NGX/FG + Frame Warp tags), 635b010b (VRAM floor +
unhealthy DLSS-G reserve release), fabbe24d (#4814 DLSS-G release on
disable/switch), 167cc7d8 (bilinear RR menu pass), 8ba2f2cb (RR last-picture
hold), e55a8b27/8480d757 (driver-cache probe: RAM-gated DXCache walk,
LARP_DRIVER_CACHE_WARM), 0494fe7b/2ee1ff22/43a62742 (input fixes feeding the
RTSS/DLSS-G crash family #4897), 272d26f9/d5800d0/37b2b2a/2757e8ca (mips,
heap rollback, mips readback lifetime, submission-queue comparisons),
377ad2fe (urgent-error flush acks), 220fbdce (MMCSS repair hint).

## Session N+3 — CPU optimization cluster (Intel-vector-relevant)
01a41319 (AVX2 shadow-memory scan — our Intel-CPU priority), 0474d9eb
(empty PRIVATE-lock skip + range removal on COM release), 6319af14 (Held::Run
submission coalescing), 59c056f5 (precomputed indirect decisions), d1bcdd2e
(stand prefetch + memo sets), 28f8ffc (promoted replay scopes + coarse
sampler copies), 5d661a04 (transient revalidation), d1bcdd2e family defaults
commit c4a87635, then 5f461e67 (inline-compile guards + native wait
accounting) once its parents are in. Then the Intel oneAPI/TBB hybrid-core
work the fork's own changelog started (CPUID/P-E topology landed; extend with
AVX-VNNI-gated paths and audio/translator placement refinements).

## Session N+4 — visual/shader fidelity cluster
02b49c4c (specular F0 decode, both material mask and RR), 951bb665
(9-sample shadow normalization), 1b022a53 (DXIL derivative lanes + dynamic
quad-mask rows), 339b188e (f16 ties-to-even corners), the road-headlight /
night-window / 5120×2160 wide-tile shader pack (needs the replacement-shader
pin recompute), rain default + weather sync (6cbc42c8, 3f8b7d78, def5a82c),
then PR #4927's Wave32 LDS shadow merges (27 shaders + bitcode
may_be_non_finite extension + pins) as its own dedicated pass.

## Session N+5 — VRAM governor (PR #4911) + heavy tails
Portable half of #4911: PressureTier, burial lag, MEMORY.copies LRU, cold
shadow demotion, telemetry, kill-switches into our cardmem/memory machinery
(the d3d12ma half is N/A — no module in this fork). Pair with 7fa4e93c
(placed-view retirement + fence-pin reap), 04ae51ce (WDDM idle-texture
priority), 16437d32 (HDR tiled-alias detachments), 43ba8a2f (dstorage retry
bounds), 7d3ebbb6 (zlib cache reclaim), 9606f072 (upload-refund on cancel),
ac19e716/5347af8b (streaming pressure damp/headroom).

## Session N+6 — stability + verification week
The gpu arithmetic/bounds family (4761-4764, 4760, 4782, 4840-family heap
retries, 4089/773405c submission overlap), mips 0x40 continuation (37b2b2a),
BOM/mip-override parsing (4a770ce3, de806819), zero-ID save recovery
(76573e18, 14ba9713), then the v0.7.7→v0.8.1 DOC-REF backlog (113 items,
Dec-21 map) at triage speed. On-hardware validation pass with the Windows CI
(the game-copy harness + PortWatchVI metrics: crashes/hour, reach-playable,
RT ON/OFF regressions on RTX 3070/3060 12GB from the baseline).

## Verification bar (every session)
win-check.sh green (workspace, windows-gnu) + clippy -D warnings on touched
crates + launcher `node --test` where touched; one logical commit per vodka
commit with `(port vodka <sha>)` + adaptation notes; exclusion-token gate on
every landed diff (no AMD/FSR/XeSS/Linux/Wine functional lines); session
record committed; push and let the Windows CI run the full build/tests.
