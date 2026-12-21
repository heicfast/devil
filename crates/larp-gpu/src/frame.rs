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

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

mod framepace;
pub mod mip_limits;

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Only this event is the blocking flip before Present. Later kinds
/// share its clock slot but must never feed the adaptive controller.
const FLIP: u32 = 2;
const EVENT_KINDS: usize = 3;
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

/// Measure actual blocking against the original target, including coarse
/// overshoot (vodka 0e53bc9): the coarse slice comes from the fork's
/// high-resolution `sleep` module (`split_for`), the spin tail either way.
fn wait_until(deadline: Instant, mut now: impl FnMut() -> Instant, sleep: impl FnOnce(Duration)) -> (Duration, Duration) {
    let began = now();
    let (coarse, _) = sleep::margin_split(deadline.saturating_duration_since(began));
    if !coarse.is_zero() {
        sleep(coarse);
    }
    let mut end = began;
    if end < deadline {
        end = now();
        while end < deadline {
            std::hint::spin_loop();
            end = now();
        }
    }
    (end.saturating_duration_since(began), end.saturating_duration_since(deadline))
}

#[derive(Clone, Copy)]
struct Clock {
    start: Instant,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

/// Mip streaming samples the shared cap. Each event tracks its own phase
/// (vodka d6d5bbf9): event clocks start together and share an interval, but
/// a missed blocking wait can shift one clock — the flip clock's rebase
/// never moves the origin's.
struct Timer {
    generation: u64,
    interval: Duration,
    clocks: [Clock; EVENT_KINDS],
    // A restart drops the old history. A flip still waiting on that cap
    // can finish without publishing its release into the new controller.
    pacer: Option<Arc<Mutex<framepace::Pacer>>>,
}

impl Timer {
    fn new(start: Instant, interval: Duration, first: u64) -> Self {
        Self { generation: 0, interval, clocks: [Clock { start, first }; EVENT_KINDS], pacer: None }
    }

    fn flip_pacer(
        &mut self, kind: u32, plan: &Plan, pacing: Pacing, generating: bool,
    ) -> Option<Arc<Mutex<framepace::Pacer>>> {
        // Generation owns presentation pacing. Discard the old controller
        // even on a poll, without disturbing any in-flight wait or native tick.
        if kind == FLIP && generating {
            self.pacer = None;
            return None;
        }
        if kind != FLIP || plan.poll || plan.hr != S_OK {
            return None;
        }
        if !pacing.adaptive || pacing.replay {
            self.pacer = None;
            return None;
        }
        Some(Arc::clone(self.pacer.get_or_insert_with(Default::default)))
    }
}

/// A live F10 cap and the commit window that protects it.
#[derive(Clone, Copy)]
struct Live {
    interval: Duration,
    /// The last frame of the window.
    until: u64,
    /// The interval before the change: the stale value the title may still
    /// ask for in the window. `None` when no clock ran yet.
    stale: Option<Duration>,
}

// Change the cap and restart the clock under the same lock. A concurrent
// SetFrameIntervalX must not restore an interval chosen before an F10 edit.
#[derive(Default)]
struct FrameClock {
    timer: Option<Timer>,
    /// The last completed tick per event, serialized with cap changes by CLOCK.
    last: [u64; EVENT_KINDS],
    configured_fps: Option<u32>,
    live: Option<Live>,
    mip_sample: Option<mip_limits::Sample>,
}

static CLOCK: Mutex<FrameClock> = Mutex::new(FrameClock {
    timer: None,
    last: [0; EVENT_KINDS],
    configured_fps: None,
    live: None,
    mip_sample: None,
});
static FRAME: AtomicU64 = AtomicU64::new(0);
static INTERVAL_US: AtomicU32 = AtomicU32::new(0);

/// Effective base interval at the last wait, or zero before the first wait
/// (vodka 15449c1f): the Reflex Streamline limit reads it.
pub(crate) fn interval_us() -> u32 {
    INTERVAL_US.load(Ordering::Relaxed)
}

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

/// Turn adaptive flip pacing on or off while the title runs. The next
/// blocking flip drops the learned pace when off, and learns afresh once on.
pub fn set_frame_pacing(on: bool) {
    framepace::set(on);
}

/// Whether the next blocking flip may be paced adaptively.
pub fn frame_pacing() -> bool {
    framepace::enabled()
}

impl FrameClock {
    fn timer_at(&mut self, now: Instant) -> &mut Timer {
        self.timer.get_or_insert_with(|| Timer::new(now, SIXTIETH, 0))
    }

    fn apply(&mut self, configured: Option<u32>, title: Option<u32>, frame: u64) {
        self.configured_fps = configured;
        let Some(fps) = configured.or(title).filter(|&f| f > 0) else {
            self.live = None;
            return;
        };
        let interval = interval_of(fps);
        // The title reads the previous value just before committing the
        // changed settings block. Absorb stale requests for four frames (#219).
        let stale = self.timer.as_ref().map(|timer| timer.interval);
        self.live = Some(Live { interval, until: frame.saturating_add(4), stale });
        self.restart(interval);
        tracing::info!(fps, ?interval, "frame interval: applied live frame_rate setting");
    }

    fn restart(&mut self, interval: Duration) {
        // A new interval starts from now, after the last tick handed out.
        let first = self.last.iter().copied().max().unwrap_or(0);
        let mut timer = Timer::new(Instant::now(), interval, first);
        timer.generation = self.timer.as_ref().map_or(0, |old| old.generation.wrapping_add(1));
        self.timer = Some(timer);
    }

    fn complete(&mut self, index: usize, generation: u64, plan: &Plan, arrival: Instant) {
        let Some(timer) = &mut self.timer else { return };
        if timer.generation != generation {
            return;
        }
        timer.clocks[index].finish_hold(plan, arrival);
        self.last[index] = self.last[index].max(plan.tick);
    }

    fn apply_title_interval(&mut self, asked_us: u32, frame: u64) -> Duration {
        let interval = self.effective_interval_us(asked_us, frame);
        if self.timer.as_ref().is_none_or(|timer| timer.interval != interval) {
            self.restart(interval);
        }
        interval
    }

    fn effective_interval_us(&self, asked_us: u32, frame: u64) -> Duration {
        if let Some(live) = self.live && frame <= live.until {
            // Absorb every request in the window (#219). Under a cap above 60
            // (120) alone, a slower request that is neither the previous value
            // nor the title's 60 Hz commit (a 30 FPS cutscene right after
            // choosing 120) is the title's own; caps up to 60 keep the rule.
            let asked = Duration::from_micros(u64::from(asked_us));
            let own = live.interval < SIXTIETH
                && asked > live.interval
                && asked_us != 16_667
                && live.stale.is_some_and(|old| old != asked);
            if !own {
                return live.interval;
            }
        }
        // Keep an explicit 25 FPS cap on a 30 Hz request (#2578). Adapted from
        // @Anon0ne's #1073. The title can request 60 Hz at boot and on later
        // display commits (#1023) when configured with a cap it does not map
        // itself (e.g. 40, > 60, or a custom LARP_FRAME_RATE such as 36). Keep
        // the configured cap instead of falling back to 60.
        match (asked_us, self.configured_fps) {
            // (#4953/#2578) a 25 FPS cap corrects a 30 Hz request (40 ms);
            // as in vodka's #1073, only a cap above 60 replaces the title's
            // 60 Hz commit — every other request passes through untouched
            // (the `asked` passthrough the configured_25 loop asserts).
            (33_333, Some(25)) => Duration::from_millis(40),
            // (#4953) every configured non-60 cap replaces the title's 60 Hz
            // commit with the cap's interval (25 -> 40 ms); 60 stays 60.
            (16_667, Some(fps)) if fps > 0 && fps != 60 => interval_of(fps),
            (0, _) => SIXTIETH,
            (us, _) => Duration::from_micros(u64::from(us)),
        }
    }
}

/// The interval of a cap of `fps` frames a second (> 0), rounded to the
/// nearest microsecond: 8_333 at 120.
fn interval_of(fps: u32) -> Duration {
    Duration::from_micros((1_000_000u64 + u64::from(fps) / 2) / u64::from(fps))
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
    let interval = clock().apply_title_interval(length, current());
    tracing::info!(?interval, asked_us = length, "frame interval: asked by the title");
    S_OK
}

// When the last frame began, for even pacing ([`even_pacing`]).
static LAST_BEGIN: Mutex<Option<Instant>> = Mutex::new(None);

/// `LARP_EVEN_PACING=1`: a frame begins one interval after the last one
/// began, or at once when late — never sooner, to catch up (the grid's
/// short catch-up frames after a stall show as judder under frame
/// generation). Ported from iceboerg00/larp-amd `frame.rs` (GPL-3.0-or-
/// later, same family) and VGLALALA/vodka-rdna#7 by lalatarkas, which cites
/// LarpCity d61fde2856d0 / Zelbrad VIda-LARP 6426a77.
/// `LARP_FRAME_CATCH_UP=1` (vodka 218c3543, adapted): a poll may take the
/// latest passed tick once, skipping the backlog. By default even a missed
/// tick requires enough time to reach the next one.
fn parse_catch_up(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "1")
}

fn catch_up() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        let enabled = parse_catch_up(std::env::var("LARP_FRAME_CATCH_UP").ok().as_deref());
        if enabled {
            tracing::info!("frame pacing: LARP_FRAME_CATCH_UP=1, short waits can take the latest missed tick");
        }
        enabled
    })
}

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

fn opt_in(value: Option<&str>) -> bool {
    value.is_some_and(|s| {
        let s = s.trim();
        s == "1" || s.eq_ignore_ascii_case("on") || s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("yes")
    })
}

fn parse_flip_rebase(value: Option<&str>) -> bool {
    !value.is_some_and(|v| {
        let v = v.trim();
        v == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("no")
    })
}

/// `LARP_FLIP_REBASE` (vodka d6d5bbf9, from recompdev/tequila cbae3eddce,
/// GPL-3.0): a late flip wait returns at once and the next tick is a full
/// interval away, instead of the fixed grid's short catch-up frame. Default
/// on; explicit opt-out.
fn flip_rebase() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| parse_flip_rebase(std::env::var("LARP_FLIP_REBASE").ok().as_deref()))
}

#[derive(Clone, Copy)]
struct Pacing {
    replay: bool,
    rebase: bool,
    catch_up: bool,
    adaptive: bool,
}

#[derive(Debug)]
struct Plan {
    tick: u64,
    poll: bool,
    hr: HRESULT,
    target: Duration,
    planned: Duration,
    /// Portion of the planned wait added by the adaptive pacer.
    extra: Duration,
}

/// The host uses the same frame-wait total for hitch reports and Reflex.
/// LARP_FRAME_FLIP_CAP_ONLY=trace attributes each nonzero contribution
/// without changing that total. With 1, only a successful blocking flip
/// supplies evidence of a cap. Neither mode changes a wait or a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CapEvents {
    All,
    Trace,
    FlipOnly,
}

impl CapEvents {
    fn parse(value: Option<&str>) -> Self {
        if opt_in(value) {
            Self::FlipOnly
        } else if value.is_some_and(|s| s.trim().eq_ignore_ascii_case("trace")) {
            Self::Trace
        } else {
            Self::All
        }
    }

    fn current() -> Self {
        static MODE: std::sync::OnceLock<CapEvents> = std::sync::OnceLock::new();
        *MODE.get_or_init(|| {
            let mode = Self::parse(std::env::var("LARP_FRAME_FLIP_CAP_ONLY").ok().as_deref());
            if mode != Self::All {
                tracing::info!(?mode, "frame pacing: native cap wait attribution");
            }
            mode
        })
    }

    fn credit(self, kind: u32, plan: &Plan, native_us: u64) -> u64 {
        if self == Self::FlipOnly && (kind != FLIP || plan.poll || plan.hr != S_OK) {
            0
        } else {
            native_us
        }
    }
}

impl Plan {
    /// Reflex interprets this as evidence of a native cap. For an extended
    /// wait, only count blocking before the original deadline. Preemption
    /// can consume that entire wait, and oversleep belongs to the hold.
    fn cap_wait_us(&self, blocked: Duration, late: Duration) -> u64 {
        let native = if self.extra.is_zero() {
            blocked
        } else {
            blocked.saturating_sub(late).saturating_sub(self.extra)
        };
        native.as_micros() as u64
    }

    // Use measured blocking, including oversleep, never the requested extension.
    fn wait_parts_us(&self, blocked: Duration, late: Duration) -> (u64, u64) {
        let native = self.cap_wait_us(blocked, late);
        (native, (blocked.as_micros() as u64).saturating_sub(native))
    }

    fn report_cap_wait(&self, kind: u32, blocked: Duration, late: Duration) {
        let (native_us, adaptive_us) = self.wait_parts_us(blocked, late);
        crate::host::note_hitch_us(crate::host::HITCH_ADAPTIVE_WAIT, adaptive_us);
        if native_us == 0 {
            return;
        }
        let mode = CapEvents::current();
        let credited_us = mode.credit(kind, self, native_us);
        crate::host::note_hitch_us(crate::host::HITCH_FRAME_WAIT, credited_us);
        if mode == CapEvents::Trace {
            tracing::info!(
                kind, poll = self.poll, hr = self.hr, tick = self.tick, frame_before = current(),
                blocked_us = blocked.as_micros() as u64, late_us = late.as_micros() as u64,
                extra_us = self.extra.as_micros() as u64, native_us,
                flip_only_us = CapEvents::FlipOnly.credit(kind, self, native_us),
                "frame pacing: native cap contribution"
            );
        }
    }

    // Keep the arrival/release pair private to this flip. Never wait on
    // another caller or hold CLOCK over a sleep, Reflex call or log.
    fn sample<'a>(
        &mut self, pacer: Option<&'a Mutex<framepace::Pacer>>, now: Instant, interval_us: u32, limit: Duration,
    ) -> Option<std::sync::MutexGuard<'a, framepace::Pacer>> {
        let mut pacer = pacer?.try_lock().ok()?;
        if let Some(hold) = pacer.arrived(now, interval_us) {
            self.hold(hold, limit);
        }
        Some(pacer)
    }

    /// The clock has already chosen the tick, HRESULT and any rebase.
    /// Only extend a successful wait, up to the caller's original deadline.
    /// Keep the target relative to the clock start captured *before* rebase.
    fn hold(&mut self, requested: Duration, limit: Duration) {
        let extra = requested.min(limit).saturating_sub(self.planned);
        if let Some(target) = self.target.checked_add(extra) {
            self.target = target;
            self.planned += extra;
            self.extra += extra;
        }
    }
}

fn plan(elapsed: Duration, interval: Duration, first: u64, last: u64, limit: Duration, pacing: Pacing) -> Option<Plan> {
    let period = interval.as_nanos().max(1);
    let poll = limit < interval;
    let after = last.checked_add(1)?;
    let next = first.checked_add(u64::try_from(elapsed.as_nanos() / period).ok()?)?.checked_add(1)?.max(after);
    let at = u128::from(next - first).checked_mul(period)?;
    let remaining = at.saturating_sub(elapsed.as_nanos());
    // The catch-up relaxation (`LARP_FRAME_CATCH_UP=1`, vodka 218c3543
    // adapted): a poll may take the latest passed tick once, skipping the
    // backlog, where the default needs enough time to reach the next one.
    let (tick, hr, planned) = if next > after && (pacing.catch_up || limit.as_nanos() >= remaining) {
        (next - 1, S_OK, Duration::ZERO)
    } else if pacing.replay && !poll {
        (next, S_OK, Duration::ZERO)
    } else if remaining > limit.as_nanos() {
        (next, TIMEOUT, limit)
    } else {
        (next, S_OK, Duration::from_nanos(u64::try_from(remaining).ok()?))
    };
    Some(Plan { tick, poll, hr, target: elapsed.checked_add(planned)?, planned, extra: Duration::ZERO })
}

impl Clock {
    /// Move only this wait's rebase to the held deadline. A concurrent
    /// wait may already have rebased the same event again.
    fn finish_hold(&mut self, plan: &Plan, arrival: Instant) {
        if !plan.extra.is_zero() && self.first == plan.tick && self.start == arrival
            && let Some(release) = arrival.checked_add(plan.extra)
        {
            self.start = release;
        }
    }

    /// A late frame returns immediately, then the next tick is a full
    /// interval away (vodka d6d5bbf9, adapted from recompdev/tequila
    /// cbae3eddce, GPL-3.0). Outside unpaced replay, only the missed-tick
    /// branch succeeds with zero wait; poll and time-out never rebase.
    fn plan_with_rebase(
        &mut self, now: Instant, interval: Duration, last: u64, limit: Duration, pacing: Pacing,
    ) -> Plan {
        let elapsed = now.saturating_duration_since(self.start);
        let Some(p) = plan(elapsed, interval, self.first, last, limit, pacing) else {
            return Plan {
                tick: last, poll: limit < interval, hr: TIMEOUT, target: elapsed,
                planned: Duration::ZERO, extra: Duration::ZERO,
            };
        };
        if pacing.rebase && !pacing.replay && !p.poll && p.hr == S_OK && p.planned.is_zero() {
            self.start = now;
            self.first = p.tick;
        }
        p
    }
}

fn issues_token(kind: u32, hr: HRESULT, flags: u32) -> bool {
    kind == ORIGIN && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0)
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
    let limit = Duration::from_millis(u64::from(timeout_ms));
    #[cfg(feature = "replay")]
    let replay = unpaced();
    #[cfg(not(feature = "replay"))]
    let replay = false;
    let pacing = Pacing {
        replay,
        rebase: flip_rebase(),
        catch_up: catch_up(),
        adaptive: kind == FLIP && !replay && framepace::enabled(),
    };
    let index = (kind as usize).min(EVENT_KINDS - 1);
    let (start, interval, generation, mut plan, now, pacer) = {
        let mut clock = clock();
        let now = Instant::now();
        let previous = clock.last[index];
        let timer = clock.timer_at(now);
        let interval = timer.interval;
        let c = &mut timer.clocks[index];
        let start = c.start;
        let plan = c.plan_with_rebase(now, interval, previous, limit, pacing);
        let pacer = timer.flip_pacer(
            kind, &plan, pacing, kind == FLIP && crate::dlssfg::generated_each() != 0,
        );
        (start, interval, timer.generation, plan, now, pacer)
    };
    let interval_us = interval.as_micros().min(u128::from(u32::MAX)) as u32;
    INTERVAL_US.store(interval_us, Ordering::Relaxed);
    let sample = plan.sample(pacer.as_deref(), now, interval_us, limit);
    let Plan { poll, mut hr, mut target, mut planned, .. } = plan;
    let _timed = crate::framewaits::call(if poll {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // Even pacing (`LARP_EVEN_PACING=1`) replaces the origin wait's grid with
    // the last begin plus one interval: on the grid a late frame is followed
    // by one begun at once to catch up (presents 14 ms apart after 45 ms ones
    // at a 33 ms cap), which frame generation shows as a judder.
    let even = kind == ORIGIN && even_pacing() && limit >= interval;
    if even {
        let begun = *LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
        planned = paced_wait(begun, interval, Instant::now());
        target = Instant::now().saturating_duration_since(start) + planned;
        hr = if planned > limit { TIMEOUT } else { S_OK };
    }
    let (blocked, late) = if planned.is_zero() {
        (Duration::ZERO, Duration::ZERO)
    } else if let Some(deadline) = start.checked_add(target) {
        // A blocking non-origin wait is the pace point: the frame's
        // submission ends here, before the card is waited on (vodka
        // d6d5bbf9).
        if kind != ORIGIN && !poll {
            crate::reflex::submit_end_before_pace();
        }
        wait_until(deadline, Instant::now, sleep_then_spin)
    } else {
        hr = TIMEOUT;
        (Duration::ZERO, Duration::ZERO)
    };
    if hr == S_OK {
        if let Some(mut pacer) = sample {
            pacer.released(Instant::now());
        }
        clock().complete(index, generation, &plan, now);
        if even {
            let now = Instant::now();
            let mut begun = LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
            *begun = Some(even_deadline(*begun, interval, now));
        }
    }
    let wait_us = blocked.as_micros() as u64;
    crate::framewaits::slept(wait_us);
    plan.report_cap_wait(kind, blocked, late);
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait_us);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if issues_token(kind, hr, flags) {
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
        tick = plan.tick,
        planned_us = planned.as_micros() as u64,
        blocked_us = wait_us,
        late_us = late.as_micros() as u64,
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

/// Tests only: frames begun, as the frames of frame waits that ended.
#[cfg(test)]
pub(crate) fn advance_frames(by: u64) {
    FRAME.fetch_add(by, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACED: Pacing = Pacing { replay: false, rebase: true, catch_up: false, adaptive: false };
    const ADAPTIVE: Pacing = Pacing { adaptive: true, ..PACED };

    /// Complete a flip at its planned deadline without changing global clocks.
    fn flip(timer: &mut Timer, now: Instant, last: u64, limit: Duration, pacing: Pacing) -> Plan {
        flip_with_generation(timer, now, last, limit, pacing, false)
    }

    fn flip_with_generation(timer: &mut Timer, now: Instant, last: u64, limit: Duration, pacing: Pacing, generating: bool) -> Plan {
        let c = &mut timer.clocks[FLIP as usize];
        let start = c.start;
        let mut p = c.plan_with_rebase(now, timer.interval, last, limit, pacing);
        let pacer = timer.flip_pacer(FLIP, &p, pacing, generating);
        let interval_us = timer.interval.as_micros() as u32;
        if let Some(mut sample) = p.sample(pacer.as_deref(), now, interval_us, limit) {
            let release = start + p.target;
            assert_eq!(release, now + p.planned);
            assert!(release <= now + limit);
            sample.released(release);
        }
        timer.clocks[FLIP as usize].finish_hold(&p, now);
        p
    }

    #[test]
    fn disabled_pacing_matches_the_original_event_clock() {
        let ms = Duration::from_millis;
        let start = Instant::now();
        for value in [None, Some("0"), Some("off"), Some("invalid")] {
            for rebase in [true, false] {
                let mut timer = Timer::new(start, SIXTIETH, 0);
                let mut original = timer.clocks[FLIP as usize];
                let mut last = 0;
                for i in 1..=200 {
                    let now = start + ms(i * 27 + (i % 2) * 9);
                    let limit = ms([0, 5, 17, 100][i as usize % 4]);
                    let base = Pacing { rebase, catch_up: i % 3 == 0, ..PACED };
                    let pacing = Pacing { adaptive: framepace::parse(value), ..base };
                    let p = flip(&mut timer, now, last, limit, pacing);
                    let expected = original.plan_with_rebase(now, SIXTIETH, last, limit, base);
                    assert_eq!((p.tick, p.poll, p.hr, p.target, p.planned),
                        (expected.tick, expected.poll, expected.hr, expected.target, expected.planned));
                    let c = timer.clocks[FLIP as usize];
                    assert_eq!((c.start, c.first), (original.start, original.first));
                    assert!(timer.pacer.is_none());
                    if p.hr == S_OK {
                        last = p.tick;
                    }
                }
            }
        }
    }

    #[test]
    fn only_successful_blocking_flips_sample_the_pacer() {
        let ms = Duration::from_millis;
        let mut timer = Timer::new(Instant::now(), ms(10), 0);
        for (kind, elapsed, last, limit, pacing) in [
            (ORIGIN, 1, 0, 10, ADAPTIVE),
            (1, 19, 0, 10, ADAPTIVE), // vblank
            (3, 19, 0, 10, ADAPTIVE), // shares the flip slot
            (FLIP, 19, 0, 0, Pacing { catch_up: true, ..ADAPTIVE }),
            (FLIP, 19, 0, 1, ADAPTIVE), // successful short poll
            (FLIP, 1, 2, 10, ADAPTIVE), // blocking time-out
            (FLIP, 1, 0, 10, Pacing { replay: true, ..ADAPTIVE }),
            (FLIP, 19, 0, 10, Pacing { replay: true, ..ADAPTIVE }),
        ] {
            let p = plan(ms(elapsed), timer.interval, 0, last, ms(limit), pacing).unwrap();
            assert!(timer.flip_pacer(kind, &p, pacing, false).is_none());
            assert!(timer.pacer.is_none());
        }
        for t in [1, 19] {
            let p = plan(ms(t), timer.interval, 0, 0, ms(10), ADAPTIVE).unwrap();
            assert!(timer.flip_pacer(FLIP, &p, ADAPTIVE, false).is_some());
        }
    }

    /// Adapted from #2566's live switch test. A disabled policy drops the
    /// history even when a caller still owns the previous flip.
    #[test]
    fn disabling_and_reenabling_starts_unheld() {
        let mut now = Instant::now();
        let mut timer = Timer::new(now, SIXTIETH, 0);
        let mut last = 0;
        let mut frames = |timer: &mut Timer, pacing, count| {
            let mut wait = Duration::ZERO;
            for _ in 0..count {
                now += Duration::from_millis(31);
                let p = flip(timer, now, last, Duration::from_millis(50), pacing);
                last = p.tick;
                wait = p.planned;
                now += wait;
            }
            wait
        };
        assert_eq!(frames(&mut timer, ADAPTIVE, 20), Duration::ZERO);
        assert_eq!(frames(&mut timer, ADAPTIVE, 20), Duration::from_micros(930));
        let old = timer.pacer.clone().unwrap();
        let mut old_sample = old.lock().unwrap();
        // A second caller cannot disturb the in-flight sample or wait on
        // its lock. The native clock still serves the event.
        assert_eq!(frames(&mut timer, ADAPTIVE, 1), Duration::ZERO);
        assert_eq!(frames(&mut timer, PACED, 1), Duration::ZERO);
        assert!(timer.pacer.is_none());
        assert_eq!(frames(&mut timer, ADAPTIVE, 20), Duration::ZERO);
        assert!(!Arc::ptr_eq(&old, timer.pacer.as_ref().unwrap()));
        old_sample.released(timer.clocks[FLIP as usize].start);
        assert_eq!(frames(&mut timer, ADAPTIVE, 20), Duration::from_micros(930));
    }

    #[test]
    fn generation_suspends_only_adaptive_holds_and_restarts_learning() {
        let mut now = Instant::now();
        let mut timer = Timer::new(now, SIXTIETH, 0);
        let mut last = 0;
        let ms = Duration::from_millis;
        let mut step = |timer: &mut Timer, gap, generating| {
            now += ms(gap);
            let p = flip_with_generation(timer, now, last, ms(60), ADAPTIVE, generating);
            last = p.tick;
            now += p.planned;
            p
        };
        for _ in 0..40 {
            step(&mut timer, 31, false);
        }
        assert!(!step(&mut timer, 31, false).extra.is_zero());
        let old = timer.pacer.clone().unwrap();
        assert_eq!(step(&mut timer, 31, true).planned, Duration::ZERO);
        assert!(timer.pacer.is_none());
        let native = step(&mut timer, 2, true);
        assert!(native.planned > Duration::ZERO && native.extra.is_zero());
        for _ in 0..30 {
            assert!(step(&mut timer, 20, false).extra.is_zero());
        }
        assert!(!Arc::ptr_eq(&old, timer.pacer.as_ref().unwrap()));
        for _ in 0..5 {
            step(&mut timer, 20, false);
        }
        assert_eq!(step(&mut timer, 20, false).extra, Duration::from_micros(600));
    }

    #[test]
    fn only_an_effective_cap_change_discards_the_flip_history() {
        let start = Instant::now();
        let mut clock = FrameClock::default();
        let timer = clock.timer_at(start);
        let mut now = start;
        let mut tick = 0;
        for _ in 0..40 {
            now += Duration::from_millis(31);
            let p = flip(timer, now, tick, SIXTIETH, ADAPTIVE);
            tick = p.tick;
            now += p.planned;
        }
        let old = timer.pacer.clone().unwrap();
        let mut pending = old.lock().unwrap();
        assert!(pending.arrived(now + SIXTIETH, 16_667).unwrap() > Duration::ZERO);
        assert_eq!(clock.apply_title_interval(16_667, 40), SIXTIETH);
        assert!(Arc::ptr_eq(&old, clock.timer.as_ref().unwrap().pacer.as_ref().unwrap()));
        for (frame, cap) in [(41, 33_333), (42, 16_667)] {
            clock.apply_title_interval(cap, frame);
            assert!(clock.timer.as_ref().unwrap().pacer.is_none());
        }
        let timer = clock.timer_at(now);
        let c = timer.clocks[FLIP as usize];
        let resumed = c.start + Duration::from_millis(18);
        let p = flip(timer, resumed, c.first, SIXTIETH, ADAPTIVE);
        assert_eq!(p.planned, Duration::ZERO);
        pending.released(now + Duration::from_millis(32));
        let p = flip(timer, resumed + Duration::from_millis(18), p.tick, SIXTIETH, ADAPTIVE);
        assert_eq!(p.planned, Duration::ZERO);
        clock.apply(Some(40), None, 43);
        assert!(clock.timer.as_ref().unwrap().pacer.is_none());
    }

    #[test]
    fn adaptive_hold_does_not_count_as_a_native_cap_wait_for_reflex() {
        let ms = Duration::from_millis;
        let mut missed = plan(ms(29), ms(10), 0, 0, ms(12), ADAPTIVE).unwrap();
        assert_eq!((missed.hr, missed.planned), (S_OK, Duration::ZERO));
        missed.hold(ms(4), ms(12));
        // Even a hold above both Reflex cap thresholds, with oversleep, is uncapped.
        assert_eq!(missed.planned, ms(4));
        assert_eq!(missed.wait_parts_us(ms(5), ms(1)), (0, 5_000));
        let mut early = plan(ms(7), ms(10), 0, 0, ms(12), ADAPTIVE).unwrap();
        assert_eq!(early.wait_parts_us(ms(4), ms(1)), (4_000, 0));
        early.hold(ms(8), ms(12));
        // One millisecond of preemption leaves two of the original three to block.
        assert_eq!(early.wait_parts_us(ms(8), ms(1)), (2_000, 6_000));
    }

    #[test]
    fn flip_only_cap_attribution_is_independent_of_the_timer_and_pacer() {
        use CapEvents::*;
        for value in [None, Some("0"), Some("off"), Some(""), Some("unknown")] {
            assert_eq!(CapEvents::parse(value), All);
        }
        assert_eq!(CapEvents::parse(Some("Trace ")), Trace);
        assert_eq!(CapEvents::parse(Some("1")), FlipOnly);
        let ms = Duration::from_millis;
        for policy in [PACED, ADAPTIVE] {
            let native = plan(ms(7), ms(10), 0, 0, ms(10), policy).unwrap();
            let poll = plan(ms(7), ms(10), 0, 0, ms(3), policy).unwrap();
            let timeout = plan(ms(1), ms(10), 0, 2, ms(10), policy).unwrap();
            assert_eq!((native.hr, native.poll), (S_OK, false));
            assert_eq!((poll.hr, poll.poll), (S_OK, true));
            assert_eq!((timeout.hr, timeout.poll), (TIMEOUT, false));
            for p in [&native, &poll, &timeout] {
                let us = p.cap_wait_us(p.planned, Duration::ZERO);
                assert!(us >= 2_000);
                for kind in [ORIGIN, 1, FLIP, 3, u32::MAX] {
                    assert_eq!(All.credit(kind, p, us), us);
                    assert_eq!(Trace.credit(kind, p, us), us);
                    let expected = if kind == FLIP && !p.poll && p.hr == S_OK { us } else { 0 };
                    assert_eq!(FlipOnly.credit(kind, p, us), expected);
                }
            }
        }
    }

    #[test]
    fn extended_flips_can_still_contain_native_cap_time() {
        let us = Duration::from_micros;
        // A fast producer reaches the blocking flip 3 ms before a native
        // tick. A longer hold does not erase that part of the wait.
        let mut p = plan(us(5_333), us(8_333), 0, 0, us(30_000), ADAPTIVE).unwrap();
        p.hold(us(20_000), us(30_000));
        assert_eq!((p.planned, p.extra), (us(20_000), us(17_000)));
        for (blocked, late, native) in [(20_500, 500, 3_000), (19_400, 400, 2_000), (16_000, 0, 0)] {
            let measured = p.cap_wait_us(us(blocked), us(late));
            for mode in [CapEvents::All, CapEvents::Trace, CapEvents::FlipOnly] {
                assert_eq!(mode.credit(FLIP, &p, measured), native);
            }
        }
    }

    #[test]
    fn in_flight_flip_cannot_publish_across_a_cap_restart() {
        let ms = Duration::from_millis;
        let index = FLIP as usize;
        let mut clock = FrameClock::default();
        let start = Instant::now();
        let timer = clock.timer_at(start);
        let generation = timer.generation;
        let now = start + ms(91);
        let mut pending = timer.clocks[index].plan_with_rebase(now, SIXTIETH, 0, ms(20), ADAPTIVE);
        pending.hold(ms(5), ms(20));
        assert_eq!(pending.tick, 5);
        clock.restart(ms(10));
        let timer = clock.timer.as_mut().unwrap();
        let current = timer.generation;
        let arrival = timer.clocks[index].start + ms(1);
        let next = timer.clocks[index].plan_with_rebase(arrival, ms(10), 0, ms(10), PACED);
        clock.complete(index, current, &next, arrival);
        assert_eq!(clock.last[index], 1);
        clock.complete(index, generation, &pending, now);
        assert_eq!(clock.last[index], 1);
    }

    #[test]
    fn a_hold_respects_the_original_timeout_tick_and_rebase() {
        let ms = Duration::from_millis;
        let start = Instant::now();
        for rebase in [true, false] {
            let mut clock = FrameClock { timer: Some(Timer::new(start, ms(10), 0)), ..Default::default() };
            let index = FLIP as usize;
            let c = &mut clock.timer_at(start).clocks[index];
            let now = start + ms(29);
            let mut p = c.plan_with_rebase(now, ms(10), 0, ms(12), Pacing { rebase, ..ADAPTIVE });
            assert_eq!(p.planned, Duration::ZERO);
            p.hold(ms(40), ms(12));
            assert_eq!((p.tick, p.hr, p.planned, start + p.target), (2, S_OK, ms(12), now + ms(12)));
            let release = now + p.planned;
            clock.complete(index, 0, &p, now);
            let c = &mut clock.timer_at(release).clocks[index];
            assert_eq!((c.first, c.start), if rebase { (2, release) } else { (0, start) });
            if rebase {
                let next = c.plan_with_rebase(release + ms(2), ms(10), p.tick, ms(10), PACED);
                assert_eq!((next.tick, next.planned, c.start + next.target), (3, ms(8), release + ms(10)));
            }
            // A caller preempted between planning and sleeping has only
            // three milliseconds left, including the spin tail.
            let time = std::cell::Cell::new(now + ms(9));
            let (blocked, late) = wait_until(start + p.target, || {
                let t = time.get();
                time.set(t + Duration::from_micros(1));
                t
            }, |d| time.set(time.get() + d));
            assert_eq!((blocked, late), (ms(3), Duration::ZERO));
        }
        let mut p = plan(ms(1), ms(10), 0, 0, ms(10), ADAPTIVE).unwrap();
        p.hold(ms(2), ms(10)); // never shorten the title's own wait
        assert_eq!((p.planned, p.target), (ms(9), ms(10)));
    }

    #[test]
    fn alternating_producer_times_converge_without_drift() {
        let ms = Duration::from_millis;
        let start = Instant::now();
        let mut timer = Timer::new(start, SIXTIETH, 0);
        let (mut took, mut released, mut last) = (start, start, 0);
        let mut gaps = Vec::new();
        // The next frame is produced while submit processes this one. An
        // 18/36 ms producer averages 27 ms, with 12 ms of submit work.
        for i in 0..2_400 {
            took = released.max(took + ms([18, 36][i % 2]));
            let now = took + ms(12);
            let p = flip(&mut timer, now, last, ms(100), ADAPTIVE);
            assert_eq!(p.hr, S_OK);
            last = p.tick;
            let next = now + p.planned;
            gaps.push((next - released).as_micros() as u32);
            released = next;
        }
        assert_eq!(&gaps[1..5], &[36_000, 18_000, 36_000, 18_000]);
        for window in gaps[300..].chunks_exact(300) {
            let mean = window.iter().sum::<u32>() / window.len() as u32;
            let mut steps: Vec<_> = window.windows(2).map(|w| w[0].abs_diff(w[1])).collect();
            steps.sort_unstable();
            let p95 = steps[steps.len() * 95 / 100];
            assert!((27_000..28_350).contains(&mean), "mean {mean} us");
            assert!(p95 < 4_000, "p95 {p95} us");
            let worst = *steps.last().unwrap();
            assert!(worst < 10_000, "worst step {worst} us");
        }
    }

    #[test]
    fn deadlines_survive_preemption_and_coarse_overshoot() {
        let epoch = Instant::now();
        let us = Duration::from_micros;
        for (limit, delay, blocked, hr) in [
            (16000, 0, 8000, S_OK), (16000, 2000, 6000, S_OK), (16000, 6900, 1100, S_OK),
            (16000, 10000, 0, S_OK), (3000, 1000, 2000, TIMEOUT), (3000, 9000, 0, TIMEOUT),
            (8000, 0, 8000, S_OK),
        ] {
            let p = plan(us(8000), us(16000), 0, 0, us(limit), PACED).unwrap();
            assert_eq!(p.hr, hr);
            let now = std::cell::Cell::new(epoch + us(8000 + delay));
            let (actual, late) = wait_until(epoch + p.target, || {
                let t = now.get();
                now.set(t + us(1));
                t
            }, |d| now.set(now.get() + d));
            assert_eq!(actual, us(blocked));
            assert_eq!(late, us(delay).saturating_sub(p.planned));
        }
        let time = std::cell::Cell::new(epoch);
        assert_eq!(wait_until(epoch + us(8000), || time.get(), |d| time.set(epoch + d + us(2000))),
            (us(8500), us(500)));
    }

    #[test]
    fn polls_catch_up_replay_and_tokens() {
        let ms = Duration::from_millis;
        let check = |t, last, limit, replay| {
            let p = plan(ms(t), ms(10), 0, last, ms(limit), Pacing { replay, ..PACED }).unwrap();
            (p.tick, p.hr, p.poll, p.planned)
        };
        assert_eq!(check(19, 0, 0, true), (2, TIMEOUT, true, ms(0)));
        assert_eq!(check(19, 0, 1, false), (1, S_OK, true, ms(0)));
        assert_eq!(check(97, 0, 10, true), (9, S_OK, false, ms(0)));
        assert_eq!(check(1, 2, 10, false), (3, TIMEOUT, false, ms(10)));
        assert_eq!(check(1, 2, 10, true), (3, S_OK, false, ms(0)));
        assert_eq!(check(1, 2, 29, false), (3, S_OK, false, ms(29)));
        assert!(issues_token(ORIGIN, S_OK, 0));
        assert!(!issues_token(ORIGIN, TIMEOUT, 0));
        assert!(issues_token(ORIGIN, TIMEOUT, TOKEN_ON_TIMEOUT));
        assert!(!issues_token(1, S_OK, TOKEN_ON_TIMEOUT));
        assert!(plan(ms(1), ms(1), u64::MAX, 0, ms(1), PACED).is_none());
        assert!(plan(ms(1), ms(1), 0, u64::MAX, ms(1), PACED).is_none());
    }

    #[test]
    fn missed_ticks_with_short_timeouts_require_explicit_opt_in() {
        let ms = Duration::from_millis;
        for (value, enabled) in [
            (None, false), (Some("0"), false), (Some("true"), false), (Some(""), false),
            (Some("1"), true), (Some(" 1 "), true),
        ] {
            let pacing = Pacing { catch_up: parse_catch_up(value), ..PACED };
            for (t, limit, replay) in [(19, 0, false), (19, 0, true), (12, 5, false)] {
                let p = plan(ms(t), ms(10), 0, 0, ms(limit), Pacing { replay, ..pacing }).unwrap();
                assert!(p.poll);
                if enabled {
                    assert_eq!((p.tick, p.hr, p.planned, p.target), (1, S_OK, ms(0), ms(t)));
                } else {
                    assert_eq!((p.tick, p.hr, p.planned, p.target), (2, TIMEOUT, ms(limit), ms(t + limit)));
                }
            }
        }
    }

    #[test]
    fn catch_up_skips_backlog_once_and_keeps_flip_rebase_independent() {
        let ms = Duration::from_millis;
        let start = Instant::now();
        let late = start + ms(97);
        let pacing = Pacing { catch_up: true, ..PACED };
        let mut timer = Timer::new(start, ms(10), 12);
        let origin = &mut timer.clocks[ORIGIN as usize];
        let p = origin.plan_with_rebase(late, ms(10), 15, ms(0), pacing);
        assert_eq!((p.tick, p.hr, p.planned), (21, S_OK, ms(0)));
        assert_eq!((origin.start, origin.first), (start, 12));
        let poll = origin.plan_with_rebase(late, ms(10), p.tick, ms(0), pacing);
        assert_eq!(poll.hr, TIMEOUT);
        let next = origin.plan_with_rebase(late, ms(10), p.tick, ms(10), pacing);
        assert_eq!((next.tick, next.hr, next.planned), (22, S_OK, ms(3)));

        let flip = &mut timer.clocks[2];
        let p = flip.plan_with_rebase(late, ms(10), 15, ms(10), pacing);
        assert_eq!((p.tick, p.hr, p.planned), (21, S_OK, ms(0)));
        assert_eq!((flip.start, flip.first), (late, 21));
        let next = flip.plan_with_rebase(late, ms(10), p.tick, ms(10), pacing);
        assert_eq!((next.tick, next.hr, next.planned), (22, S_OK, ms(10)));
    }

    #[test]
    fn caps_stay_on_the_original_phase() {
        for hz in [30, 40, 60, 120, 240] {
            let interval = Duration::from_micros((1_000_000 + hz / 2) / hz);
            for i in 0..500 {
                let p = plan(interval * i + Duration::from_micros(300), interval, 12, 12 + u64::from(i), interval, PACED).unwrap();
                assert_eq!((p.hr, p.target, p.tick), (S_OK, interval * (i + 1), 13 + u64::from(i)));
            }
        }
    }

    fn interval_of(fps: u32) -> Duration {
        Duration::from_micros((1_000_000 + u64::from(fps) / 2) / u64::from(fps))
    }

    #[test]
    fn parse_flip_rebase_defaults_on_except_explicit_opt_out() {
        assert!(parse_flip_rebase(None));
        for value in ["1", "on", "true", "", "unknown"] {
            assert!(parse_flip_rebase(Some(value)), "{value:?}");
        }
        for value in ["0", "off", "OFF", "false", "FALSE", " off "] {
            assert!(!parse_flip_rebase(Some(value)), "{value:?}");
        }
    }

    #[test]
    fn opt_in_takes_only_explicit_yes_values() {
        for value in [None, Some(""), Some("0"), Some("off"), Some("2"), Some("invalid")] {
            assert!(!opt_in(value));
        }
        for value in ["1", " ON ", "TrUe", "yes"] {
            assert!(opt_in(Some(value)), "{value:?}");
        }
    }

    #[test]
    fn missed_blocking_wait_rebases_clock_without_short_catchup_frame() {
        let start = Instant::now();
        let interval = interval_of(30);
        let mut c = Clock { start, first: 0 };
        let late = start + Duration::from_millis(77);
        let p = c.plan_with_rebase(late, interval, 0, interval, PACED);
        assert_eq!((p.tick, p.hr, p.planned), (2, S_OK, Duration::ZERO));
        assert_eq!((c.start, c.first), (late, 2));
        let p = c.plan_with_rebase(late + Duration::from_millis(10), interval, p.tick, interval, PACED);
        assert_eq!((p.tick, p.hr, p.planned), (3, S_OK, Duration::from_micros(23_333)));
        assert_eq!(c.start + p.target, late + interval);
    }

    #[test]
    fn below_cap_every_late_frame_still_returns_immediately() {
        let start = Instant::now();
        let interval = interval_of(30);
        let mut c = Clock { start, first: 0 };
        for tick in 1..=100 {
            let now = start + Duration::from_millis(40 * tick);
            let p = c.plan_with_rebase(now, interval, tick - 1, interval, PACED);
            assert_eq!((p.tick, p.hr, p.planned), (tick, S_OK, Duration::ZERO));
            assert_eq!((c.start, c.first), (now, tick));
        }
    }

    #[test]
    fn poll_and_timeout_never_rebase_clock() {
        let start = Instant::now();
        let ms = Duration::from_millis;
        let mut c = Clock { start, first: 5 };
        for (elapsed, last, limit, replay, expected) in [
            (19, 5, 1, false, (6, S_OK, true, ms(0))),
            (19, 5, 0, false, (7, TIMEOUT, true, ms(0))),
            (1, 7, 10, false, (8, TIMEOUT, false, ms(10))),
            // Unpaced replay can take either the catch-up or bypass branch.
            (19, 5, 10, true, (6, S_OK, false, ms(0))),
            (1, 7, 10, true, (8, S_OK, false, ms(0))),
        ] {
            let p = c.plan_with_rebase(start + ms(elapsed), ms(10), last, ms(limit), Pacing { replay, ..PACED });
            assert_eq!((p.tick, p.hr, p.poll, p.planned), expected);
            assert_eq!((c.start, c.first), (start, 5));
        }
    }

    #[test]
    fn rebase_disabled_preserves_fixed_grid_catchup() {
        let start = Instant::now();
        let interval = interval_of(30);
        let mut c = Clock { start, first: 0 };
        let p = c.plan_with_rebase(start + Duration::from_millis(77), interval, 0, interval, Pacing { rebase: false, ..PACED });
        assert_eq!((p.tick, p.hr, p.planned), (2, S_OK, Duration::ZERO));
        let p = c.plan_with_rebase(start + Duration::from_millis(87), interval, p.tick, interval, Pacing { rebase: false, ..PACED });
        assert_eq!((p.tick, p.hr, p.planned), (3, S_OK, Duration::from_micros(12_999)));
        assert_eq!(p.target, interval * 3);
        assert_eq!((c.start, c.first), (start, 0));
    }

    #[test]
    fn rebasing_flip_does_not_shift_origin_clock() {
        let mut clock = FrameClock::default();
        let start = Instant::now();
        let late = start + Duration::from_millis(20);
        let flip = &mut clock.timer_at(start).clocks[2];
        let p = flip.plan_with_rebase(late, SIXTIETH, 0, SIXTIETH, PACED);
        assert_eq!((p.tick, flip.start, flip.first), (1, late, 1));
        for kind in [ORIGIN as usize, 1] {
            let other = &mut clock.timer_at(late).clocks[kind];
            assert_eq!((other.start, other.first), (start, 0));
            let p = other.plan_with_rebase(late, SIXTIETH, 1, SIXTIETH, PACED);
            assert_eq!(other.start + p.target, start + SIXTIETH * 2);
        }
        assert_eq!(clock.timer_at(late).clocks[2].start, late);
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
            sleep::split_for(Duration::from_micros(600)),
            (Duration::ZERO, Duration::from_micros(600))
        );
        assert_eq!(
            sleep::split_for(Duration::from_micros(1500)),
            (Duration::from_micros(900), Duration::from_micros(600))
        );
        assert_eq!(
            sleep::split_for(SIXTIETH),
            (Duration::from_micros(16_667 - 600), Duration::from_micros(600))
        );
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
        // Under the #4953 arms, a 60 Hz request with any configured non-60
        // cap maps to that cap's interval; the rest pass through.
        assert_eq!(clock.effective_interval_us(16_667, 100), cap);
        for us in [25_000, 33_332, 33_334, 40_000, 50_000] {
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
        for configured_fps in [None, Some(0), Some(60)] {
            let clock = FrameClock { configured_fps, ..Default::default() };
            assert_eq!(clock.effective_interval_us(16_667, 0), SIXTIETH);
        }
        for configured_fps in [20, 30, 36, 45] {
            let clock = FrameClock { configured_fps: Some(configured_fps), ..Default::default() };
            assert_eq!(clock.effective_interval_us(16_667, 0), interval_of(configured_fps));
        }
    }

    #[test]
    fn configured_120_keeps_its_interval_over_the_titles_60_hz_requests() {
        let tick = Duration::from_micros(8_333);
        assert_eq!(interval_of(120), tick);
        assert_eq!(interval_of(60), SIXTIETH);
        let clock = FrameClock { configured_fps: Some(120), ..Default::default() };
        assert_eq!(clock.effective_interval_us(16_667, 0), tick);
        assert_eq!(clock.effective_interval_us(8_333, 0), tick);
        // Other title requests (a 30 FPS cutscene, no interval) stay as asked.
        assert_eq!(clock.effective_interval_us(33_333, 0), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(0, 0), SIXTIETH);

        let mut clock = FrameClock::default();
        clock.apply(Some(120), None, 100);
        assert_eq!(clock.timer.as_ref().unwrap().interval, tick);
        let start = clock.timer.as_ref().unwrap().clocks[ORIGIN as usize].start;
        // Within and after the commit window a 60 Hz request keeps 120.
        assert_eq!(clock.apply_title_interval(16_667, 104), tick);
        assert_eq!(clock.apply_title_interval(16_667, 200), tick);
        assert_eq!(clock.timer.as_ref().unwrap().clocks[ORIGIN as usize].start, start);
        // Returning to 60 or to the title's own value stops the override.
        clock.apply(Some(60), None, 201);
        assert_eq!(clock.effective_interval_us(16_667, 300), SIXTIETH);
        clock.apply(None, Some(60), 301);
        assert_eq!(clock.effective_interval_us(16_667, 400), SIXTIETH);
    }

    #[test]
    fn a_cutscene_request_inside_the_commit_window_still_takes_effect() {
        let tick = Duration::from_micros(8_333);
        let cutscene = Duration::from_micros(33_333);
        let mut clock = FrameClock::default();
        clock.apply_title_interval(16_667, 90);
        clock.apply(Some(120), None, 100);
        // The stale 60 Hz value and faster requests are absorbed.
        assert_eq!(clock.apply_title_interval(16_667, 101), tick);
        assert_eq!(clock.apply_title_interval(4_167, 101), tick);
        // A one-shot 30 FPS cutscene inside N+4 is the title's own.
        assert_eq!(clock.apply_title_interval(33_333, 102), cutscene);
        assert_eq!(clock.timer.as_ref().unwrap().interval, cutscene);
        assert_eq!(clock.apply_title_interval(33_333, 110), cutscene);
        // Its end returns to the configured 120.
        assert_eq!(clock.apply_title_interval(16_667, 120), tick);

        // Caps up to 60 keep the prior window: 60 -> 40 absorbs the request.
        let mut clock = FrameClock::default();
        clock.apply_title_interval(16_667, 90);
        clock.apply(Some(40), None, 100);
        assert_eq!(clock.apply_title_interval(33_333, 102), Duration::from_millis(25));
        assert_eq!(clock.apply_title_interval(50_000, 103), Duration::from_millis(25));
        assert_eq!(clock.apply_title_interval(33_333, 105), cutscene);

        // From 30, a 30 FPS request in the window is the stale value.
        let mut clock = FrameClock::default();
        clock.apply_title_interval(33_333, 90);
        clock.apply(Some(120), None, 100);
        assert_eq!(clock.apply_title_interval(33_333, 102), tick);
        assert_eq!(clock.apply_title_interval(33_333, 105), cutscene);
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
