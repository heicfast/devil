//! The stages of a submission, in every build: what a long frame's
//! submissions stood in. The frame line says that a frame was long; the
//! fork's own hitch attribution says what the layer's places took of it;
//! this adds which stage of the submit path held the frame, said with the
//! fork's long-frame line (`host.rs` `Meter::frame`).
//!
//! Ported from larp-amd `hitch.rs` (GPL-3.0-or-later): the stage tracking
//! and its text, wired to this fork's `submitzones::Place` (the first 17
//! variants, in order, are the submission stages), and the per-`What`
//! accounting — the threads' summed times (counts, total, longest) beside
//! the frame line's per-wait breakdown, which says how long each wait was
//! while this says how often and how long in all the threads did the
//! things that can hold a frame up.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// What a thread of the title's spent time with in the layer. The frame
/// line's `HITCH_US` slots say how long one wait was; these say how many
/// and how much in all, summed over the threads since the last present.
#[derive(Clone, Copy)]
#[repr(usize)]
pub(crate) enum What {
    /// A draw or dispatch waited for its pipeline.
    Pipeline,
    /// A buffer object's host copy made at its first use (its bytes go up).
    Uploaded,
    /// Another title buffer's host copy made at its first use.
    Copied,
    /// The texture thread's sends (copies made at their first use).
    Texture,
    /// A submission waited for earlier ones to land.
    Card,
    /// A submission was prepared.
    Prepared,
    /// The swap chain's `Present`.
    Present,
}

const KINDS: usize = 7;
const NAMES: [&str; KINDS] = [
    "waiting for pipelines",
    "making copies of buffer objects",
    "making copies of other buffers",
    "making textures",
    "waiting for earlier submissions",
    "preparing submissions",
    "in Present",
];

/// Per kind: times, microseconds summed, the longest; since the last present.
static SPENT: [[AtomicU64; 3]; KINDS] = [const { [const { AtomicU64::new(0) }; 3] }; KINDS];

/// `us` microseconds went into `what`, once.
pub(crate) fn note(what: What, us: u64) {
    let s = &SPENT[what as usize];
    s[0].fetch_add(1, Relaxed);
    s[1].fetch_add(us, Relaxed);
    s[2].fetch_max(us, Relaxed);
}

/// [`note`] of the time since `started`.
pub(crate) fn since(what: What, started: Instant) {
    note(what, started.elapsed().as_micros() as u64);
}

/// The kinds' sums since the last call, cleared by it.
pub(crate) fn take_spent() -> [[u64; 3]; KINDS] {
    SPENT.each_ref().map(|s| s.each_ref().map(|n| n.swap(0, Relaxed)))
}

/// The kinds of a long frame as text: what the threads' time went into,
/// summed (counts and longest), largest first; empty when nothing of the
/// layer's took a millisecond.
pub(crate) fn kinds_text(spent: &[[u64; 3]; KINDS]) -> String {
    use std::fmt::Write;
    let mut kinds: Vec<usize> = (0..KINDS).filter(|&i| spent[i][1] >= 1000).collect();
    if kinds.is_empty() {
        return String::new();
    }
    kinds.sort_by_key(|&i| std::cmp::Reverse(spent[i][1]));
    let mut text = String::from("; summed over the threads:");
    for (n, &i) in kinds.iter().enumerate() {
        let [times, all, longest] = spent[i];
        let comma = if n == 0 { "" } else { "," };
        let _ = write!(text, "{comma} {} {:.0} ms ({times} times, longest {:.0})", NAMES[i], all as f64 / 1000.0, longest as f64 / 1000.0);
    }
    text
}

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

    #[test]
    fn the_kinds_are_said_largest_first_and_only_over_a_millisecond() {
        assert_eq!(kinds_text(&take_spent()), "");
        let mut spent = [[0; 3]; KINDS];
        spent[What::Pipeline as usize] = [2, 40_000, 30_000];
        spent[What::Texture as usize] = [5, 70_000, 20_000];
        spent[What::Present as usize] = [1, 300, 300];
        let text = kinds_text(&spent);
        assert!(text.starts_with("; summed over the threads: making textures 70 ms (5 times, longest 20)"));
        assert!(text.contains("waiting for pipelines 40 ms (2 times, longest 30)"));
        assert!(!text.contains("in Present"));
    }

    #[test]
    fn note_counts_times_and_the_longest_of_a_kind() {
        let before = take_spent();
        note(What::Card, 100);
        note(What::Card, 300);
        let after = take_spent();
        let [times, all, longest] = after[What::Card as usize];
        assert_eq!((times, all, longest), (before[What::Card as usize][0] + 2, before[What::Card as usize][1] + 400, before[What::Card as usize][2].max(300)));
    }
}
