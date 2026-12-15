//! The stages of a submission, in every build: what a long frame's
//! submissions stood in. The frame line says that a frame was long; the
//! fork's own hitch attribution says what the layer's places took of it;
//! this adds which stage of the submit path held the frame, said with the
//! fork's long-frame line (`host.rs` `Meter::frame`).
//!
//! Ported from larp-amd `hitch.rs` (GPL-3.0-or-later) in part: the
//! per-`What` accounting is not carried (this fork's `HITCH_US` set in
//! `host.rs` is finer and DLSS/Reflex-aware); only the stage tracking and
//! its text are, wired to this fork's `submitzones::Place` (the first 17
//! variants, in order, are the submission stages).

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// The stages of a submission (`crate::submitzones::Place`, `Host::submit`'s), by their number.
pub(crate) const STAGES: usize = 17;
const STAGE_NAMES: [&str; STAGES] = [
    "the submission lock",
    "planning the card's order",
    "blocked on flights",
    "the sweep",
    "making what waits",
    "asking the write watch",
    "the lists' steps (copies, refreshes, fills)",
    "the lists' preludes",
    "flushing copies",
    "snapshots",
    "sending pieces",
    "sending textures",
    "sending small buffers",
    "the card's copies before",
    "execute and signal",
    "after the send",
    "a waited-for submission",
];

/// Time in each stage, microseconds, and the longest stay; since the last present.
static STAGE_SPENT: [[AtomicU64; 2]; STAGES] = [const { [const { AtomicU64::new(0) }; 2] }; STAGES];

thread_local! {
    /// The stage this thread's submission is in, and since when.
    static STAGE: std::cell::Cell<Option<(usize, Instant)>> = const { std::cell::Cell::new(None) };
}

/// This thread's submission goes on to stage `next` (`crate::submitzones::to`);
/// the time in the stage before is noted. The frame line's "preparing
/// submissions" says that a submission took long; the stages say what of it did.
pub(crate) fn stage(next: usize) {
    let now = Instant::now();
    if let Some((was, since)) = STAGE.replace((next < STAGES).then_some((next, now))) {
        let us = now.duration_since(since).as_micros() as u64;
        STAGE_SPENT[was][0].fetch_add(us, Relaxed);
        STAGE_SPENT[was][1].fetch_max(us, Relaxed);
    }
}

/// This thread's submission has ended: its last stage is noted.
pub(crate) fn stage_end() {
    stage(usize::MAX);
}

/// The stages' sums since the last call, cleared by it.
pub(crate) fn take() -> [[u64; 2]; STAGES] {
    STAGE_SPENT.each_ref().map(|s| s.each_ref().map(|n| n.swap(0, Relaxed)))
}

/// The three stages of the frame's submissions that took longest, those of 1 ms and more.
pub(crate) fn stage_text(stages: &[[u64; 2]; STAGES]) -> String {
    use std::fmt::Write;
    let mut longest: Vec<usize> = (0..STAGES).filter(|&i| stages[i][0] >= 1000).collect();
    if longest.is_empty() {
        return String::new();
    }
    longest.sort_by_key(|&i| std::cmp::Reverse(stages[i][0]));
    let mut text = String::from("; of the submissions:");
    for (n, &i) in longest.iter().take(3).enumerate() {
        let comma = if n == 0 { "" } else { "," };
        let _ = write!(
            text,
            "{comma} {} {:.0} ms (longest {:.0})",
            STAGE_NAMES[i],
            stages[i][0] as f64 / 1000.0,
            stages[i][1] as f64 / 1000.0
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stages_are_said_longest_first_and_three_at_most() {
        let mut stages = [[0; 2]; STAGES];
        assert_eq!(stage_text(&stages), "");
        stages[6] = [50_000, 48_000];
        stages[5] = [9_000, 9_000];
        stages[14] = [2_000, 1_000];
        stages[9] = [1_500, 1_500];
        stages[0] = [900, 900];
        let text = stage_text(&stages);
        assert!(text.starts_with("; of the submissions: the lists' steps (copies, refreshes, fills) 50 ms (longest 48), asking"));
        assert!(text.contains("execute and signal 2 ms") && !text.contains("snapshots") && !text.contains("lock"));
    }

    #[test]
    fn take_clears_what_it_read() {
        STAGE_SPENT[0][0].store(1_500, Relaxed);
        let read = take();
        assert_eq!(read[0][0], 1_500);
        assert_eq!(STAGE_SPENT[0][0].load(Relaxed), 0);
    }
}
