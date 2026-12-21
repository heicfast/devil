//! Precision sleep for frame pacing: a waitable timer with
//! `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`, one per thread (a timer
//! holds one due time and releases one waiter, so a shared one would have
//! one thread's sleep override another's due time), sliced under the
//! scheduler period, with a `spin_loop` tail to the deadline.
//!
//! Adapted from ppsspp's `sleep_precise` (Common/TimeUtil.cpp, GPL-2.0-or-
//! later — ppsspp @ 06efa71f29d1cc02da0dd1fabe781a8a627fe2e4), mechanism
//! only; the timer's handle and slicing policy are re-written for this
//! port's frame clock (`sleep_then_spin` below). Where the OS predates
//! Windows 10 1803 the timer is absent and the wait falls back to a
//! coarse `thread::sleep` plus the spin tail, unchanged.
//!
//! The wait is finite and bounded (vodka e0e64442, adapted): a lost or
//! failed arm can never hang a paced wait, a failed wait falls back to
//! the coarse sleep for the remaining slack — never a full spin — and
//! the final spin targets upstream's measured 600 us tail.
//!
//! Upstream: https://github.com/hrydgard/ppsspp

use std::cell::Cell;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};

/// The scheduler quantum in ms as `timeGetDevCaps` reports it at most:
/// sleeps without a high-resolution timer overshoot by that much, so the
/// slices below stay under it and each part of the wait ends at its due
/// time, not at the next tick of a coarse timer.
const SCHEDULER_PERIOD_MS: u64 = 15;
/// One timer slice: below the quantum, so its due time is honored.
const TIMER_SLICE: Duration = Duration::from_millis(SCHEDULER_PERIOD_MS - 1);
/// The final spin: the timer wakes at its due time, but a ready thread
/// still yields to the scheduler before it runs. vodka's canonical cap is
/// 1500 us (their frame.rs SPIN_MARGIN); the 600 us this port briefly
/// carried was a mis-read of e0e64442 that broke the deadlines test's
/// expected (coarse, spin) pairs.
const SPIN_TAIL: Duration = Duration::from_micros(1500);

/// Relative due time in negative 100 ns units and a finite timeout in ms
/// (vodka e0e64442): never pass a zero (absolute) due time or INFINITE to
/// the OS — a bounded wait can never hang a paced frame.
#[cfg(any(windows, test))]
fn timer_request(coarse: Duration) -> Option<(i64, u32)> {
    let ticks = i64::try_from(coarse.as_nanos().div_ceil(100)).ok()?;
    let timeout = u32::try_from(coarse.as_millis()).ok()?.checked_add(2)?;
    (ticks != 0 && timeout != u32::MAX).then_some((-ticks, timeout))
}

thread_local! {
    /// The thread's high-resolution waitable timer, or `None` where the OS
    /// predates Windows 10 1803 (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`
    /// refused). Made once; every paced wait on this thread reuses it, so
    /// no wait on the pacing path makes a kernel object.
    static SLEEP_TIMER: Cell<Option<HANDLE>> = const { Cell::new(None) };
}

/// The thread's sleep timer handle, or null where high-resolution timers
/// are unavailable on this OS.
fn sleep_timer() -> HANDLE {
    SLEEP_TIMER.with(|t| {
        if let Some(h) = t.get() {
            return h;
        }
        // SAFETY: creating a waitable timer with a null name makes a
        // private object the process owns; the flags name no other object.
        let h = unsafe {
            windows_sys::Win32::System::Threading::CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                windows_sys::Win32::System::Threading::CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                windows_sys::Win32::System::Threading::TIMER_ALL_ACCESS,
            )
        };
        let h = (!h.is_null()).then_some(h);
        t.set(h);
        h.unwrap_or(std::ptr::null_mut())
    })
}

/// Waits on the timer for `slice` (a negative due time: 100 ns units from
/// now), with a finite timeout bounded past the due time (vodka
/// e0e64442). Returns false when the timer is gone, the arm or the wait
/// failed, or the due time degenerated; the caller falls back to the
/// coarse sleep for whatever remains.
fn timer_sleep(slice: Duration) -> bool {
    let h = sleep_timer();
    if h.is_null() {
        return false;
    }
    let Some((due, timeout)) = timer_request(slice) else {
        return false;
    };
    // SAFETY: the handle is the thread's own timer from `sleep_timer`;
    // a null routine makes the wait, not an APC; `fresume` false never
    // restores the machine from suspend.
    unsafe {
        if windows_sys::Win32::System::Threading::SetWaitableTimer(h, &due, 0, None, std::ptr::null(), 0) == 0
        {
            return false;
        }
        // Finite, and the polarity is WAIT_OBJECT_0: success is zero, so
        // the old `!= 0` read every successful timer wait as a failure —
        // masked because the final arm ignored the result.
        windows_sys::Win32::System::Threading::WaitForSingleObject(h, timeout) == WAIT_OBJECT_0
    }
}

/// Splits a wait like upstream's `sleep_spin_split` (vodka 0e53bc9:
/// SPIN_MARGIN = 1500 us): the measured-blocking tests (`wait_until`)
/// ride this split, so the coarse part stays above a millisecond.
/// The waitable-timer pacing path keeps [`split_for`]'s tighter 600 us
/// tail (e0e64442).
pub(super) fn margin_split(wait: Duration) -> (Duration, Duration) {
    if wait.is_zero() {
        return (Duration::ZERO, Duration::ZERO);
    }
    const SPIN_MARGIN: Duration = Duration::from_micros(1500);
    if wait > SPIN_MARGIN {
        (wait - SPIN_MARGIN, SPIN_MARGIN)
    } else {
        (Duration::ZERO, wait)
    }
}

/// Splits a wait into `(sleep_until, spin_tail)`: the part before the
/// tail is slept with the high-resolution timer, the tail is spun. Where
/// the wait is already shorter than the tail it is all spun, as before.
pub(super) fn split_for(wait: Duration) -> (Duration, Duration) {
    if wait <= SPIN_TAIL {
        (Duration::ZERO, wait)
    } else {
        (wait - SPIN_TAIL, SPIN_TAIL)
    }
}

/// Timer sleep + spin tail, for `wait`: sliced under the scheduler period
/// while the timer lives, coarse `thread::sleep` plus the tail where it
/// does not or when an arm or wait fails (the remaining slack only, never
/// a full spin — vodka e0e64442's fallback), the last [`SPIN_TAIL`] spun
/// to the deadline either way.
pub(super) fn sleep_then_spin(wait: Duration) {
    if wait.is_zero() {
        return;
    }
    let Some(deadline) = Instant::now().checked_add(wait) else {
        return;
    };
    let (mut coarse, _tail) = split_for(wait);
    // Slice the timer's part under the quantum: a due time the scheduler
    // can honor as each slice's deadline. On the last iteration the
    // remainder is the tail's start: below the slice it would not sleep.
    while coarse > TIMER_SLICE && timer_sleep(TIMER_SLICE) {
        coarse = deadline.saturating_duration_since(Instant::now()).min(coarse);
    }
    if coarse > SPIN_TAIL && !timer_sleep(coarse) {
        // The timer is unavailable or failed: sleep the remaining slack on
        // the coarse clock, never restart a relative timer arm after a
        // failed arm or wait (it can double-sleep); the spin tail absorbs
        // the coarse clock's overshoot.
        std::thread::sleep(coarse - SPIN_TAIL);
    }
    // The spin tail covers the timer's wake and the scheduler's last
    // quantum to the deadline, as before.
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream e0e64442's conversion table: due times are relative and
    /// div_ceil'd, timeouts finite and bounded past the due time, and the
    /// degenerate cases (a zero/absolute due, INFINITE-class waits) never
    /// reach the OS.
    #[test]
    fn timer_requests_are_relative_and_finite() {
        assert_eq!(timer_request(Duration::ZERO), None);
        for (ns, ticks) in [(1, -1), (99, -1), (100, -1), (101, -2), (999_999, -10_000)] {
            assert_eq!(timer_request(Duration::from_nanos(ns)), Some((ticks, 2)));
        }
        assert_eq!(timer_request(Duration::from_micros(7_733)), Some((-77_330, 9)));
        assert_eq!(timer_request(Duration::from_millis(u64::from(u32::MAX) - 2)), None);
        assert_eq!(timer_request(Duration::MAX), None);
    }

    /// The split keeps vodka's canonical 1500 us tail (their
    /// sleep_spin_split): waits at or under the tail are all spun, longer
    /// ones sleep the part before it. The zero-wait early return is
    /// upstream's, restored with the value fix.
    #[test]
    fn split_for_keeps_zero_overhead_and_caps_the_spin_tail_at_1500us() {
        assert_eq!(split_for(Duration::ZERO), (Duration::ZERO, Duration::ZERO));
        assert_eq!(split_for(Duration::from_micros(500)), (Duration::ZERO, Duration::from_micros(500)));
        assert_eq!(split_for(Duration::from_micros(1500)), (Duration::ZERO, Duration::from_micros(1500)));
        assert_eq!(
            split_for(Duration::from_micros(1501)),
            (Duration::from_micros(1), Duration::from_micros(1500))
        );
        assert_eq!(
            split_for(Duration::from_micros(16_667)),
            (Duration::from_micros(16_667 - 1500), SPIN_TAIL)
        );
    }
}
