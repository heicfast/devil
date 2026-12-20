# Agent-1 bulk-mode session (Dec-17 slice continuation) — 2026-12-20

## Landed (4-commit stack, pushed; origin/main @ 8aa8cfe2+)

| Upstream | Fork | Notes |
|---|---|---|
| f226c2b9 | 562cfb48 (rebased SHA) | async close worker + CBV revalidation + driver logging — HEAVY adaptation: sweep() to single-`now` slab (Now.last_used stamped with host::moment()), 4-tuple cbv key kept, `unique` via HashSet, +10 manifest knobs, driver_labels graft beside fork's 4-arg vendor::init; xess-fg test row dropped (XeSS excluded surface) |
| ffcd228f | f83d749e (rebased SHA) | GPU-3 resolution-aware indirect::bound_split — production half clean (split_extent/split_texture/split_buffer/split_groups + indirect::active_parts + LARP_INDIRECT_ADAPTIVE_SPLIT/LARP_RT_PREBUILD_MEMO manifest rows) |
| — | 654a4264 (CI-red) | the 294efd7e-family test rows excised from ffcd228f's port (StagedMemo/StagedScope/TransientTableCache/epoch-Sent-API/records_eq_nonzero all belong to the deferred 294efd7e) |

All gates green per commit: cargo check (default + diagnostics) + clippy -D warnings + tests build, windows-gnu target.

## Deferred (documented in roadmap, precise continuation)

1. **294efd7e** (W2-2C single-flush CopyBatch/CardClock): 13 host.rs conflicts incl. two 7489L/781L monsters = test-mod drift + with_queue→queues[] API divergence on lane-M-family shapes.
2. **bd4b7c71** (W4-1B zero-alloc CompactTransientTableCache/StagedMemo/StagedScope): 10 conflicts incl. 2424L/1046L monsters — same drift class. **These two are PAIRED**: bd4b7c71 defines the Staged machinery whose test rows the CI-red commit dropped; port them together in a dedicated session and the rows return.
3. Then: fcdd0d9e → 8bd566ea (W4-2B) → 86f9bf32 (W4-3B) → ab4dbab6 (W4-6B) → Batch B (Tequila: 613d1d92/8df4d246/136d72fe/dd7dc806) → Batch C (graphics + 599d6c41 shader assets) → Batch D (manifest/build) → Batch E (launcher UI bulk + 13 locales).

## Race ledger (this session)

- A parallel agent1-session landed the Reflex arc (0e53bc9-split 4/5 + 12b43975) while I worked the f226-family; both stacks merged via three rebase rounds on the shared roadmap file (both sides' notes kept — no content lost, verified).
- The roadmap file (todo/agent/assigned-1.md) is a hot coordination artifact: every push collided; future sessions should commit it separately and rebase promptly.

## Validated

- larp-gpu lib: check clean (default + diagnostics features), clippy -D warnings clean, tests build clean — windows-gnu target, post-rebase final state.
