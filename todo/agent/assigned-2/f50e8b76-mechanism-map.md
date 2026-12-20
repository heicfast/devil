# f50e8b76 mechanism map — draw-side port status (agent2, day-2 lane)

Upstream: `f50e8b76` perf(gpu) "eliminate Lists draw/bind/descriptor CPU
bottlenecks" (Dec-18 CET, day-2 slice). Our draw.rs diverges too far for a
cherry-pick; the port proceeds mechanism by mechanism. Full mechanism
inventory and per-anchor analysis live in this lane's session history;
this file records the state machine for the next taker.

## Landed (waves 1–2.5, commits f998771f + wave-2 + wave-2.5)

| Mechanism | State | Notes |
|---|---|---|
| M1 indirect_epoch gating on stores||replaced | LANDED | bind/dispatch/dispatch_mesh/execute_indirect; our twin_versioning block untouched |
| M9 DrawFlags on State | LANDED | 4-flag subset (promoted_stage_cache, bundle_runs, bundle_subranges, array_views); upstream's bundle_record_cache/transient_mode/cbv_scratch_reuse ride unported chains |
| M5 one-call copy_bundle + slot_meta/shifts_held | LANDED | CopyDescriptors(Simple) direct shadow->visible; copy_slot #[allow(dead_code)]; slot_meta/shifts_held dead-coded with Wave-3 pointers |
| M8 indirect Shadow Arc pins on State | LANDED | Memo::take_indirect + IndirectPin/IndirectShadow; monolith-preserving (mid-function failure paths drop pins — matches() re-validates); stage::seq() substitutes upstream's buffer_seq() |
| M2a PromotedStageCache decoupling + MaybeUninit PendingStage | LANDED | tracks_indirect_epoch |= Cbv|Srv; SETS 128; entry copies prefix in finish(); new table-only survival test |
| M3a PromotedTake::Direct(Box<View>) | LANDED | Single Box::new at promoted_take boundary; stage::Got stays UNBOXED by documented fork decision (clippy::result_large_err waiver comment in stage.rs ~1755) — upstream boxes both, fork keeps Got inline |
| M3b Constant-direct in list_entry | LANDED | Our 2-tuple Constants::At resolved via single()+raw_at (upstream uses table_raw_at 3-tuple, absent here) |
| M4a AtomicPtr<Page> Table + AtomicU8 flags | LANDED | ptrs+pages dual array, init_page cold path, Acquire-load hot path; quick_meta_enabled + entry_turn DIRECT as AtomicU8 (2=on/1=off/0=init); sweep/line iterate .pages; test literals -> Table::new() |

## Deferred (with reasons and unblock conditions)

| Mechanism | Blocker | Unblock |
|---|---|---|
| M2b BundleRecordCache decoupling + read_bundle_records_uninit + BUNDLE_SETS 64 | upstream 5ebf5bc6 never ported (no FlatBundleCache/BundleRecordCache/bundle_scope here; 8f400a64 is BLOCKED on the same chain) | port 5ebf5bc6 first, fold M2b's BundleRecordScope in from the start |
| M4b fused stage::probe_or_take (promoted_table_view_slot_inner + list_entry) + quick_meta un-deadcode | needs: un-deadcode stage::quick_meta (stage.rs ~1560, W4-1A landed it dead-coded), delete upstream's staged_memo lines (we never had StagedMemo), keep our counters (inc_promoted_table_srv/UAV_STAGE_FAILED/note_shape_mismatch/array_view), adapt upstream's try_quick closure to our Seen::ready signature (returns Option<Lasts>, takes &mut self) | standalone after M3a/M3b (now landed); highest remaining perf item of this commit |
| M6 FedTableSrvCache 2-way set-associative | upstream 5ebf5bc6 introduced the direct-mapped base; ours is a FastMap with list-lifetime invalidation (different semantics) | fresh-adapt the final design against our call sites (promoted_table_view_slot_inner raw-buffer fast path) or port with 5ebf5bc6 |
| M7 Sent SOA (SentSlot + valid bitmask + ConstWords) | no external blocker — self-contained; upstream's update/finish/sync_epochs hunks have no anchors here (ae5890b5's dirty/epochs model never ported and in nobody's queue) | port the partial SOA (begin/forget/at/set/constants vs our Had model at draw.rs ~4249-4425); skip update/finish/sync_epochs/visited/dirty; upstream's sent_soa test ports minus update() calls |
| TableSnapshot uninit conversions (descriptor.rs read_records_handles_uninit wiring into draw.rs capture) | W4-1B BLOCKED-DEPS chain (f226c2b9 -> 294efd7e -> ffcd228f -> bd4b7c71+fcdd0e), same ledger as agent1's todo | after that chain; our TableSnapshot::capture uses a per-entry closure — different design, do not half-port |

## Key symbol translations (upstream -> ours)

- `stage::buffer_seq()` -> `stage::seq()` (8df4d246 unported)
- `stage::published()` -> absent (3f1f5ef0 unported); our PromotedStageEpoch has 9 fields, no `published` — sync_epoch compares the 8 non-indirect ones
- `table_raw_at`/`Constants::At(buffer, offset, lease)` -> our `Constants::At(buffer, offset)` via `self.single()` + `host.raw_at()`
- upstream `StagedMemo`/`staged_memo` -> does not exist here; DELETE those lines in any M4b port
- upstream `BundleRecordCache`/`FlatBundleCache`/`bundle_scope`/`read_bundle_records` -> absent (5ebf5bc6)
- upstream `quick_meta` draw-side wiring -> our stage.rs quick_meta landed dead-coded by d51a5a57 (W4-1A), un-deadcode in M4b
- our `promoted_table_view_slot` is split wrapper + `_inner` with fork-only taken_srv_cache/regions::in_taken overlay — M4b must keep those
- our fed_table_srv_cache: FastMap<(usize, u64, u32), (u32, u32)> — M6 adaptation point

## Non-goals (upstream content NOT in our tree, by fork decision or exclusion)

- stage::Got boxing: fork waiver (alloc-on-bind-path decision), documented in stage.rs
- WaitOnAddress net-zero family (2f5b0885+66c336ae+eb0b597f): feature+revert, skip whole
- Zero excluded tokens in the whole commit (verified by grep over the full diff)
