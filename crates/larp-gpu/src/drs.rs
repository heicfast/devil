//! Dynamic render scale (DRS): a GPU-bound controller that steps the
//! internal render scale between the upscaler's modes while the card is
//! the limiter, so the title keeps its frame rate before the player sees
//! the hitch. Opt-in: `LARP_DRS=1` (off by default — the title's own
//! setting is never touched without it).
//!
//! The design (victory-bogdy's controller, adapted):
//! - A once-a-second sample of the GPU's busy share ([`sample`], called
//!   from the performance advisor's tick).
//! - An exponential moving average (α = 0.25): one second's spike or dip
//!   alone moves nothing.
//! - Step DOWN one mode when the average stays at or above
//!   [`STEP_DOWN_BUSY`] for [`DOWN_SUSTAIN`] seconds while the frame rate
//!   is impaired; step UP when it stays at or below [`STEP_UP_BUSY`] for
//!   [`UP_SUSTAIN`].
//! - [`MIN_INTERVAL`] seconds (samples — the tick is 1 Hz) between any
//!   two steps, so the panel never flickers.
//! - The user's own scale is the ceiling (never above it), ultra
//!   performance is the floor, and any user change of the scale or the
//!   upscaler ([`user_changed`]) resets the controller to the ceiling:
//!   what the player set always wins. The controller's own asks move the
//!   render size without touching that ceiling — they go through
//!   `dlss::ask_scale_controlled`, which never calls back into this
//!   module, so the controller can never deadlock on its own step and
//!   never forgets what it is climbing back to.
//!
//! Every step is logged, and [`state`] is what the diagnostics report
//! prints: the current factor, the average, and the seconds in the
//! current direction.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use crate::dlss;

/// α for the busy average: a quarter of each second's sample.
const ALPHA: f32 = 0.25;
/// Step down at this GPU-busy share while impaired.
const STEP_DOWN_BUSY: f32 = 0.95;
/// ...after this many seconds at or above it.
const DOWN_SUSTAIN: u32 = 5;
/// Step up at this GPU-busy share.
const STEP_UP_BUSY: f32 = 0.75;
/// ...after this many seconds at or below it (climbing back is slower:
/// dropping early costs a visible hitch, rising early only costs detail).
const UP_SUSTAIN: u32 = 10;
/// The least seconds between two steps, either way.
const MIN_INTERVAL: u32 = 2;
/// The floor: ultra performance's mode index (the list is ordered from
/// DLAA down; see [`MODES`]).
const FLOOR: usize = 4;

/// The upscaler's modes from the user's ceiling down to ultra
/// performance: (name, scale). Ordered descending.
const MODES: [(&str, f64); 5] = [
    ("native", 1.0),
    ("quality", 0.667),
    ("balanced", 0.58),
    ("performance", 0.5),
    ("ultra performance", 0.333),
];

/// The environment's decision, read once (the advisor's 1 Hz line calls
/// [`start`] repeatedly; the `OnceLock` keeps the env read to one).
static SWITCH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// What the rest of the module checks. Separate from `SWITCH` so the
/// tests can stand the controller down between cases (a `OnceLock` set
/// once would leak into every later test in the process).
static ARMED: AtomicBool = AtomicBool::new(false);
/// The mode index the controller sits at; `u32::MAX` until the first
/// [`sample`] says where the ceiling is.
static MODE: AtomicU32 = AtomicU32::new(u32::MAX);

struct Drift {
    average: Option<f32>,
    /// The user's ceiling: the mode the controller climbs back to and
    /// never passes. Only the user's asks ([`user_changed`]) move it —
    /// the controller's own steps ask through
    /// `dlss::ask_scale_controlled` and leave it standing.
    ceiling: Option<usize>,
    seconds_high: u32,
    seconds_low: u32,
    /// Samples since the last step (`u32::MAX` before the first): the
    /// tick is 1 Hz, so samples are seconds. Counting samples instead of
    /// reading a clock keeps [`MIN_INTERVAL`] exact and the tests
    /// deterministic.
    since_step: u32,
    steps: u32,
}

static DRIFT: std::sync::Mutex<Drift> = std::sync::Mutex::new(Drift {
    average: None,
    ceiling: None,
    seconds_high: 0,
    seconds_low: 0,
    since_step: u32::MAX,
    steps: 0,
});

/// Reads the switch once. `LARP_DRS=1` enables; anything else leaves the
/// title's own scale untouched.
pub(crate) fn start() -> bool {
    let on = *SWITCH.get_or_init(|| {
        let on = std::env::var("LARP_DRS").is_ok_and(|value| value.trim() != "0" && !value.is_empty());
        if on {
            tracing::info!(
                "dynamic render scale: on (LARP_DRS); the controller steps the internal scale \
                 between the upscaler's modes while the GPU is the limiter"
            );
        }
        on
    });
    ARMED.store(on, Relaxed);
    on
}

fn armed() -> bool {
    ARMED.load(Relaxed)
}

/// The user changed the scale (or the upscaler): what they set is the new
/// ceiling and the controller climbs back to it before deciding again.
pub(crate) fn user_changed(scale: f64) {
    if !armed() {
        return;
    }
    let ceiling = ceiling_of(scale);
    MODE.store(ceiling as u32, Relaxed);
    let mut drift = DRIFT.lock().unwrap_or_else(|e| e.into_inner());
    drift.ceiling = Some(ceiling);
    drift.average = None;
    drift.seconds_high = 0;
    drift.seconds_low = 0;
    tracing::debug!(ceiling, "dynamic render scale: the user's scale is the ceiling again");
}

/// The mode whose scale is nearest at or above `scale` (the ceiling the
/// controller steps down from).
fn ceiling_of(scale: f64) -> usize {
    MODES.iter().position(|&(_, s)| s <= scale + 1e-9).unwrap_or(0)
}

/// One once-a-second sample: `busy` the GPU's busy share (0..1), `impaired`
/// whether the frame rate suffers. Applies the step when the averages say.
pub(crate) fn sample(busy: Option<f32>, impaired: bool) {
    if !armed() {
        return;
    }
    let Some(busy) = busy.filter(|b| b.is_finite()) else {
        return;
    };
    // The step is decided under the drift lock, but the ask is made after
    // it drops: the title's ask path re-enters this module
    // ([`user_changed`]), the drift lock is not reentrant, and asking with
    // it held was the deadlock that hung the whole gate.
    let ask = {
        let mut drift = DRIFT.lock().unwrap_or_else(|e| e.into_inner());
        let ceiling = match drift.ceiling {
            Some(ceiling) => ceiling,
            None => {
                // The first evidence of the user's scale: what the title
                // asks now is the ceiling the controller steps down from
                // and climbs back to.
                let ceiling = ceiling_of(dlss::asked_scale_value());
                drift.ceiling = Some(ceiling);
                if MODE.load(Relaxed) == u32::MAX {
                    MODE.store(ceiling as u32, Relaxed);
                }
                ceiling
            }
        };
        let mode = MODE.load(Relaxed);
        let average = match drift.average {
            Some(old) => old + ALPHA * (busy - old),
            None => busy,
        };
        drift.average = Some(average);
        drift.since_step = drift.since_step.saturating_add(1);
        if average >= STEP_DOWN_BUSY && impaired {
            drift.seconds_high += 1;
            drift.seconds_low = 0;
        } else if average <= STEP_UP_BUSY {
            drift.seconds_low += 1;
            drift.seconds_high = 0;
        } else {
            drift.seconds_high = 0;
            drift.seconds_low = 0;
        }
        let down = drift.seconds_high >= DOWN_SUSTAIN && mode as usize != FLOOR;
        let up = drift.seconds_low >= UP_SUSTAIN && mode as usize > ceiling;
        if !down && !up {
            return;
        }
        if drift.since_step < MIN_INTERVAL {
            return;
        }
        let next = if down {
            (mode as usize + 1).min(FLOOR)
        } else {
            (mode as usize).saturating_sub(1).max(ceiling)
        };
        if next == mode as usize {
            return;
        }
        let (name, scale) = MODES[next];
        MODE.store(next as u32, Relaxed);
        drift.seconds_high = 0;
        drift.seconds_low = 0;
        drift.since_step = 0;
        drift.steps += 1;
        tracing::info!(
            next = name,
            scale,
            average,
            steps = drift.steps,
            "dynamic render scale: stepped {} (GPU {average:.0}% average)",
            if down { "down" } else { "up" }
        );
        Some(scale)
    };
    if let Some(scale) = ask {
        // The controller's own ask: the render size moves, but the
        // user's ceiling stands.
        dlss::ask_scale_controlled(scale);
    }
}

/// What the diagnostics report says: the mode the controller sits at and
/// its scale, with the busy average once a sample has arrived. `None`
/// while the controller is off.
pub(crate) fn state() -> Option<(&'static str, f64, Option<f32>)> {
    if !armed() {
        return None;
    }
    let mode = MODE.load(Relaxed);
    let (name, scale) = MODES.get(mode as usize)?;
    let drift = DRIFT.lock().unwrap_or_else(|e| e.into_inner());
    Some((name, *scale, drift.average))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The controller's state is process-global statics, so this module's
    /// tests run one at a time (the harness starts them in parallel
    /// otherwise), and each starts from `reset`, which stands the armed
    /// flag down.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        SERIAL.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn reset(mode: u32) {
        ARMED.store(false, Relaxed);
        MODE.store(mode, Relaxed);
        let mut drift = DRIFT.lock().unwrap_or_else(|e| e.into_inner());
        drift.average = None;
        drift.ceiling = None;
        drift.seconds_high = 0;
        drift.seconds_low = 0;
        drift.since_step = u32::MAX;
        drift.steps = 0;
    }

    /// Stands the controller at `mode` between samples with the user's
    /// ceiling kept: what a down-hill leaves behind.
    fn at(mode: u32) {
        MODE.store(mode, Relaxed);
        let mut drift = DRIFT.lock().unwrap_or_else(|e| e.into_inner());
        drift.average = None;
        drift.seconds_high = 0;
        drift.seconds_low = 0;
        drift.since_step = u32::MAX;
    }

    #[test]
    fn the_ceiling_is_the_mode_at_or_below_the_scale() {
        let _g = serial();
        assert_eq!(ceiling_of(1.0), 0);
        assert_eq!(ceiling_of(0.7), 1);
        assert_eq!(ceiling_of(0.667), 1);
        assert_eq!(ceiling_of(0.6), 2);
        assert_eq!(ceiling_of(0.5), 3);
        assert_eq!(ceiling_of(0.34), 4);
    }

    #[test]
    fn the_floor_never_steps_down_again() {
        let _g = serial();
        reset(FLOOR as u32);
        ARMED.store(true, Relaxed);
        for _ in 0..DOWN_SUSTAIN + MIN_INTERVAL + 2 {
            sample(Some(0.99), true);
        }
        assert_eq!(MODE.load(Relaxed) as usize, FLOOR);
    }

    #[test]
    fn a_spiked_second_alone_moves_nothing() {
        let _g = serial();
        reset(1);
        // The switch was read on: the spiked second is recorded, and the
        // one sample seeds the average without moving the mode.
        ARMED.store(true, Relaxed);
        sample(Some(0.99), true);
        assert_eq!(MODE.load(Relaxed), 1);
        assert!(DRIFT.lock().unwrap_or_else(|e| e.into_inner()).average.is_some());
    }

    #[test]
    fn state_reports_the_mode_and_average_once_on() {
        let _g = serial();
        reset(1);
        assert_eq!(state(), None, "off: the report says nothing");
        ARMED.store(true, Relaxed);
        sample(Some(0.5), false);
        let (name, scale, average) = state().expect("on: the mode and the average");
        assert_eq!(name, "quality");
        assert!((scale - 0.667).abs() < 1e-9);
        assert!(average.is_some_and(|a| a > 0.0));
    }

    #[test]
    fn the_climb_back_never_passes_the_user_s_scale() {
        let _g = serial();
        reset(FLOOR as u32);
        ARMED.store(true, Relaxed);
        // The user sits at quality (index 1): the title asked for it, and
        // the controller climbs back no further than it.
        dlss::ask_scale(0.667);
        assert_eq!(MODE.load(Relaxed) as usize, 1);
        // ...and after the down-hill that left the controller at the
        // floor. Ten easy seconds per mode: 4→3→2→1, then it stands at
        // the user's scale. The asks along the way are the controller's
        // own (ask_scale_controlled): the user's ceiling survives them,
        // and asking under the drift lock is what once deadlocked here.
        at(FLOOR as u32);
        for _ in 0..(UP_SUSTAIN + MIN_INTERVAL + 2) * 4 + 1 {
            sample(Some(0.10), false);
        }
        assert_eq!(MODE.load(Relaxed) as usize, 1);
    }
}
