# AGENT-4 PROGRESS — v0.7.7 perf wave (2026-12-21) running ledger

Format: upstream SHA → fork SHA, status, kept/dropped, validation, UTC time.
Merges serialize on main; research parallelizes. Other lanes: check
roadmap.md before touching any listed SHA.

Baseline: fork main @ a7dc9b30 (agent1-P2's DRED/warm-start/launcher
batches). Upstream @ da4549a7 (v0.8.1). Gap map:
`docs/UPSTREAM_GAP_2026-12-21.md`. Toolchain rebuilt post-recycle per
AGENT_RECORD_BOOK recipe (rust 1.98.1 + mingw posix unsuffixed + DXC
1.8.2502 at work/dxc). Baseline workspace win-gnu check GREEN.

## Ledger

| Upstream | Status | Fork SHA | Kept / Dropped | Validation | UTC |
|---|---|---|---|---|---|
