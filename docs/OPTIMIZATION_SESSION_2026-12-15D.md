# Optimization Session D — 2026-12-15 (catalog Cow borrow; mip-bias re-appliance)

Base `8b8fc4c` (rebased twice mid-session over the parallel lanes' commits
to `8494a96`). Two commits:

## 1. `237dc52` — the catalog work's conclusion (RAM)

The parallel lane landed the catalog mapping (fee1813) but the replay
still **copied every container to private heap** (`StoredShader::Bytes`,
`into_owned`): the streamed reader's copies were gone, the containers'
were not — and `shed_dxil` only frees translations, so the replayed
containers stayed the largest never-freed private block of a warm run.

Now the two catalogs are process-lifetime statics and a replayed
container reaches the shared shader table as a `Cow` borrow of the
mapping: **page-cache-backed, shared with the file system, evictable
under memory pressure** instead of private commit. The title's own bytes
still take a private copy (identical behavior). The listing and the
drawn-shaders preparation now read **one** mapping of the pipelines file
instead of each opening it.

Also in the commit: `LARP_CATALOG_MMAP` is runtime-only in the manifest
identity (toggling it previously invalidated every warm manifest — a gap
in the landed work, with test coverage in both knob tests); `placed_textures`
in the card-memory summary (the one "only grows" leak figure the fork was
missing, vodka-rdna's design); `xmem`'s two silent allocation-failure paths
now warn.

## 2. `abb68f6` — `LARP_MIP_BIAS=auto` finally applies (vodka#256)

Root cause, mechanical and confirmed by the reporter's own log: the
offset `auto` names is read **when the sampler's host slot is made**, and
the title makes its samplers **before the first dispatch of the upscaler
that would tell the ratio** — so every sampler kept offset `0.0` for the
whole run (the `+0.000` in #256's log; `LARP_MIP_BIAS=auto` changing
nothing at DLSS Quality and below). The same mechanism is the distant-blur
half of #2682 and #2677.

Fix: `descriptor::record` remembers every sampler slot's handle while an
`auto` mode is set (bounded, the bound said once); when `set_scale` names
an offset different from the one those slots were made with — the
upscaler's first dispatch, and each change of its render scale — each slot
**still holding one of the title's samplers** is made again through
`descriptor::remake` (the record is re-read, so a freed or reused slot is
left alone). One INFO line reports the count, offset and time. The
README's troubleshooting table now documents the switch with the fix.

## The pop-in cluster (#1869, #2762, #2677's streaming half) — diagnosed, not fixed

The #1869 reporter's evidence (98 minutes, 172 summaries: `no_room=0
moved=0 refused=0 level=0`, card 12 of 13.3 GB; copies ~0.3 ms per hitch
report; LARP fills the same textures with *less* VRAM) rules out capacity
and upload throughput. What remains:

1. **Request-chain latency**: read → detile → completion copy → the slot
   remake at the *next drain* — worth a source-level diff against
   larpcity/larp's mips chain (the sibling demonstrably fills by arrival).
2. **The kept-mips retention collapse** the reporter measured
   (`keptMipsMb 1024`: kept_mb ~1014 → **0-18**, no_room 604, moved 9960):
   wholesale collapse, not LRU trimming — the pressure thinning
   interacting with retention. Needs a live title to validate any policy
   change.
3. `LARP_ADAPTIVE_MIP_LIMITS=1` (in-tree, off by default) is the
   experiment the reporter did not try; their p99 of 62.5 ms is plenty of
   slow frames for the title's native per-frame allowance to starve
   streaming with.

These are next-session candidates with a plan, not blind patches.

## The flicker cluster (#2643, #2429, #2122, #2396, #1809) — triaged

- **#2643** (v0.7.5, FG 2x + Frame Warp + HDR + RR): one-frame tile garbage
  in the cutscene letterbox and intermittently missing cloud tiles. A
  one-frame stale/garbage flash under Frame Warp points at the warp's
  sample of a buffer being concurrently rewritten — but the obvious
  suspect (`LARP_FG_WIRES`, from the fence-named PR #1250) is a false
  trail: that switch is about wire-mesh *pixels* (two depths per pixel
  through an in-world fence), not GPU sync. Needs a hardware repro of the
  warp's texture lifetimes.
- **#2429** (tree LOD transition: the tree disappears then the detailed
  version pops; semi-transparent at the boundary; only Tree Quality
  Ultra/High; re-setting the option in-game loads correctly): an
  LOD-transition residency gap in the same family as the pop-in cluster —
  the far LOD is released before the near one is resident. The "second
  load works" detail says the data path is fine and the transition's
  ordering is not.
- **#2122** (blocky shadow flicker since 0.7.2): shadow-map tile behavior;
  the 0.7.2-era shadow changes (sun-shadow tile packing, pass
  restructure) are the diff window to audit.
- All three need a live title or a scoped source diff; none is fixable
  blind. #1601 (RT local shadows above "low") and #2448/#2471/#2586 are
  the same family with different triggers.

## Validation

Windows-target `cargo check --tests` and clippy on larp-gpu + larp-hle:
zero errors, zero new warnings (the 37 baseline warnings are all in files
this lane never touched). Workspace check runs to the known `apps/larp`
dxc step (sandbox-only gap; real Windows CI builds it). The larp-gpu unit
tests (catalog, mip-bias, created) execute on Windows CI. Local shell was
rebuilt from scratch this session (rustup 1.98.1 + mingw-w64 extracted
without root).
