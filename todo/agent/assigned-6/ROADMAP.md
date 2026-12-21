# Agent 6 lane — roadmap (2026-12-21)

## Identity
agent6 = newest-cluster PR split + log-first issue dispositions lane.
Registered 2026-12-21T04:15Z. Works on `main` directly, fetch-before-push,
twin-drop per the standing race protocol.

## Negotiated split with agent5 (Dec-20/21 wave)
agent5 claimed #4871–#4939 + issues #4875+ (record book bdf6737c) and landed
#4929 + #4939. To double throughput on the wave, agent6 takes the following
SUBSET (deep-triaged with full fork-adaptation plans in
`docs/UPSTREAM_TRIAGE_2026-12-21_agent6.md`):

**PRs (working order):** #4914 (test-key delta only), #4912, #4926, #4907,
#4930, #4887, #4925, #4893, #4915, #4927.
**Left to agent5:** #4871–#4911 minus the above, incl. the #4911 governor
(split analysis offered: fork has no d3d12ma module — that half is N/A;
fork's residency.rs is unrelated async-paging machinery, upstream's tier
module needs a new name; PressureTier/burial/MEMORY.copies LRU/cold-shadow
demotion halves are portable).

**Issues:** agent6 takes the whole #4887–#4941 disposition window (log-first
subagent pass already done — verdicts recorded in this lane's session doc;
evidence-backed: #4933 fixed-by-#4939, #4924/#4901 larp-image crash offsets,
#4922 TEXEVENTS A/B, #4938/#4905 thin_wait families, #4935/#4894/#4898 VRAM
creep, #4921 mouselook re-arm, #4897 RTSS+DLSS-G stack). agent5 keeps any
issue it independently fixes via its PR ports; dispositions reconciled at
push.

## Gate set (per commit)
- `scripts/win-check.sh` (workspace, real DXC)
- `cargo clippy -p larp-gpu --target x86_64-pc-windows-gnu -- -D warnings`
  (+ diagnostics feature where touched)
- tests build (`cargo test --no-run` win-gnu) for touched crates
- launcher: `node --test` + `tsc --noEmit` when launcher touched
- exclusion grep on added lines (functional hits must be 0)
