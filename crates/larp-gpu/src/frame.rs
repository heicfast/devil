//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

pub mod mip_limits;

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);

/// Hybrid sleep + spin tail wait; returns immediately when `wait` is zero.
/// The sleep is the high-resolution waitable-timer path of `sleep` (`frame/
/// sleep.rs`, adapted from ppsspp's `sleep_precise`): sliced under the
/// scheduler period where the OS gives a timer, the coarse `thread::sleep`
/// where it does not, a `spin_loop` tail either way.
mod sleep;

/// Hybrid sleep + spin tail wait; returns immediately when `wait` is zero.
fn sleep_then_spin(wait: Duration) {
    sleep::sleep_then_spin(wait);
}

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

// Change the cap and restart the clock under the same lock. A concurrent
// SetFrameIntervalX must not restore an interval chosen before an F10 edit.
#[derive(Default)]
struct FrameClock {
    timer: Option<Clock>,
    configured_fps: Option<u32>,
    live: Option<(Duration, u64)>,
    mip_sample: Option<mip_limits::Sample>,
}

static CLOCK: Mutex<FrameClock> = Mutex::new(FrameClock {
    timer: None,
    configured_fps: None,
    live: None,
    mip_sample: None,
});
static FRAME: AtomicU64 = AtomicU64::new(0);

/// Remember the effective setting at boot without starting the title's clock.
pub fn configure_fps(fps: Option<u32>) {
    clock().configured_fps = fps;
}

/// Apply a live F10 cap immediately, including the title's commit window.
pub fn apply_live_fps(fps: Option<u32>) {
    clock().apply(fps, None, current());
}

/// Returning to the title's own value still needs the brief commit
/// protection, but must not leave a configured cap behind.
pub fn restore_title_fps(fps: Option<u32>) {
    clock().apply(None, fps, current());
}

impl FrameClock {
    fn apply(&mut self, configured: Option<u32>, title: Option<u32>, frame: u64) {
        self.configured_fps = configured;
        let Some(fps) = configured.or(title).filter(|&f| f > 0) else {
            self.live = None;
            return;
        };
        let us = (1_000_000u64 + u64::from(fps) / 2) / u64::from(fps);
        let interval = Duration::from_micros(us);
        // The title reads the previous value just before committing the
        // changed settings block. Absorb stale requests for four frames (#219).
        self.live = Some((interval, frame.saturating_add(4)));
        self.restart(interval);
        tracing::info!(fps, ?interval, "frame interval: applied live frame_rate setting");
    }

    fn restart(&mut self, interval: Duration) {
        // A new interval starts from now, after the last tick handed out.
        let first = LAST.iter().map(|t| t.load(Ordering::Relaxed)).max().unwrap_or(0);
        self.timer = Some(Clock { start: Instant::now(), interval, first });
    }

    fn effective_interval_us(&self, asked_us: u32, frame: u64) -> Duration {
        if let Some((interval, until)) = self.live && frame <= until {
            return interval;
        }
        match asked_us {
            // Keep an explicit 25 FPS cap on a 30 Hz request (#2578).
            33_333 if self.configured_fps == Some(25) => Duration::from_millis(40),
            // Adapted from @Anon0ne's #1073. Series S can request 60 Hz for a
            // configured 40 FPS at boot and on later display commits (#1023).
            16_667 if self.configured_fps == Some(40) => Duration::from_micros(25_000),
            0 => SIXTIETH,
            us => Duration::from_micros(u64::from(us)),
        }
    }
}

fn clock() -> std::sync::MutexGuard<'static, FrameClock> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let interval = {
        let mut clock = clock();
        let interval = clock.effective_interval_us(length, current());
        clock.restart(interval);
        interval
    };
    tracing::info!(?interval, asked_us = length, "frame interval: asked by the title");
    S_OK
}

/// The clock's interval now (a sixtieth before the title set one).
fn clock_interval() -> Duration {
    clock().timer.as_ref().map_or(SIXTIETH, |c| c.interval)
}

// When the last frame began, for even pacing ([`even_pacing`]).
static LAST_BEGIN: Mutex<Option<Instant>> = Mutex::new(None);

/// `LARP_EVEN_PACING=1`: a frame begins one interval after the last one
/// began, or at once when late — never sooner, to catch up (the grid's
/// short catch-up frames after a stall show as judder under frame
/// generation). Ported from iceboerg00/larp-amd `frame.rs` (GPL-3.0-or-
/// later, same family) and VGLALALA/vodka-rdna#7 by lalatarkas, which cites
/// LarpCity d61fde2856d0 / Zelbrad VIda-LARP 6426a77.
fn even_pacing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_EVEN_PACING").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!(
                "frame pacing: even (a frame begins one interval after the last, never sooner to catch up)"
            );
        }
        on
    })
}

/// How long until the even target for this frame's begin: one interval
/// after the last begin, at once when there was none, never negative.
fn paced_wait(begun: Option<Instant>, interval: Duration, now: Instant) -> Duration {
    begun.map_or(Duration::ZERO, |b| (b + interval).saturating_duration_since(now))
}

/// The begin to remember: the even target when it was kept (the sleep's
/// few hundred microseconds over do not add up), moved to now when late
/// (a real stall rebases instead of chasing the grid).
fn even_deadline(begun: Option<Instant>, interval: Duration, now: Instant) -> Instant {
    let target = begun.map_or(now, |b| b + interval);
    if now.saturating_duration_since(target) < Duration::from_millis(2) {
        target
    } else {
        now
    }
}

// The title can request 16,667 us even with a higher frame_rate override.
// Measure host headroom without changing its settings or simulation step.
// Only full waits are synthetic. Polls keep their original timeout and
// TOKEN_ON_TIMEOUT behavior, and a successful wait still consumes one tick.
#[cfg(feature = "replay")]
fn diagnostic_wait(unpaced: bool, blocking: bool, wait: Duration) -> Duration {
    if unpaced && blocking { Duration::ZERO } else { wait }
}

#[cfg(feature = "replay")]
fn unpaced() -> bool {
    static ACTIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ACTIVE.get_or_init(|| {
        let active = std::env::var("LARP_REPLAY_UNPACED").as_deref() == Ok("1");
        if active {
            tracing::warn!("CPU diagnostic: bypassing blocking frame-event waits, title simulation unchanged");
        }
        active
    })
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// How long the title has presented its world continuously, excluding
/// menus and loading: presents advancing [`current`] with no gap over two
/// seconds of no advance. Upstream vodka tracks the draws themselves for
/// this (draw.rs's `WorldDraws`); the advisor's stamp gate only needs the
/// duration, so this fork gates on the presenting streak.
pub fn world_drawn_for() -> Option<std::time::Duration> {
    struct Streak {
        frame: u64,
        started: Option<std::time::Instant>,
        last: Option<std::time::Instant>,
    }
    static STREAK: std::sync::Mutex<Streak> =
        std::sync::Mutex::new(Streak { frame: 0, started: None, last: None });
    let mut g = STREAK.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    let frame = current();
    if frame != g.frame {
        g.frame = frame;
        g.last = Some(now);
        g.started.get_or_insert(now);
    } else if g.last.is_some_and(|at| now.duration_since(at) >= std::time::Duration::from_secs(2)) {
        g.started = None;
        g.last = None;
    }
    g.started.map(|at| now.duration_since(at))
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on (an event happens once per tick: a wait woken a little early must not
/// let the next one end on the same tick), and how long until it.
fn next_tick(kind: u32) -> (u64, Duration) {
    let mut clock = clock();
    let c = clock.timer.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: SIXTIETH,
        first: 0,
    });
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval.as_nanos().max(1);
    let tick =
        (c.first + (elapsed / interval + 1) as u64).max(last(kind).load(Ordering::Relaxed) + 1);
    let at = u128::from(tick - c.first) * interval;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
    )
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    larp_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    let interval = clock_interval();
    // A poll: its time is up before the clock's next tick can come.
    let poll = limit < interval;
    let _timed = crate::framewaits::call(if poll {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // Even pacing (`LARP_EVEN_PACING=1`) replaces the origin wait's grid with
    // the last begin plus one interval: on the grid a late frame is followed
    // by one begun at once to catch up (presents 14 ms apart after 45 ms ones
    // at a 33 ms cap), which frame generation shows as a judder.
    let even = origin && even_pacing() && limit >= interval;
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    if even {
        let begun = *LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
        wait = paced_wait(begun, interval, Instant::now());
    } else if limit >= wait
        && tick > last(kind).load(Ordering::Relaxed) + 1
    {
        tick -= 1;
        wait = Duration::ZERO;
    }
    #[cfg(feature = "replay")]
    let wait = diagnostic_wait(unpaced(), !poll, wait);
    let wait_us = wait.min(limit).as_micros() as u64;
    crate::framewaits::slept(wait_us);
    crate::host::note_hitch_us(crate::host::HITCH_FRAME_WAIT, wait_us);
    let hr = if wait > limit {
        sleep_then_spin(limit);
        TIMEOUT
    } else {
        sleep_then_spin(wait);
        last(kind).fetch_max(tick, Ordering::Relaxed);
        if even {
            let now = Instant::now();
            let mut begun = LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
            *begun = Some(even_deadline(*begun, interval, now));
        }
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        larp_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::cardmem::pressure_tick(frame);
        mip_limits::frame();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept, so none are returned.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "replay")]
    #[test]
    fn unpaced_probe_leaves_poll_timeouts_and_normal_waits_alone() {
        for wait in [Duration::ZERO, Duration::from_nanos(100), SIXTIETH, Duration::from_secs(2)] {
            assert_eq!(diagnostic_wait(false, false, wait), wait);
            assert_eq!(diagnostic_wait(false, true, wait), wait);
            assert_eq!(diagnostic_wait(true, false, wait), wait);
            assert_eq!(diagnostic_wait(true, true, wait), Duration::ZERO);
        }
    }

    #[test]
    fn even_pacing_waits_one_interval_after_the_last_begin_and_never_catches_up() {
        let t = Instant::now();
        let third = Duration::from_millis(33);
        // The first begin is at once; later ones one interval after the last.
        assert_eq!(paced_wait(None, third, t), Duration::ZERO);
        assert_eq!(paced_wait(Some(t), third, t), third);
        assert_eq!(paced_wait(Some(t), third, t + Duration::from_millis(10)), Duration::from_millis(23));
        // A frame late by more than an interval begins at once, not sooner.
        assert_eq!(paced_wait(Some(t), third, t + Duration::from_millis(40)), Duration::ZERO);
    }

    #[test]
    fn even_pacing_deadline_keeps_the_grid_on_wake_error_and_rebases_on_stalls() {
        let t = Instant::now();
        let third = Duration::from_millis(33);
        // No begin yet: the deadline is now.
        assert_eq!(even_deadline(None, third, t), t);
        // A few hundred microseconds of sleep overshoot keep the grid target.
        assert_eq!(
            even_deadline(Some(t), third, t + third + Duration::from_micros(400)),
            t + third
        );
        // A real stall (late past the 2 ms band) rebases to now.
        let late = t + third + Duration::from_millis(24);
        assert_eq!(even_deadline(Some(t), third, late), late);
        // And the next frame paces from the rebased begin.
        assert_eq!(even_deadline(Some(late), third, late + third), late + third);
    }

    #[test]
    fn sleep_split_keeps_zero_overhead_and_bounded_spin_tail() {
        assert_eq!(sleep::split_for(Duration::ZERO), (Duration::ZERO, Duration::ZERO));
        assert_eq!(
            sleep::split_for(Duration::from_micros(500)),
            (Duration::ZERO, Duration::from_micros(500))
        );
        assert_eq!(
            sleep::split_for(Duration::from_millis(1)),
            (Duration::ZERO, Duration::from_millis(1))
        );
        assert_eq!(
            sleep::split_for(Duration::from_micros(1500)),
            (Duration::from_micros(500), Duration::from_millis(1))
        );
        assert_eq!(
            sleep::split_for(SIXTIETH),
            (Duration::from_micros(16_667 - 1_000), Duration::from_millis(1))
        );

        let t0 = Instant::now();
        sleep_then_spin(Duration::ZERO);
        assert!(t0.elapsed() < Duration::from_millis(5));

        sleep_then_spin(Duration::MAX);
    }

    #[test]
    fn live_fps_override_absorbs_stale_title_set_interval_during_commit() {
        let mut clock = FrameClock::default();
        clock.apply(Some(60), None, 100);
        assert_eq!(clock.effective_interval_us(33_333, 100), SIXTIETH);
        clock.apply(Some(30), None, 100);
        assert_eq!(clock.effective_interval_us(16_667, 104), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(25_000, 105), Duration::from_millis(25));
    }

    #[test]
    fn configured_25_corrects_the_30_fps_request_only() {
        let clock = FrameClock {
            configured_fps: Some(25),
            ..Default::default()
        };
        let cap = Duration::from_millis(40);
        assert_eq!(clock.effective_interval_us(33_333, 0), cap);
        assert_eq!(clock.effective_interval_us(33_333, 200), cap);
        assert_eq!(clock.effective_interval_us(0, 1), SIXTIETH);
        for us in [16_667, 25_000, 33_332, 33_334, 40_000, 50_000] {
            let asked = Duration::from_micros(u64::from(us));
            assert_eq!(clock.effective_interval_us(us, 100), asked);
        }
        for configured_fps in [None, Some(20), Some(24), Some(26), Some(30), Some(60)] {
            let clock = FrameClock {
                configured_fps,
                ..Default::default()
            };
            let asked = Duration::from_micros(33_333);
            assert_eq!(clock.effective_interval_us(33_333, 0), asked);
        }
    }

    #[test]
    fn live_25_survives_a_late_display_commit_until_changed_or_cleared() {
        let mut clock = FrameClock::default();
        let cap = Duration::from_millis(40);
        let asked = Duration::from_micros(33_333);
        clock.apply(Some(25), None, 100);
        assert_eq!(clock.effective_interval_us(16_667, 104), cap);
        assert_eq!(clock.effective_interval_us(33_333, 105), cap);
        clock.apply(Some(60), None, 200);
        assert_eq!(clock.effective_interval_us(33_333, 204), SIXTIETH);
        assert_eq!(clock.effective_interval_us(33_333, 205), asked);
        clock.apply(Some(25), None, 300);
        clock.apply(None, None, 301);
        assert_eq!(clock.effective_interval_us(33_333, 301), asked);
    }

    #[test]
    fn configured_40_corrects_only_the_reported_interval_at_boot_and_later() {
        let clock = FrameClock { configured_fps: Some(40), ..Default::default() };
        assert!(clock.timer.is_none());
        assert_eq!(clock.effective_interval_us(16_667, 0), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(0, 1), SIXTIETH);
        for us in [8_333, 16_666, 20_000, 25_000, 33_333, 50_000] {
            assert_eq!(clock.effective_interval_us(us, 100), Duration::from_micros(u64::from(us)));
        }
        assert_eq!(clock.effective_interval_us(16_667, 200), Duration::from_millis(25));
        for configured_fps in [None, Some(0), Some(20), Some(30), Some(45), Some(60)] {
            let clock = FrameClock { configured_fps, ..Default::default() };
            assert_eq!(clock.effective_interval_us(16_667, 0), SIXTIETH);
        }
    }

    #[test]
    fn live_40_survives_display_commits_until_changed_or_cleared() {
        let mut clock = FrameClock::default();
        clock.apply(Some(40), None, 100);
        assert_eq!(clock.timer.as_ref().unwrap().interval, Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(33_333, 104), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(33_333, 105), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(16_667, 200), Duration::from_millis(25));
        clock.apply(Some(60), None, 201);
        assert_eq!(clock.effective_interval_us(25_000, 201), SIXTIETH);
        assert_eq!(clock.effective_interval_us(16_667, 300), SIXTIETH);
        clock.apply(Some(40), None, 301);
        clock.apply(None, None, 302);
        assert_eq!(clock.effective_interval_us(16_667, 302), SIXTIETH);
        clock.apply(Some(40), None, 303);
        clock.apply(None, Some(40), 304);
        assert_eq!(clock.effective_interval_us(16_667, 304), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(16_667, 309), SIXTIETH);
    }
}
