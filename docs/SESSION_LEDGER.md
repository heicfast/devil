# Session ledger — borrow lanes (2026-12-16, this session's lanes)

## Landed this session (this lane)
| Commit | Source | What |
|---|---|---|
| 31ae511 | Legend (lmb #9) | secondary LOD bias (word 12 of CreateSamplerX) — DLSS sharper vegetation |
| 2afb643 | Legend ANISO_POINT | one point tap is not anisotropic — point samplers stop blurring |
| 68a3518 | lmb v0.6.2 | kept-mip ceiling by card size (2GiB large / 192MiB tiny) + LARP_KEPT_FLOOR_MB eviction floor |
| 8a45035 | lmb v0.6.2 whole module | keptagain: SLRU/2Q kept-mip protection (re-asked textures protected; 30s line) |
| 0f11026 | vodka PR #3640 | linear 3D depth_pitch = per-slice byte span (was slice count — volume corruption) |
| 53e1e57 | own (CI-red repair) | card-only unwind margin-only — CI's real-host verdict |

## Landed by the parallel lane during the race (adopted; my duplicates dropped)
156149b Legend G02 (DLSS exposure — lmb #9), ae4463f Legend G06 (FMA split),
7cbf809 Legend G03 (shallow-water init), 82e0861 Legend G05 (shown-level slices),
0a7f913 CI test repairs, 06d3973 vodka f71bf6b Auto Perf Alerts, a6726af session-J ledger.
Also already-in-tree before this session: vodka #3633 (translator cap 6), #3635 (BFE negative-offset guard).

## Verified ALREADY-PRESENT (do NOT re-port)
- Legend fc9bb4c mesh-output linker: our base tree carries the same design
  (link_mesh/link_pixel/linked_exports/MESH_OUTPUT_LIMIT + pipeline/host.rs:1152 call).
- Legend mip LOD clamp preservation + 16-bit typed loads: not re-checked this session (defer).

## Queue for the next session (this lane's remaining plan)
1. Legend d382253 (local shadow retention across vehicle depth edges), a3be0e2
   (Wave64→Wave32 register-retry group-uniformity), 35699f9 (wave-wide shadow
   classifier + scalar-load skips), 2188da1 (sun-shadow foliage alpha), 1d9684a
   (GI-Ultra reflections + NaN guard) — the RT/shadow fidelity series.
2. lmb `mip-zero priming` (28–31 ms render-thread bursts → 0.027 ms) — find the
   lmb commit and port (crates/larp-gpu/src/…; search "mip-zero"/"priming").
3. lmb keptagain `trim_if_needed()` 1 Hz over-budget sweep (their 2315 region) —
   our graft has the Guard but not the periodic no-handle-released trim.
4. #3636 present-queue FSR (check scope: FSR is EXCLUDED on our side — verify
   the hunk is present-queue infra, not FSR itself, before porting).
5. Newest vodka issues (last 2 h) triaged in a6726af's session-J record; follow
   its queue. #3642 (Linux/Proton) and #3638 (RX 9070 XT) are EXCLUDED by scope.
