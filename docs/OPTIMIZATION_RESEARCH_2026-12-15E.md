# Optimization Research — 2026-12-15, Session E

**Fork:** heicfast/devil · **Lane:** optimization/memory/FPS (parallel agents own PR/issue triage)
**Method:** 12 same-family and peer console-emulator trees cloned (blob-less) and analyzed — xenia, xenia-canary, xemu, RPCS3, shadPS4, PCSX2, Dolphin, Flycast, Vita3K, Cxbx-Reloaded, plus larp-amd and vodka-rdna (same lineage; larpcity/larp and Ryujinx are gone from GitHub — attempts failed with 404). Three analysis passes (two delegated) + this lane's tree audit of every candidate against our code.

## 1. License classification (what may be copied vs re-implemented)

| Repo | License | Rule for us (GPL-3.0-or-later fork) |
|---|---|---|
| xenia, xenia-canary | BSD-3 | May copy with attribution (header + THIRD_PARTY_LICENSES) |
| RPCS3, PCSX2 | GPL-3.0(-only/+) | Same family — may copy with provenance headers |
| larp-amd, vodka-rdna | GPL-3.0-or-later | Same lineage — may copy with provenance headers |
| shadPS4 | **GPL-2.0-or-later (file headers)** | Mechanism-only re-implementation (ppsspp precedent) |
| Dolphin, Flycast, xemu, Vita3K, Cxbx | GPL-2.0(-or-later) | Mechanism-only re-implementation |

## 2. Technique catalog → our-tree audit

Verdicts: **HAVE** (our tree already implements it, with file), **PARTIAL** (subset present), **BLOCKED** (valuable but needs design work first — sketch below), **N/A** (wrong architecture for a translation layer with title-managed resources).

### 2.1 Host RAM / allocation (xenia base + others)

| Technique | Source | Our verdict |
|---|---|---|
| Chunk-doubling arena, 16 MiB bounded retention, rewind | xenia-canary base/arena.h | **PARTIAL** — thread scratch with `RECORDS_SCRATCH_KEEP` (256 KiB) in bvh.rs; upload heaps idle-trim under pressure (heaps.rs `UPLOAD_IDLE_MS`, `upload_heap_retain`); detile arenas trim idle (v0.7.3). No generic arena, but every hot per-frame path is already pooled. |
| FixedVMemVector (no realloc churn, 64 KiB granularity) | xenia-canary base/memory.h | **N/A** — no per-draw vector growth on the host path (the fork pre-sizes its tables; `FastSet` exists in host.rs). |
| Pooled bucketed memory-invalidation watchers (8192-entry pools, 4 MiB buckets) | xenia-canary gpu/shared_memory.h | **PARTIAL** — `crate::watch` write-watches the pager arena; watcher pooling exists there. |
| Split u64 flag arrays, one word per 64 pages, bitscan ranges | xenia-canary shared_memory.h | **HAVE (better)** — pager.rs kept-page bitmap + buddy + slab; warm caps are headroom-aware (512/128/0 MiB), beating xenia's static limits. |
| Ring heap for per-frame transients (alloc-order frees) | PCSX2 GSRingHeap.h | **PARTIAL** — session B/C landed upload-arena/poolheap; `RECORDS_SCRATCH` re-entrant fallback. |
| TA context pool with 60-frame address aging | Flycast ta_ctx.cpp | **N/A** — our contexts are title-managed. |
| ReBAR upload heaps (CUSTOM L1 WC), 75%/90% BAR caps | RPCS3 vkutils/data_heap.cpp | **BLOCKED** — D3D12 custom CPU-accessible heaps force `ALLOW_SIMULTANEOUS_ACCESS` on every placed resource, changing barrier semantics for all Upload consumers; see §3.2. |

### 2.2 VRAM (texture/heap lifetimes)

| Technique | Source | Our verdict |
|---|---|---|
| Soft/hard budget LRU texture eviction (384/768 MB, 30 s idle, rescale growth) | xenia-canary texture_cache.cc | **N/A** — our textures are title-created/destroyed; there is no guest-driven on-demand cache to evict. The heap layer (heaps.rs `card_heap`, texheap.rs budget gate, vramtrace) owns VRAM pressure. |
| Exact-desc texture pool, 3-frame TTL | Dolphin TextureCacheBase | **HAVE** — poolheap.rs pools discards with clear-based zeroing (session C, #6271/#6604) and frame-based reset guards (`take`, `after = frame + 3`). |
| Two-tier aging + content-hash protection before eviction | Dolphin / PCSX2 | **HAVE** — pool retirement is pressure- and idle-aware (`retire_on_return`, `UPLOAD_IDLE_MS`), and shadows track extents. |
| OOM purge-and-retry safety valve | PCSX2 GSDevice | **HAVE (graceful degrade)** — grow() falls back to committed buffers on heap failure (`Growth::Unsupported`), rt.rs record() drops decode-less jobs. |
| Fixed-capacity slab LRU (512-entry, O(1)) | xemu pgraph texture.c | **N/A** — same reason as xenia eviction (title-managed). |
| Budget-driven per-frame trim with severity tiers | RPCS3 VKResourceManager | **HAVE** — pager warm caps scale with headroom (512/128/0 MiB tiers); `upload_spares(ram, headroom, video, …)`; vramtrace telemetry feeds F10/sessionwatch. |
| Hash-instead-of-readback before freeing GPU-written data | shadPS4 texture_cache | **PARTIAL** — read-back rows exist (host.rs `read_backs`); no eviction-hash need given title-managed lifetimes. |

### 2.3 FPS / frame time

| Technique | Source | Our verdict |
|---|---|---|
| Async pipeline creation, priority queue (RT-writes > depth-only), thread-local translators, claim-once shader translation | xenia-canary pipeline_cache.cc | **HAVE** — pipeline workers with L3-aware placement (session C #6307), `wait_for_commit` low-memory guard (session 5), zero-rebuild pipeline disk cache (v0.7.3+). |
| Placeholder-in-map dedupe before dispatching compile | RPCS3 ProgramStateCache | **HAVE** — pipeline make.rs claims; `LARP_PIPELINE_SKIP_NEW_MS` (vodka #1251, landed session 9) skips brand-new draws. |
| 64-byte packed pipeline key + XXH3 + SSE compare + current-pipeline fast path | xenia-canary pipeline_cache.h | **PARTIAL** — content-hash sharing by blake3 (pipeline.rs); `own_table_cache`/`table_slots` fast paths in draw.rs. No measured need for SSE compare found (no profile evidence of key-lookup cost). |
| Deferred command list + batched barrier vector + fence-keyed allocator rings | xenia-canary d3d12_command_processor | **HAVE (own shape)** — the fork's deferred host lists + scoped buffer barriers (session 7, 7e11294). |
| Render-state equality to skip redundant OMSet/RSSet/blend sets | shadPS4 vk_scheduler | **HAVE** — draw.rs `table_slots`/`place_slab`/`own_table_cache` state caches. |
| Barrier batching into one ResourceBarrier call | xenia-canary SubmitBarriers | **HAVE** — card copy barriers scoped-batched (session 7). |
| Coalesced query resolves + generation counters on recycled slots | xenia-canary d3d12_query_pool | **HAVE** — cardzones.rs resolves timestamp stamps in single batched calls. |
| 90/10 sleep/spin frame limiter; allocator-count submission throttle | xenia-canary graphics_system.cc | **HAVE (better)** — frame/sleep.rs waitable-timer precise pacing (ppsspp mechanism, session-c provenance). |
| N-slot command ring + per-slot deferred destruction | Dolphin DX12Context | **HAVE (own shape)** — host deferred lists + `Holds`/`ListAccess` lifetimes (rt.rs, draw.rs). |
| Thread-resize between preload and gameplay | Dolphin ShaderCache | **HAVE** — preload worker placement warmup-only (session C). |

### 2.4 Shader/pipeline cache design

| Technique | Source | Our verdict |
|---|---|---|
| Append-only, per-record-hash, truncate-on-corrupt cache + background writer | xenia-canary shader_storage.h | **HAVE (stronger)** — promoted sidecars with SHA-256 fingerprints, incomplete-replacement rejection, auto-restore (v0.7.3). |
| Versioned blob DB (binary/meta/pipeline separated) + IO thread | shadPS4 cache_storage | **HAVE** — pipeline disk-cache hit zero-copy (vodka #1321, session 6) + mmap catalog (session 11/12). |
| Worker-loaded cache with atomic claim + skip-after-deadline | RPCS3 rsx_cache | **HAVE** — warm manifest (`LARP_WARM_MANIFEST` verify mode). |
| Crash-flag-before-save driver cache | Flycast | **HAVE** — drivercache.rs. |
| Adapter/driver fingerprint on cache entries | Cxbx Shader.cpp | **HAVE** — cache compat checks (`v072_cache_compat` test). |
| Pre-populate driver pipeline library on background threads | Vita3K compile_worker | **HAVE** — warm manifest + preload workers. |

### 2.5 RT (the larp-family specific items)

| Technique | Source | Our verdict |
|---|---|---|
| Updates of compacted structures write no size | larp #6364 (2nd half) | **HAVE** — session C (ceec231). |
| Kept packed-index decodes held by the structure record (97–150 dispatches/frame) | larp #6364 (1st half) | **BLOCKED** — the reference (larpcity/larp) is gone; larp-amd diverged before it. Design sketch + the correctness problem in §3.1. |

## 3. Blocked candidates — design sketches (the next session's starting points)

### 3.1 RT: hold packed-index decodes by the structure record (larp #6364 first half)

- **Where it hooks:** `rt.rs::record()` — the decoded-inputs buffer is one per call (`buffer(decoded, UAV, …)`, ~line 4852); every PERFORM_UPDATE re-decodes every geometry (`job.decodes` → `DECODE` pass dispatches, counters `C_DECODED`). `Structure` (rt.rs:891) already holds per-structure state (`range`, `compacted`, `updated`, `geom_sig`, `build_flags`).
- **The win:** an update with `geom_sig` unchanged reuses held decoded indices: 97–150 decode dispatches + UAV barriers + buffer churn per frame eliminated in the world title (larp's measurement).
- **The correctness problem (why it cannot be grafted blind):** PERFORM_UPDATE may legitimately rewrite the *contents* of the same index buffer at the same address (same signature, new bytes). Within-call reuse is safe (`LastDecode` shares by (source, constants) over one freshly-made shadow copy); **cross-call reuse has no content-change signal today**. The shadow/pieces system proves *extent*, not *content*. A safe design needs one of:
  1. a CPU-side hash of the full index buffer per frame (O(bytes) — eats part of the win; the header+block-records the length computation already reads could be a cheap first-order filter: if `(d0, d1, records-hash)` changed, re-decode; else hash the remainder only),
  2. or an epoch/serial-number the title's own writes bump (none exists in this layer today).
- **If re-implemented:** key the held `DecodedInputs` on `Structure` by `(source range, decode constants, content-hash)`, reuse only on update-source match + hash match, keep the existing both-sides tests, add a mutation test (same signature, changed bytes → re-decode).

### 3.2 ReBAR upload heaps (RPCS3 data_heap mechanism, D3D12 form)

- **The mechanism:** CUSTOM heap + `CPUPageProperty = WRITE_COMBINE` + `MemoryPoolPreference = L1` = CPU-writable device-pool memory; on large-Resizable-BAR Intel+RTX systems the card reads uploads without the system-memory hop. RPCS3 caps at 75% of BAR ≤ 256 MiB else 90%.
- **Why blocked:** D3D12 requires resources on CPU-accessible CUSTOM heaps to allow simultaneous access (`D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS`), and that flag changes barrier/decay semantics for every placed Upload buffer (`buffer()` at heaps.rs:1132 passes caller flags; every Upload consumer would need auditing — scoped barriers assumed no simultaneous-access decay). The probe itself (create 1 MiB CUSTOM L1 WC heap + placed buffer + Map + write) is trivial; the flag propagation and barrier audit is the work.
- **If attempted:** env `LARP_UPLOAD_BAR` (default off until audited), probe + fallback to `HEAP_TYPE_UPLOAD`, barrier audit of all Upload consumers, and a targeted test that Upload pieces on the BAR heap see their writes in the same submission order.

## 4. Notable mechanisms adopted elsewhere in the family (watch list)

- shadPS4's placeholder-VA + pagefile-backed guest memory (`CreateFileMapping2` + `VirtualAlloc2` placeholders) — our pager arena + write-watch already covers the need; keep in mind if streaming windows ever need >guest-VA-sized mirrors.
- RPCS3's flush predictor (16-entry ring, suffix-pattern guess, confidence) — applies only if a flush-storm profile ever appears in the sessionwatch/hitch data on real hardware.
- RPCS3's AVX-512 rotate-accumulate shader hashing — our container hashes are blake3 on cold paths; revisit only if the profiler shows key hashing hot (none of the telemetry says so today).

## 5. Conclusion of the audit

The fork already implements, usually in equal or stronger form, effectively the entire published optimization catalog of the studied trees: pooled lifetimes with bounded retention and pressure-aware caps, batched/barrier-aware command submission, prioritized warmup with L3-aware placement, self-healing content-addressed caches with zero-rebuild promotion, precise frame pacing, and the sessionwatch/hitch/vramtrace telemetry to judge all of it. The two genuinely valuable remaining items are §3.1 (blocked on a content-validity signal, not on mechanics) and §3.2 (blocked on a barrier-semantics audit). Nothing else in the twelve trees is absent in a way that would move RAM, VRAM, or FPS for this fork — future sessions should treat this document as the map and go straight to the two blocked designs plus the hardware-gated items already recorded in PROVENANCE Status (title_bias visual validation, NR model GPU-ms per tier).

## 6. Source pins (for PROVENANCE)

| Repo | Commit | License |
|---|---|---|
| github.com/xenia-project/xenia | HEAD (2026-12-15, blob-less clone) | BSD-3-Clause |
| github.com/xenia-canary/xenia-canary | HEAD (2026-12-15) | BSD-3-Clause |
| github.com/mborgerson/xemu | HEAD (2026-12-15) | GPL-2.0 |
| github.com/RPCS3/rpcs3 | HEAD (2026-12-15) | GPL-3.0-only |
| github.com/shadps4-emu/shadPS4 | HEAD (2026-12-15) | GPL-2.0-or-later (headers) |
| github.com/PCSX2/pcsx2 | HEAD (2026-12-15) | GPL-3.0+ |
| github.com/dolphin-emu/dolphin | HEAD (2026-12-15) | GPL-2.0+ |
| github.com/flyinghead/flycast | HEAD (2026-12-15) | GPL-2.0 |
| github.com/Vita3K/Vita3K | HEAD (2026-12-15) | GPL-2.0 |
| github.com/Cxbx-Reloaded/Cxbx-Reloaded | HEAD (2026-12-15) | GPL-2.0 |
| github.com/iceboerg00/larp-amd | `b6f8949` (amd-4.7.4) | GPL-3.0-or-later |
| github.com/VGLALALA/vodka-rdna | `20b03d5` (pin unchanged) | GPL-3.0-or-later |

No code was copied from any of these sources this session (analysis-only); xenia BSD-3 and same-family GPL-3 trees are cleared for future copy-with-attribution per §1.
