# Perf-class open-issue sweep — session 30 (2026-12-17)

108 open non-PR issues swept; **63 perf-class**; **16 already covered** by
the fork's fixes/dispositions; **47 genuinely remaining (42
Windows-actionable, 5 Linux/Proton out of scope)**. Ranked
crash/freeze > memory > low-FPS > glitch; letters = shared root cause.

## Fixed this session
- **#3802 class (#3166/#3594/#3783)** — the 20,000-record pool: ported
  upstream PR #3802 (40,000 records + graceful full). `1204bc8`.
- **#3825 / #3829** — the 0.7.7.0 staged shader-replace fault (wide
  bytes flattened over the portable copies): refused at load, both
  heaps; translations run correct. `51664d7`.
- **#3817** — the corrupt-cache crash's diagnosable half: a listed
  creation failing now names its key and the cache-clear path. `47bf609`.
  (The null read itself needs the reporter's cache file; every
  deserialize path is verified bounds-checked.)
- **#3823** — the RR fallback log spam (60/frame): count-gated. `8489ec3`.

## Dispositioned (no new work)
- **#3703/#3736** (8 GB OOM at world transitions): covered by the
  absorbed #3688/#3686/#3687/#3680/#3569 wave; the 0.7.7 on-hardware
  retest stays queued. The blob-writer `no_room` and compaction
  "moves refused for room" paths are graceful (drop/recompile, not crash).
- AMD-only reports (#3814 RX 9070, #3704/#3718/#3655/#3621/#3647/#3787):
  out of the fork's platform scope.

## The remaining Windows-actionable queue (for the next lanes)
- **Group A crash/hang**: #3701 (LUT barrier TDR, barriers.rs), #3639
  (ExecuteIndirect 0x887A0006, indirect.rs), #3817's residual null
  (needs the reporter's cache), #3826-class script crashes.
- **Group D FG pacing**: #3743 (log attached; the #3691 redesign
  queued), #3803/#3671 (stutter in new areas), #3681 (HAGS gate).
- **Group F streaming**: #3759 (3 s texture pauses, mips.rs), #3761
  (launcher exposure of LARP_DEFER_LISTS/LARP_COMPACT_TEXTURES).
- **Group H DLSS-FG artifacts**: #3767 (thin geometry), #3778 (foliage
  linger at 3x), #3770 (flicker above 30 fps caps), #3713 (preset M
  trail), dlssfg.rs/dlss.rs.
- **Group I**: #3823's residual cause (why the G-buffer pass stops
  matching after a while — the pass key or depth requirement drifts).
- **Group K**: #3769 (late-onset texture flicker, texture_at_cache).
- **Group M**: #3658 (Optimus black sun / blocky sun shadows).
- **Group N**: #3678 (vehicle black square), #3800 (backbuffer extent).
- **Group J**: #3757 (indoor tone-map, hdr.rs — the doc-22 P1 family).
