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
//! Windows 10 1803 the timer is absent and the wait falls back to the old
//! sleep-then-spin path unchanged.
//!
//! Upstream: https://github.com/hrydgard/ppsspp

use std::cell::Cell;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HANDLE;

/// The scheduler quantum in ms as `timeGetDevCaps` reports it at most:
/// sleeps without a high-resolution timer overshoot by that much, so the
/// slices below stay under it and each part of the wait ends at its due
/// time, not at the next tick of a coarse timer.
const SCHEDULER_PERIOD_MS: u64 = 15;
/// One timer slice: below the quantum, so its due time is honored.
const TIMER_SLICE: Duration = Duration::from_millis(SCHEDULER_PERIOD_MS - 1);
/// The final spin: the timer wakes at its due time, but a ready thread
/// still yields to the scheduler before it runs.
const SPIN_TAIL: Duration = Duration::from_millis(1);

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
/// now). Returns false when the timer is gone or the wait failed; the
/// caller falls back to the coarse sleep.
fn timer_sleep(slice: Duration) -> bool {
    let h = sleep_timer();
    if h.is_null() {
        return false;
    }
    let due = -(slice.as_nanos() as i64 / 100);
    // SAFETY: the handle is the thread's own timer from `sleep_timer`;
    // a null routine makes the wait, not an APC; `fresume` false never
    // restores the machine from suspend.
    unsafe {
        if windows_sys::Win32::System::Threading::SetWaitableTimer(h, &due, 0, None, std::ptr::null(), 0) == 0
        {
            return false;
        }
        // INFINITE: the timer's due time, not a timeout, ends the wait.
        windows_sys::Win32::System::Threading::WaitForSingleObject(h, 0xFFFFFFFF) != 0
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
/// while the timer lives, coarse `thread::sleep` where it does not, the
/// last [`SPIN_TAIL`] spun to the deadline either way.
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
    if coarse > SPIN_TAIL {
        let _ = timer_sleep(coarse);
    }
    // The spin tail covers the timer's wake and the scheduler's last
    // quantum to the deadline, as before.
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}
