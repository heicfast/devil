//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`larp run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`may_place`], asked when a copy is made);
//! - the title's own demand is left to the title, which bounds it by its
//!   stream budget: that budget stepped down while the world ran had the
//!   title retry refused loads tens of thousands of times a frame and shed
//!   slowly, so nothing here moves it; the player can ask for coarser
//!   streamed textures (the texture detail, [`ask_texture_drop`]), and the
//!   streaming pressure ([`Pressure`]) thins far textures first while the
//!   pool refuses or the card is past its target, which the title then
//!   streams by its own level choice;
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

pub(crate) mod placeline;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::RayReconstruction
        | Pool::NeuralRendering
        | Pool::FrameWarp
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::Aliased => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`larp run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// What the layer aims to stay under: the budget less a thirty-second
    /// of it, at least [`MARGIN_LEAST`].
    /// (LarpCity PR #5691.)
    pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 32).max(MARGIN_LEAST))
    }

    /// Respect a lower launch budget. A zero DXGI budget gives no usable limit.
    pub(crate) fn over_budget(&self) -> bool {
        self.budget != 0 && self.used > self.budget
    }

    /// Adapted from Testgithub-cpu's VODKA #1377. Keep the nearest band
    /// whole within the margin. Sustained overruns can reach level 4
    /// even without refusals (VGLALALA's vodka-rdna 9cd83d07).
    fn pressure_floor(&self) -> u32 {
        self.pressure_floor_capped(over_budget_floor())
    }

    /// [`Self::pressure_floor`] with the level the card past its budget asks
    /// for given: [`MOST_PRESSURE`] by default, [`CARD_OVER_MOST`] with
    /// `LARP_NEAR_THIN_OVER_BUDGET=0` ([`over_budget_floor`]).
    fn pressure_floor_capped(&self, over_budget: u32) -> u32 {
        if self.over_budget() {
            over_budget
        } else if self.budget != 0 && self.used > self.target() {
            CARD_OVER_MOST
        } else {
            0
        }
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }
}

/// The least margin between the budget and the target. (A sixteenth of the
/// budget, at least 256 MB, held a 6 GB card at 4.7-4.8 GB of a budget of
/// 5226 MB that never moved, with streamed textures thinned for want of
/// room.)
/// (LarpCity PR #5691.)
const MARGIN_LEAST: u64 = 160 << 20;
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// How long figures are held when no frame begins (a load).
const HELD: Duration = Duration::from_millis(50);

/// The last look at the system: the frame and the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    /// The shared (non-local) segment's budget and use at the same look:
    /// the PC's memory the card spills into. (larp #6911, adapted.)
    non_local: Option<(u64, u64)>,
    heaps: u64,
    placed: u64,
}

/// Looks taken since the start. Separate from [`LOOKS`], which the log line
/// resets.
static SAMPLE: AtomicU64 = AtomicU64::new(0);

/// The id of the last shared look: tells a new one apart without taking
/// [`LOOK`] on every texture release.
pub(crate) fn sample_id() -> u64 {
    SAMPLE.load(Relaxed)
}

static LOOK: Mutex<Look> = Mutex::new(Look {
    frame: 0,
    at: None,
    figures: None,
    non_local: None,
    heaps: 0,
    placed: 0,
});

/// The figures of this frame and the streamed textures' heaps' bytes at the
/// look that gave them, plus copies admitted since. Ask the system on the
/// first call of a frame and after [`HELD`] where none begins.
fn look() -> (Option<Figures>, u64, u64) {
    let l = locked_look();
    (l.figures, l.heaps, l.placed)
}

fn locked_look() -> std::sync::MutexGuard<'static, Look> {
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut l);
    l
}

fn refresh_look(l: &mut Look) {
    let frame = crate::frame::current();
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return;
    }
    let (figures, non_local) = fresh_sample();
    l.figures = figures;
    l.non_local = non_local;
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    l.placed = 0;
    (l.frame, l.at) = (frame, Some(Instant::now()));
    SAMPLE.fetch_add(1, Relaxed);
    add(LOOKS, 1);
    if usable_figures(l.figures).is_some_and(|f| f.used > f.target()) || non_local_tight(l.non_local) {
        add(LOOKS_OVER, 1);
    }
}

/// A zero budget gives no usable limit. Keep the raw sample for accounting.
/// (PR #3546, adapted: a DXGI budget of 0 must not lock the tight-card
/// path or the compact block size in before a real budget arrives.)
pub(crate) fn usable_figures(card: Option<Figures>) -> Option<Figures> {
    card.filter(|f| f.budget != 0)
}

/// Sample after a large allocation without resetting this frame's placement accounting.
pub(crate) fn fresh_figures() -> Option<Figures> {
    fresh_sample().0
}

/// One query, both segments: the card's own memory as the layer goes by
/// it, and the shared segment's budget and use. `None`: the system reports
/// none. (larp #6911, adapted from larpcity/larp 34e3c363,
/// GPL-3.0-or-later, same lineage.)
pub(crate) fn fresh_sample() -> (Option<Figures>, Option<(u64, u64)>) {
    let asked = ASKED.load(Relaxed);
    match crate::host::host().and_then(|h| h.video_memory()) {
        Some([system, used, non_local_budget, non_local_used]) => (
            Some(Figures {
                budget: if asked == 0 { system } else { system.min(asked) },
                system,
                used,
            }),
            Some((non_local_budget, non_local_used)),
        ),
        _ => (None, None),
    }
}

/// Whether the shared segment is tight: its use at 95% of its budget or
/// past it. This layer runs discrete NVIDIA adapters only (its platform
/// scope), so the segment reports a real second pressure and not the same
/// RAM twice as an integrated adapter would. (larp #6911, adapted.)
fn non_local_tight(non_local: Option<(u64, u64)>) -> bool {
    non_local.is_some_and(|(budget, used)| budget != 0 && used >= budget - budget / 20)
}

/// The figures with the id of the look that gave them, paired under
/// [`LOOK`]. Includes a look taken by this call.
pub(crate) fn sampled_figures() -> (u64, Option<Figures>) {
    let l = locked_look();
    (sample_id(), l.figures)
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// The shared (non-local) segment's budget and use at the same look;
/// `None`: the system reports none. (larp #6911, adapted.)
pub(crate) fn shared_segment() -> Option<(u64, u64)> {
    LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner).non_local
}

/// The texture detail the player asked for (`larp_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/larp` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice.
pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// The levels below the title's choice; read at every band the title
/// chooses.
pub fn texture_drop() -> u32 {
    TEXTURE_DROP.load(Relaxed) as u32
}

/// The levels below the title's choice for a texture the title put in
/// `band` (0 the coarsest, 3 the finest and nearest): the player's texture
/// detail, or the streaming pressure's where that asks for more
/// ([`Pressure`]). Called at every band the title chooses; the pressure is
/// stepped by the frame ([`pressure_tick`]), not here: the title chooses
/// bands only when it looks at a texture again, which may be seldom.
/// (LarpCity PR #5691.)
pub fn band_drop(band: u32) -> u32 {
    BAND_CALLS.fetch_add(1, Relaxed);
    texture_drop().max(adaptive_drop(PRESSURE_LEVEL.load(Relaxed) as u32, band))
}

/// Bands chosen since the start, for the pressure's periodic line.
static BAND_CALLS: AtomicU64 = AtomicU64::new(0);

/// The levels the streaming pressure `level` takes off a texture in `band`:
/// the farthest bands first, the nearest last, so what is in front of the
/// camera keeps its detail longest.
///
/// Each step changes the request by at most one mip per band. The
/// stream_band hook saturates at band 0. Only emergency pressure takes
/// two mips off band 3 (#1905).
pub(crate) fn adaptive_drop(level: u32, band: u32) -> u32 {
    const DROPS: [[u32; 4]; MOST_PRESSURE as usize + 1] = [
        [0, 0, 0, 0],
        [1, 1, 0, 0],
        [2, 1, 1, 0],
        [3, 2, 1, 1],
        [3, 2, 2, 2],
    ];
    DROPS[level.min(MOST_PRESSURE) as usize][band.min(3) as usize]
}

/// The streaming pressure: how far the streamed textures are thinned below
/// the title's choice, by distance ([`adaptive_drop`]), so the title's
/// streamed pool and the card hold what is near and needed now.
///
/// The title's streaming is sized for a console's memory. On a small card
/// its pool fills, and the title then retries the loads refused at the
/// pool's budget without end: tens of millions of refusals a minute, each
/// under its pager's lock, the CPU spent on them and the refused models
/// (roads, faces) and their lighting left out (#3080). Thinning far textures
/// gives that room back to what is near, which the title then streams by its
/// own jobs; its own priorities and prefetch by motion stay its own.
///
/// Stepped once a frame: up one level after [`RAISE_FRAMES`] frames in a row
/// with refusals the elastic budget cannot absorb or below the card's
/// [pressure floor](Figures::pressure_floor). Down one after a calm of
/// [`LOWER_FRAMES`] frames without uncovered refusals above the card's
/// floor. A pool at least 90% full needs a valid card sample at or below
/// target to recover. The calm doubles when a lowering is undone soon after
/// ([`BOUNCE_FRAMES`]), up to [`MOST_BOUNCES`] doublings. A card with room
/// stays at level 0: nothing changes there.
/// (LarpCity PR #5691; the full-pool hold was removed by larp #6865.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pressure {
    pub(crate) level: u32,
    /// Frames in a row under pressure, and calm.
    hot: u32,
    calm: u32,
    /// Lowerings undone soon after, which lengthen the calm asked for.
    bounces: u32,
    /// Frames since the last lowering (saturating).
    since_lower: u32,
    /// The highest level refusals raised to (lowered with the level). Only
    /// these levels the calm of a returning card cannot unwind: levels 3
    /// and 4 raised by the card past its budget alone thin the *nearest*
    /// textures, and once the card is back under its budget they give the
    /// detail back after the usual calm (#2503, #2654, #2883) — a session
    /// otherwise spends its last hour at level 4 with the near band
    /// blurred for good.
    refused_level: u32,
}

/// One frame's figures for [`Pressure::step`].
/// (LarpCity PR #5691; the pool's fullness was dropped from the calm test
/// by larpcity/larp #6865: a full pool that takes what it asks is a cache.)
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sample {
    /// Refusals remaining after accounting for an increase in the pool budget.
    pub(crate) refused: u64,
    /// The pool's use in thousandths of its budget.
    pub(crate) pool_milli: u64,
    /// None without a usable budget. Only Some(0) confirms room to recover.
    pub(crate) card_floor: Option<u32>,
}

pub(crate) const MOST_PRESSURE: u32 = 4;
/// The most the card past its target but within budget asks for (the
/// nearest band stays whole).
const CARD_OVER_MOST: u32 = 2;

/// The pressure floor of a card past its budget with no refusals, for the
/// run. Since v0.7.2 (#1905) that alone may raise the level to
/// [`MOST_PRESSURE`], which thins the nearest band too; v0.7.1 held it at
/// [`CARD_OVER_MOST`] so near textures (faces, clothes, text) keep their
/// detail. `LARP_NEAR_THIN_OVER_BUDGET=0` asks for v0.7.1's cap (#2766):
/// refusals of the pool still raise the level to [`MOST_PRESSURE`].
fn over_budget_floor() -> u32 {
    static FLOOR: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| {
        let floor = over_budget_floor_for(std::env::var("LARP_NEAR_THIN_OVER_BUDGET").ok().as_deref());
        if floor != MOST_PRESSURE {
            tracing::info!(
                level = floor,
                "streaming pressure: a card past its budget alone thins no nearer than level {floor}                  (LARP_NEAR_THIN_OVER_BUDGET=0); pool refusals still reach {MOST_PRESSURE}"
            );
        }
        floor
    });
    *FLOOR
}

/// [`over_budget_floor`] for the switch's value.
fn over_budget_floor_for(value: Option<&str>) -> u32 {
    match value.map(str::trim) {
        Some("0" | "off" | "false" | "no") => CARD_OVER_MOST,
        _ => MOST_PRESSURE,
    }
}
const RAISE_FRAMES: u32 = 8;
const LOWER_FRAMES: u32 = 150;
const BOUNCE_FRAMES: u32 = 300;
const MOST_BOUNCES: u32 = 3;

impl Default for Pressure {
    fn default() -> Self {
        Self::NEW
    }
}

impl Pressure {
    /// At level 0, with no lowering behind it.
    const NEW: Pressure = Pressure { level: 0, hot: 0, calm: 0, bounces: 0, since_lower: u32::MAX, refused_level: 0 };

    /// Steps by one frame's figures; the new level if it changed.
    pub(crate) fn step(&mut self, s: Sample) -> Option<u32> {
        self.since_lower = self.since_lower.saturating_add(1);
        // Use the same floor for raising and recovery. A return to the
        // margin allows levels 4 and 3 to unwind while still holding 2.
        let floor = if s.refused > 0 { MOST_PRESSURE } else { s.card_floor.unwrap_or(0) };
        if self.level < floor {
            self.calm = 0;
            self.hot += 1;
            if self.hot >= RAISE_FRAMES {
                self.hot = 0;
                if self.since_lower <= BOUNCE_FRAMES {
                    self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
                }
                self.level += 1;
                if s.refused > 0 {
                    self.refused_level = self.level;
                }
                return Some(self.level);
            }
            return None;
        }
        self.hot = 0;
        if self.level == floor || (s.pool_milli >= 900 && s.card_floor != Some(0)) {
            self.calm = 0;
            return None;
        }
        self.calm += 1;
        if self.level > 0 && self.calm >= LOWER_FRAMES << self.bounces {
            self.calm = 0;
            self.level -= 1;
            self.refused_level = self.refused_level.min(self.level);
            self.since_lower = 0;
            if self.level == 0 {
                self.bounces = self.bounces.saturating_sub(1);
            }
            return Some(self.level);
        }
        None
    }
}

/// [`Pressure::level`], read at every band.
static PRESSURE_LEVEL: AtomicU64 = AtomicU64::new(0);
/// The frame the pressure was last stepped in.
static PRESSURE_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
/// The pressure, cumulative refusal counts and observations since the last summary.
static PRESSURE: Mutex<(Pressure, Refusals, BudgetWindow)> =
    Mutex::new((Pressure::NEW, Refusals { budget: 0, space: 0 }, BudgetWindow::EMPTY));

/// A brief spike or budget cut can be gone by the next summary (#1236, #1239).
/// Adapted from hodenbaer's VODKA #1201 (1d8e69f1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BudgetWindow {
    samples: u64,
    over_target: u64,
    at_budget: u64,
    min_headroom_mb: Option<i64>,
    refused: u64,
}

impl BudgetWindow {
    const EMPTY: Self = Self { samples: 0, over_target: 0, at_budget: 0, min_headroom_mb: None, refused: 0 };

    fn observe(&mut self, frame: u64, card: Option<Figures>, refused: u64) -> Option<(Figures, Self)> {
        // Count all pool refusals, including ones the elastic budget can absorb.
        // Keep the interval if DXGI has no usable budget on the summary frame.
        self.refused = self.refused.saturating_add(refused);
        let f = card.filter(|f| f.budget != 0)?;
        self.samples += 1;
        self.over_target += u64::from(f.used > f.target());
        self.at_budget += u64::from(f.used >= f.budget);
        // Pair usage with this sample's effective budget. Subtract before
        // rounding down to MiB so even a one-byte overrun stays negative.
        let room = ((i128::from(f.budget) - i128::from(f.used)) >> 20) as i64;
        self.min_headroom_mb = Some(self.min_headroom_mb.map_or(room, |min| min.min(room)));
        frame.is_multiple_of(SUMMARY_FRAMES).then(|| (f, std::mem::replace(self, Self::EMPTY)))
    }
}

#[derive(Default)]
struct Refusals {
    budget: u64,
    space: u64,
}

impl Refusals {
    // The same budget delta drives the elastic step and its pressure decision.
    fn sample(&mut self, budget: u64, space: u64) -> Self {
        let delta = Self { budget: budget.saturating_sub(self.budget), space: space.saturating_sub(self.space) };
        *self = Self { budget, space };
        delta
    }
}

/// A budget refusal while the pool is growing can be retried with more room.
/// An allocation that did not fit the arena still needs relief. Use the actual
/// increase, including the last step to the ceiling (adapted from Ki4o112's
/// VODKA #1174 and #1199 for #962).
fn shortage(refused: u64, space: u64, budget: u64, next_budget: Option<u64>) -> u64 {
    if next_budget.is_some_and(|next| next > budget) { space } else { refused }
}

/// WDDM spill guard for mid-VRAM GPUs (7-17 GiB dedicated, e.g. 8/10/12/16 GB
/// cards): when live usage stays above the OS DXGI budget for
/// [`SPILL_SUSTAINED_LOOKS`] consecutive frames, log a single warning and
/// proactively trim non-required caches before WDDM pages textures over PCIe.
/// (vodka PR #4926, adapted from larp-more-better's `WddmSpillGuard`.)
const SPILL_GUARD_MIN_DEDICATED: u64 = 7 << 30;
const SPILL_GUARD_MAX_DEDICATED: u64 = 17 << 30;
const SPILL_SUSTAINED_LOOKS: u32 = 12;
const SPILL_TRIM_COOLDOWN_LOOKS: u32 = 30;

#[inline]
const fn spill_guard_eligible(dedicated: u64) -> bool {
    dedicated >= SPILL_GUARD_MIN_DEDICATED && dedicated <= SPILL_GUARD_MAX_DEDICATED
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct WddmSpillAction {
    warn: bool,
    trim: bool,
    sustained: u32,
}

#[derive(Default)]
struct WddmSpillGuard {
    over_streak: u32,
    cooldown: u32,
    warned: bool,
}

impl WddmSpillGuard {
    const fn new() -> Self {
        Self { over_streak: 0, cooldown: 0, warned: false }
    }

    fn observe(&mut self, dedicated: u64, figures: Figures) -> WddmSpillAction {
        if !spill_guard_eligible(dedicated) {
            self.over_streak = 0;
            return WddmSpillAction::default();
        }
        if figures.system > 0 && figures.used > figures.system {
            self.over_streak = self.over_streak.saturating_add(1);
            if self.over_streak >= SPILL_SUSTAINED_LOOKS {
                let warn = !self.warned;
                self.warned = true;
                let trim = self.cooldown == 0;
                if trim {
                    self.cooldown = SPILL_TRIM_COOLDOWN_LOOKS;
                } else {
                    self.cooldown -= 1;
                }
                return WddmSpillAction { warn, trim, sustained: self.over_streak };
            }
        } else {
            self.over_streak = 0;
            self.cooldown = self.cooldown.saturating_sub(1);
        }
        WddmSpillAction { warn: false, trim: false, sustained: self.over_streak }
    }
}

static WDDM_SPILL_GUARD: Mutex<WddmSpillGuard> = Mutex::new(WddmSpillGuard::new());

fn check_wddm_spill_guard(figures: Option<Figures>) {
    let Some(figures) = figures else { return };
    let dedicated = crate::host::host().map_or(0, |h| h.adapter_memory());
    if !spill_guard_eligible(dedicated) {
        return;
    }
    let action = WDDM_SPILL_GUARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .observe(dedicated, figures);
    if action.warn {
        tracing::warn!(
            used_mb = figures.used >> 20,
            budget_mb = figures.system >> 20,
            dedicated_mb = dedicated >> 20,
            sustained_looks = action.sustained,
            "WDDM VRAM budget exceeded; trimming non-required caches (consider lowering RT/GI/streaming settings)"
        );
    }
    if action.trim {
        crate::mips::trim_for_spill_guard();
        crate::heaps::trim_idle_card_spare();
        crate::ownedslab::sweep();
        crate::rt::trim_live_tables();
        crate::detile_gpu::trim_idle();
    }
}

/// Steps the pressure once for the title's frame `frame`; called as the
/// frame begins (`crate::frame`). A second call for the same frame does
/// nothing.
/// (LarpCity PR #5691: compaction cadence hook.)
pub(crate) fn pressure_tick(frame: u64) {
    let last = PRESSURE_FRAME.load(Relaxed);
    if last == frame || PRESSURE_FRAME.compare_exchange(last, frame, Relaxed, Relaxed).is_err() {
        return;
    }
    let card = figures();
    let non_local = shared_segment();
    // Only this function accesses PRESSURE, always by try_lock. Serialize
    // the sample and elastic step so two ticks cannot consume the same event.
    let Ok(mut g) = PRESSURE.try_lock() else { return };
    let Some((budget_total, space_total, used, budget)) = crate::pager::pressure_sample() else { return };
    let (p, seen, window) = &mut *g;
    let delta = seen.sample(budget_total, space_total);
    let refused = delta.budget.saturating_add(delta.space);
    // Without a usable budget, keep the pool size and count real refusals.
    // The shared segment tight is the card's memory system under pressure
    // too (larp #6911, adapted from larpcity/larp 34e3c363): it counts as
    // a floor of CARD_OVER_MOST — never MOST_PRESSURE, so the nearest
    // band keeps its detail — and only when the segment is worth at least
    // 256 MB. A segment that small is not a pressure signal.
    let valid_card = usable_figures(card);
    let next_budget = valid_card
        .and_then(|f| crate::pager::elastic_tick(f.used, texture_heap_room(), f.target(), delta.budget));
    let shared_tight =
        non_local_tight(non_local) && non_local.is_some_and(|(budget, _)| budget >= 256 << 20);
    let card_floor = valid_card
        .map(|f| f.pressure_floor().max(u32::from(shared_tight) * CARD_OVER_MOST))
        .or_else(|| shared_tight.then_some(CARD_OVER_MOST));
    let pool_milli = if budget == 0 { 0 } else { (u128::from(used) * 1000 / u128::from(budget)) as u64 };
    let shortage = shortage(refused, delta.space, budget, next_budget);
    if let Some(level) = p.step(Sample { refused: shortage, pool_milli, card_floor }) {
        PRESSURE_LEVEL.store(u64::from(level), Relaxed);
        // Both DXGI segments, as the card reports them (larp #6911,
        // adapted): the shared one is where refused copies fall back to.
        let shared_mb = non_local.map(|(budget, used)| format!("{} of {} MB", used >> 20, budget >> 20));
        tracing::info!(
            level,
            pool_mb = used >> 20,
            budget_mb = budget >> 20,
            shared_mb,
            refused,
            shortage,
            card_over = card_floor.is_some_and(|floor| floor != 0),
            card_over_budget = card_floor == Some(MOST_PRESSURE),
            "streaming pressure: far streamed textures thinned to level {level} of {MOST_PRESSURE} (0: as the title \
             chooses); the nearest keep their detail longest"
        );
    }
    if let Some((f, interval)) = window.observe(frame, card, refused) {
        let level = p.level;
        drop(g);
        summary(level, used, budget, refused, f, interval);
    } else {
        drop(g);
    }
    trim_working_set();
    // Both pressure-lock paths are dropped above: the guard's trims take
    // their own locks (mips/heaps/slabs/rt/detile) and must never nest the
    // PRESSURE lock (vodka PR #4926).
    check_wddm_spill_guard(card);
}

/// At high host-RAM pressure, the process's working set holds pages the
/// layer no longer faults in — freed buffers, retired staging arenas,
/// copies let go by the idle sweeps — because Windows keeps them resident
/// until the memory manager needs them elsewhere. `K32EmptyWorkingSet`
/// writes the whole set back to the standby list at once: the next touch
/// of a live page faults it in from the pagefile, and the standby pages
/// themselves are reused without disk I/O, so what this costs is soft
/// faults, not frames. Called only while free physical RAM stays under
/// [`TRIM_FREE_RAM_FLOOR`] (and at most once a [`TRIM_INTERVAL_MS`], by
/// [`pressure_tick`] on the frame origin), where those soft faults are
/// worth the RAM the rest of the machine gets back; the metric-driven
/// idle tiers (`crate::host::ram_idle_ms`) have already taken their
/// cheaper share.
#[cfg(windows)]
fn trim_working_set() {
    use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    static LAST: std::sync::Mutex<u64> = std::sync::Mutex::new(0);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let decision = trim_decision(*last, crate::host::now_ms(), crate::host::available_physical_ram());
    let (gate, at) = decision;
    *last = at;
    if gate {
        // SAFETY: our current process's pseudo-handle; the call trims at
        // most the working set and cannot fail the process.
        let trimmed = unsafe { K32EmptyWorkingSet(GetCurrentProcess()) } != 0;
        tracing::info!(
            free_ram_mb = ?crate::host::available_physical_ram().map(|b| b >> 20),
            trimmed,
            "host RAM pressure: working set trimmed to the standby list (soft faults re-page what is live)"
        );
    }
}

/// The trim's gating policy apart from the call: free physical RAM under
/// the 2 GiB floor (below this, a 16 GB machine is paging the title's own
/// threads), and one trim at most per 30 s sweep interval. The first trim
/// (a 0 stamp) may come at once. Returns the gate and the new stamp.
fn trim_decision(last: u64, now: u64, free: Option<u64>) -> (bool, u64) {
    /// Free physical RAM below which the working set is trimmed.
    const TRIM_FREE_RAM_FLOOR: u64 = 2 << 30;
    /// Milliseconds between two trims (one full sweep interval).
    const TRIM_INTERVAL_MS: u64 = 30_000;
    let Some(free) = free else {
        return (false, last);
    };
    if free >= TRIM_FREE_RAM_FLOOR {
        return (false, last);
    }
    // A clock that went backwards says nothing about the time since the
    // last trim (its basis moved); the stamp's monotonic side holds, and
    // under a floor this low the trim is the safe side to take.
    if last != 0 && now >= last && now - last < TRIM_INTERVAL_MS {
        return (false, last);
    }
    (true, now.max(last))
}

#[cfg(not(windows))]
fn trim_working_set() {}

/// Free space in the texture heaps the pool's next textures are placed in,
/// less one heap (the allocator keeps one empty): room under the card's
/// target for the elastic budget (`crate::pager`).
/// (LarpCity PR #5691.)
fn texture_heap_room() -> u64 {
    crate::texheap::bytes().map_or(0, |[heaps, taken]| {
        heaps.saturating_sub(taken).saturating_sub(crate::texheap::block())
    })
}

/// Frames between two [`summary`] lines (about half a minute at 30).
const SUMMARY_FRAMES: u64 = 900;

// Adapted from readmet3xt-lab/Beer-by-Foxhound 8605958 (GPL-3.0-or-later).
// Sample only for the periodic summary. Missing counters must not look like
// zero headroom when a query is unsupported.
#[cfg(windows)]
fn host_memory_mb() -> [Option<u64>; 4] {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut process = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    let mut system = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: our current process and two writable structures of the declared sizes.
    let process_ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut process, process.cb) } != 0;
    // SAFETY: dwLength names the size of the provided output structure.
    let system_ok = unsafe { GlobalMemoryStatusEx(&mut system) } != 0;
    [
        process_ok.then_some(process.WorkingSetSize as u64 >> 20),
        process_ok.then_some(process.PagefileUsage as u64 >> 20),
        system_ok.then_some(system.ullAvailPhys >> 20),
        system_ok.then_some(system.ullAvailPageFile >> 20),
    ]
}

/// The card's memory in one line, in every build: the use against the
/// budget and target, the streamed textures' heaps and what they hold, the
/// compaction (`crate::mips` `compact`), the pool and the pressure. The
/// figures a run on a small card is judged by.
/// (LarpCity PR #5691.)
fn summary(level: u32, pool: u64, pool_budget: u64, refused: u64, f: Figures, interval: BudgetWindow) {
    let mb = |b: u64| b >> 20;
    let (heaps, taken) = crate::texheap::blocks()
        .zip(crate::texheap::bytes())
        .map_or((0, 0), |([_, pooled, all], [_, taken])| (pooled, taken.saturating_sub(all.saturating_sub(pooled))));
    let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
    let a = crate::hostmem::now();
    let pools = a
        .largest(crate::hostmem::Place::Card)
        .iter()
        .map(|(pool, bytes)| format!("{pool:?} {}", mb(*bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let free = mb(a.free[crate::hostmem::Place::Card as usize]);
    let [placed_card_free_mb, placed_fixed_tiles_free_mb, placed_geometry_tiles_free_mb] =
        crate::heaps::card_free_mb();
    let rt = crate::rt::memory();
    #[cfg(windows)]
    let [ram_mb, committed_mb, pc_ram_free_mb, pc_commit_free_mb] = host_memory_mb();
    #[cfg(not(windows))]
    let [ram_mb, committed_mb, pc_ram_free_mb, pc_commit_free_mb] = [None::<u64>; 4];
    // What only grows, said with the rest so a long run's lines show a
    // leak's size (vodka #3630): the placed textures' host copies, the idle
    // host lists, the pooled allocators and the copies outside buffers.
    let [placed_hosted, placed_bytes] = crate::resource::placed_census();
    tracing::info!(
        pools = %pools,
        ram_mb,
        committed_mb,
        pc_ram_free_mb,
        pc_commit_free_mb,
        free_in_layer_heaps_mb = free,
        placed_card_free_mb,
        placed_fixed_tiles_free_mb,
        placed_geometry_tiles_free_mb,
        card_mb = mb(f.used),
        unattributed_card_mb = a.unattributed_card_mb(f.used),
        budget_mb = mb(f.budget),
        target_mb = mb(f.target()),
        budget_samples = interval.samples,
        over_target_samples = interval.over_target,
        at_budget_samples = interval.at_budget,
        min_headroom_mb = interval.min_headroom_mb,
        window_refused = interval.refused,
        heaps_mb = mb(heaps),
        taken_mb = mb(taken),
        kept_mb = mb(crate::mips::kept_bytes()),
        moved,
        moved_mb = mb(moved_bytes),
        dropped,
        no_room,
        pool_mb = mb(pool),
        pool_budget_mb = mb(pool_budget),
        refused,
        level,
        // (Each host pipeline's code lies in the card's memory in no pool:
        // what the driver holds grows with them.)
        pipelines = { let [made, loaded, ..] = crate::pipeline::host_counts(); made + loaded },
        // What only grows, with the rest, so a long run's lines show a leak's
        // size (vodka-rdna's cardmem long-run keys, adapted).
        placed_textures = PLACED_TOTAL.load(Relaxed),
        // (vodka #3630)
        placed_hosted,
        placed_hosted_mb = mb(placed_bytes),
        idle_lists = crate::list::idle_lists(),
        pooled_allocators = crate::allocators::pooled(),
        loose_windows = crate::shadow::loose_windows(),
        rt_slabs = mb(rt.slabs),
        rt_leased = mb(rt.leased),
        rt_slab_count = rt.slab_count,
        rt_own_slabs = rt.own_slabs,
        rt_title_in_slabs = mb(rt.title_in_slabs),
        rt_positions_held = mb(rt.positions_held),
        rt_positions_used = mb(rt.positions_used),
        rt_blocks_held = mb(rt.blocks_held),
        rt_transient = mb(rt.transient),
        rt_live_tables = mb(rt.live_tables),
        compact_unread = rt.compact_unread,
        compacted = rt.compacted,
        compacted_from_mb = mb(rt.compacted_from),
        compacted_to_mb = mb(rt.compacted_to),
        compactions_abandoned = rt.compactions_abandoned,
        "card memory summary"
    );
    // LARP_LOG_STREAM_PRESSURE=1 adds placement counters to the regular
    // pressure diagnostics without changing the pressure policy.
    #[cfg(feature = "diagnostics")]
    placeline::pressure_log::summary();
}

/// The streaming pressure's level now, for the menu and the panel.
/// (LarpCity PR #5691.)
pub fn pressure_level() -> u32 {
    PRESSURE_LEVEL.load(Relaxed) as u32
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        "not in effect: the title's band choice is not the layer's on this build".to_owned()
    }
}

/// Whether the streamed textures' heaps may grow by `bytes`: the use, with
/// heap growth and copies admitted since the last look, stays within the
/// target. With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    may_grow_after(look(), crate::texheap::bytes().map(|[heaps, _]| heaps), bytes)
}

/// [`may_grow`] given the look (figures, heaps' bytes at it, copies
/// admitted since) and the heaps' bytes now.
fn may_grow_after((figures, at_look, placed): (Option<Figures>, u64, u64), heaps: Option<u64>, bytes: u64) -> bool {
    let Some(f) = figures else { return true };
    let grown = heaps.map_or(0, |heaps| heaps.saturating_sub(at_look));
    fits_growth(f.target(), f.used, placed, grown, bytes)
}

fn fits_growth(target: u64, used: u64, placed: u64, grown: u64, bytes: u64) -> bool {
    u128::from(used) + u128::from(placed) + u128::from(grown) + u128::from(bytes) <= u128::from(target)
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under four fifths of the budget ([`placement_cap`]). Copies are made as
/// the world loads, before its textures and targets are on the card: the
/// fifth is theirs.
/// With no figures, it may. What was allowed since the frame's look is
/// counted with the use: a load makes many copies between two looks.
pub(crate) fn may_place(bytes: u64) -> bool {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    let Some(f) = look.figures else { return true };
    if bytes > placement_room_since(f, look.placed, upscaler_on()) {
        return false;
    }
    look.placed += bytes;
    true
}

fn placement_room_since(f: Figures, placed: u64, upscaler: bool) -> u64 {
    placement_cap(f.budget, upscaler).saturating_sub(f.used.saturating_add(placed))
}

/// What the copies leave on a card under [`SHARE_UNDER`] for Ray
/// Reconstruction or frame generation, past the fifth: their own targets
/// and input copies, and what NGX and Streamline make for themselves, which
/// no pool names. An estimate, not a measurement: at a 1440p render the
/// guides are about 100 MB and frame generation's input copies 30 to 45 MB
/// a frame held, and the runtimes' own share is not reported.
const UPSCALER_ROOM: u64 = 512 << 20;

/// The use the copies placed on the card may bring the card's to: four
/// fifths of the budget, less [`UPSCALER_ROOM`] on a card under
/// [`SHARE_UNDER`] with Ray Reconstruction or frame generation on. A copy
/// past it is placed in the PC's memory, which costs reads over the bus;
/// past the budget the system pages and the device is removed.
fn placement_cap(budget: u64, upscaler: bool) -> u64 {
    let cap = budget / 10 * 8;
    if upscaler && budget < SHARE_UNDER { cap.saturating_sub(UPSCALER_ROOM) } else { cap }
}

/// Whether Ray Reconstruction or frame generation is on, so takes card
/// memory of its own ([`placement_cap`]).
fn upscaler_on() -> bool {
    crate::rr::ready() || crate::dlssfg::generated_each() > 0
}

/// Start checking for stranded texture memory once sampled use passes the
/// copy placement cap, or sooner if the card is within 256 MiB of its target.
/// A copy can still spill earlier because [`may_place`] also counts the
/// request and placements since the sample. Adapted from Arkenoz's VODKA #1008.
pub(crate) fn compaction_threshold(f: Figures) -> u64 {
    compaction_threshold_for(f, upscaler_on())
}

pub(crate) fn compaction_threshold_for(f: Figures, upscaler: bool) -> u64 {
    f.target().saturating_sub(256 << 20).min(placement_cap(f.budget, upscaler))
}

fn placement_room() -> u64 {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    look.figures.map_or(0, |f| placement_room_since(f, look.placed, upscaler_on()))
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`SHARE_UNDER`], or — above it — whose pool's members
/// would take over a fifth of the budget by need ([`share_pool_of`],
/// larpcity/larp #6849, GPL-3.0). Sharing saves memory and nothing else,
/// so a card with room keeps a host copy of its own for each resource.
/// `LARP_ALIAS_SHARE=1` or `0` says it for the run, whatever the card.
pub(crate) fn share_pool() -> bool {
    share_asked().unwrap_or_else(|| {
        // By the first figures there are, and then for the run: the budget
        // moves while the title runs, and a pool laid out is not taken apart.
        static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let by_budget = match BY_BUDGET.get() {
            Some(&share) => share,
            None => usable_figures(figures()).is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
        };
        by_budget || BY_NEED.get().is_some()
    })
}

/// What `LARP_ALIAS_SHARE` says, if anything.
fn share_asked() -> Option<bool> {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    *ASKED
}

/// Whether a placement of the pool may still share by what its members
/// need ([`share_pool_of`]): only there is a placement's need worked out,
/// before its host copies are made. Only NVIDIA discrete cards were
/// measured to share above [`SHARE_UNDER`] (the fork's own platform;
/// larpcity/larp #6849 measured a 12 GB RTX 4070 SUPER at 1440p with
/// DLSS). Not before there are figures to go by.
pub(crate) fn may_share_by_need() -> bool {
    share_asked().is_none() && figures().is_some() && larp_shader::emit::host_nvidia()
}

/// Whether the members of a placement of the pool share memory, whose host
/// copies come to `own` bytes with memory of their own each: the reason,
/// if they do. Asked once for a placement, before any host copy of it is
/// made. Once one placement shares, every later one does. `budget`: the
/// card's ([`figures`]), as the caller read it for the line it logs, so the
/// line and the decision go by one figure.
pub(crate) fn share_pool_of(own: u64, budget: Option<u64>) -> Option<&'static str> {
    if usable_figures(figures()).is_some_and(|f| f.budget < SHARE_UNDER) || BY_NEED.get().is_some() {
        return Some(BY_CARD);
    }
    let why = shares_by_need(may_share_by_need(), budget?, own)?;
    Some(*BY_NEED.get_or_init(|| why))
}

/// Set by the first placement of the pool that shares by its need
/// ([`share_pool_of`]): every later one shares.
static BY_NEED: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// Why a pool shares whose members come to `own` bytes with memory of their
/// own each, on a card with `budget`: `by_need` — the card is one whose
/// pool shares by what it needs ([`may_share_by_need`]). Only under
/// [`SHARE_BY_NEED_UNDER`]: a card above it has room for the pool.
fn shares_by_need(by_need: bool, budget: u64, own: u64) -> Option<&'static str> {
    (by_need && budget < SHARE_BY_NEED_UNDER && own > budget * SHARE_OVER / 100)
        .then_some("memory of their own each would take too much of the card's budget")
}

/// The pool-sharing reason when the whole card shares ([`SHARE_UNDER`]).
const BY_CARD: &str = "the card's budget is under its line";

/// The budget from which the alias pool no longer shares by what it needs
/// ([`shares_by_need`]): a card above it has room for the pool. Sharing by
/// need was measured at budgets of 11 to 12 GB (a 12 GB RTX 4070 SUPER).
const SHARE_BY_NEED_UNDER: u64 = 16 << 30;

/// What of the card's budget the pool's host copies must come to with
/// memory of their own each before they share by need ([`shares_by_need`]).
/// Measured at 1440p with DLSS: 2,774 MiB of an 11,229 MiB budget
/// (639 members), just below the quarter the old line missed; a fifth
/// takes that pool in and leaves the smaller Series S pool alone.
const SHARE_OVER: u64 = 20;

/// Whether the card's budget is under [`SHARE_UNDER`] (e.g. 8 GB GPUs),
/// independent of `LARP_ALIAS_SHARE`: used to pick smaller streamed-texture
/// pool blocks to curb heap slack and WDDM paging near the VRAM budget.
pub(crate) fn tight_budget() -> bool {
    static TIGHT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    match TIGHT.get() {
        Some(&tight) => tight,
        None => usable_figures(figures()).is_some_and(|f| *TIGHT.get_or_init(|| f.budget < SHARE_UNDER)),
    }
}

/// The budget under which the alias pool's host copies share memory
/// ([`share_pool`]): as a Series S, with a host copy each, the layer held
/// 9.4 to 9.7 GB on the card. (The system's budget is under the card's
/// size: a card of 10 GB has about 9.)
const SHARE_UNDER: u64 = 10 << 30;

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Streamed textures placed since the start, never reset: what only grows,
/// said with the summary so a long run's lines show a leak's size.
static PLACED_TOTAL: AtomicU64 = AtomicU64::new(0);

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
    if what == PLACED {
        PLACED_TOTAL.fetch_add(n, Relaxed);
    }
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        let taken = crate::texheap::bytes().map_or(0, |[_, taken]| taken.saturating_sub(all.saturating_sub(pooled)));
        let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
        format!(
            "; the streamed textures' heaps: {blocks} blocks ({} MB pooled, {} MB of them taken), {} MB in heaps of one \
             texture; compacted since the start: {moved} textures moved ({} MB), {dropped} kept ones dropped from \
             sparse heaps, {no_room} moves with no room",
            mb(pooled),
            mb(taken),
            mb(all.saturating_sub(pooled)),
            mb(moved_bytes)
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;
    /// A Series S-like budget: what the system gives an 8 GB card.
    const EIGHT_GB_BUDGET: u64 = 71 * GIB / 10;

    #[test]
    fn zero_budget_skips_pressure_sampling_but_keeps_refusals() {
        let invalid = Figures { budget: 0, system: 0, used: 4 * GIB };
        let sample = usable_figures(Some(invalid));
        assert!(sample.is_none());
        assert_eq!(shortage(7, 2, GIB, sample.map(|f| f.target())), 7);
        let valid = Figures { budget: 3 * GIB, system: 3 * GIB, ..invalid };
        assert!(usable_figures(Some(valid)).is_some_and(|f| f.used > f.target()));
    }

    #[test]
    fn growth_counts_copies_since_sample() {
        assert!(fits_growth(100, 70, 10, 15, 5));
        assert!(!fits_growth(100, 70, 10, 15, 6));
        assert!(fits_growth(100, 70, 0, 15, 6));
        assert!(!fits_growth(u64::MAX, u64::MAX, 1, 0, 1));
    }

    #[test]
    fn heap_growth_check_counts_copies_admitted_since_the_look() {
        let f = Figures { budget: 8 * GIB, system: 8 * GIB, used: 6 * GIB };
        let room = f.target() - f.used;
        // 64 MiB of heap growth since the look, and copies admitted since.
        let grown = 64 << 20;
        let at_look = GIB;
        let heaps = Some(at_look + grown);
        assert!(may_grow_after((Some(f), at_look, 0), heaps, room - grown));
        assert!(!may_grow_after((Some(f), at_look, 1), heaps, room - grown));
        assert!(may_grow_after((Some(f), at_look, 1), heaps, room - grown - 1));
        // No figures: the system reports none, so growth is allowed.
        assert!(may_grow_after((None, at_look, u64::MAX), heaps, u64::MAX));
    }

    #[cfg(windows)]
    #[test]
    fn summary_samples_process_and_system_memory() {
        let [ram, committed, ram_free, commit_free] = host_memory_mb();
        assert!(ram.is_some_and(|mb| mb > 0));
        assert!(committed.is_some());
        assert!(ram_free.is_some());
        assert!(commit_free.is_some());
    }

    #[test]
    fn working_set_trim_requires_low_ram_and_holds_its_interval() {
        const GIB: u64 = 1 << 30;
        const MS: u64 = 30_000;
        // Comfortable RAM: never, whatever the clock says.
        assert_eq!(trim_decision(0, 60_000, Some(4 * GIB)), (false, 0));
        assert_eq!(trim_decision(99_999, 100_000, Some(6 * GIB)), (false, 99_999));
        // Unknown RAM (query refused): stay idle, keep the stamp.
        assert_eq!(trim_decision(0, 60_000, None), (false, 0));
        // Low RAM, first time: trim at once.
        assert_eq!(trim_decision(0, 60_000, Some(1 * GIB)), (true, 60_000));
        // Low RAM within the interval: hold, stamp unchanged.
        assert_eq!(trim_decision(60_000, 60_000 + MS - 1, Some(1 * GIB)), (false, 60_000));
        // Exactly the interval later: trim again, stamp moves.
        assert_eq!(trim_decision(60_000, 60_000 + MS, Some(512 << 20)), (true, 60_000 + MS));
        // The clock may go backwards under the lock: the stamp never does.
        assert_eq!(trim_decision(90_000, 10_000, Some(1 * GIB)), (true, 90_000));
        assert_eq!(trim_decision(90_000, 95_000, Some(1 * GIB)), (false, 90_000));
        // Free RAM is measured, not guessed: 2 GiB exactly is enough.
        assert_eq!(trim_decision(0, 60_000, Some(2 * GIB)), (false, 0));
        assert_eq!(trim_decision(0, 60_000, Some(2 * GIB - 1)), (true, 60_000));
    }

    #[test]
    fn budget_window_pairs_each_use_with_its_effective_budget_and_resets_after_reporting() {
        let mut window = BudgetWindow::EMPTY;
        let f = Figures { budget: 7 * GIB, system: 8 * GIB, used: 7 * GIB - (16 << 20) };
        assert!(window.observe(1, Some(f), 2).is_none());
        assert_eq!(window.min_headroom_mb, Some(16));
        let capped = Figures { budget: 5 * GIB, used: 5 * GIB, ..f };
        assert!(window.observe(2, Some(capped), 0).is_none());
        assert_eq!(window.min_headroom_mb, Some(0));
        assert!(window.observe(3, Some(Figures { used: capped.used + 1, ..capped }), 4).is_none());
        let recovered = Figures { used: f.target(), ..f };
        let (last, report) = window.observe(SUMMARY_FRAMES, Some(recovered), 1).unwrap();
        assert_eq!(last.used, f.target());
        assert_eq!(report.min_headroom_mb, Some(-1));
        assert_eq!((report.samples, report.over_target, report.at_budget, report.refused), (4, 3, 2, 7));
        assert_eq!(window, BudgetWindow::EMPTY);
        let (_, next) = window.observe(2 * SUMMARY_FRAMES, Some(f), 0).unwrap();
        assert_eq!((next.samples, next.min_headroom_mb, next.refused), (1, Some(16), 0));
    }

    #[test]
    fn budget_window_retains_refusals_and_prior_samples_until_a_valid_summary() {
        let mut window = BudgetWindow::EMPTY;
        let f = Figures { budget: 7 * GIB, system: 8 * GIB, used: 7 * GIB + 1 };
        assert!(window.observe(1, Some(f), 0).is_none());
        assert!(window.observe(SUMMARY_FRAMES, None, 12).is_none());
        assert!(window.observe(2 * SUMMARY_FRAMES, Some(Figures { budget: 0, ..f }), 3).is_none());
        let (_, report) = window.observe(3 * SUMMARY_FRAMES, Some(Figures { used: 0, ..f }), 0).unwrap();
        assert_eq!((report.samples, report.over_target, report.at_budget, report.refused), (2, 1, 1, 15));
        assert_eq!(report.min_headroom_mb, Some(-1));
    }

    #[test]
    fn a_zero_budget_is_not_a_tight_one_and_caches_only_the_first_usable_budget() {
        // (PR #3546, adapted: the caches wait for the first usable budget.)
        let roomy = Figures { budget: 14 * GIB, system: 14 * GIB, used: 4 * GIB };
        let unknown = Figures { budget: 0, system: 0, ..roomy };
        let tight = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, ..roomy };
        for (initial, expected) in [(roomy, false), (tight, true)] {
            let cache = std::sync::OnceLock::new();
            let first = |f: Figures| usable_figures(Some(f)).is_some_and(|g| *cache.get_or_init(|| g.budget < SHARE_UNDER));
            assert!(!first(unknown));
            assert_eq!(cache.get(), None, "a zero budget latches nothing");
            assert_eq!(first(initial), expected);
            assert_eq!(first(initial), expected, "the first usable budget latches for the run");
        }
        // The over-target look too only counts a usable budget.
        let unknown_over = Figures { budget: 0, system: 0, used: 4 * GIB, ..roomy };
        assert!(usable_figures(Some(unknown_over)).is_none());
        assert!(usable_figures(Some(roomy)).is_some_and(|f| f.used < f.target()));
    }

    #[test]
    fn an_eight_gb_card_keeps_room_for_the_upscaler_and_frame_generation() {
        let plain = placement_cap(EIGHT_GB_BUDGET, false);
        let upscaled = placement_cap(EIGHT_GB_BUDGET, true);
        assert_eq!(plain, EIGHT_GB_BUDGET / 10 * 8, "with neither on, as before");
        assert_eq!(plain - upscaled, UPSCALER_ROOM);
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 4 * GIB };
        assert_eq!(placement_room_since(f, 0, true), upscaled - 4 * GIB);
        assert_eq!(placement_room_since(f, 0, false), plain - 4 * GIB);
        // A placement that fits under four fifths but eats the upscaler's room is refused.
        let f = Figures { used: upscaled, ..f };
        assert_eq!(placement_room_since(f, 0, true), 0);
        assert!(placement_room_since(f, 0, false) >= UPSCALER_ROOM);
    }

    #[test]
    fn cards_with_room_place_as_before_with_the_upscaler_on() {
        for budget in [SHARE_UNDER, 15 * GIB, 16 * GIB, 22 * GIB, 24 * GIB] {
            assert_eq!(placement_cap(budget, true), budget / 10 * 8, "budget {} MB", budget >> 20);
            assert_eq!(placement_cap(budget, false), budget / 10 * 8);
        }
    }

    #[test]
    fn the_target_is_unchanged_by_the_upscaler_room() {
        // (LarpCity PR #5691: the margin is a thirty-second now.)
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 0 };
        assert_eq!(f.target(), EIGHT_GB_BUDGET - EIGHT_GB_BUDGET / 32);
    }

    #[test]
    fn compaction_threshold_aligns_with_placement_cap() {
        let card = |budget| Figures { budget, system: budget, used: 0 };
        let f = card(EIGHT_GB_BUDGET);
        let plain = compaction_threshold_for(f, false);
        assert_eq!(plain, placement_cap(f.budget, false));
        assert!(plain < f.target() - (256 << 20));
        assert_eq!(compaction_threshold_for(f, true), plain - UPSCALER_ROOM);
        for budget in [SHARE_UNDER, 16 * GIB] {
            assert_eq!(compaction_threshold_for(card(budget), true), placement_cap(budget, false));
        }
        // On a small budget the existing target margin can be tighter.
        let tiny = card(2 * GIB);
        assert_eq!(compaction_threshold_for(tiny, false), tiny.target() - (256 << 20));
        assert_eq!(compaction_threshold_for(card(256 << 20), false), 0);
    }

    // LarpCity PR #5691: the streaming pressure.
    const PRESSED: Sample = Sample { refused: 1000, pool_milli: 1000, card_floor: Some(0) };
    const CALM: Sample = Sample { refused: 0, pool_milli: 700, card_floor: Some(0) };
    const OVER_TARGET: Sample = Sample { card_floor: Some(CARD_OVER_MOST), ..CALM };

    fn run(p: &mut Pressure, s: Sample, frames: u32) -> Vec<u32> {
        (0..frames).filter_map(|_| p.step(s)).collect()
    }

    #[test]
    fn far_bands_are_thinned_first_and_the_nearest_last() {
        let bands = [0_u32, 1, 2, 3];
        for (level, expected, effective) in [
            (0, [0, 0, 0, 0], [0, 1, 2, 3]),
            (1, [1, 1, 0, 0], [0, 0, 2, 3]),
            (2, [2, 1, 1, 0], [0, 0, 1, 3]),
            (3, [3, 2, 1, 1], [0, 0, 1, 2]),
            (4, [3, 2, 2, 2], [0, 0, 0, 1]),
        ] {
            let drops = bands.map(|band| adaptive_drop(level, band));
            assert_eq!(drops, expected, "level {level}");
            assert!(drops.windows(2).all(|pair| pair[0].abs_diff(pair[1]) <= 1));
            if level > 0 {
                for band in bands {
                    let previous = adaptive_drop(level - 1, band);
                    assert!((previous..=previous + 1).contains(&drops[band as usize]));
                }
            }
            // Mirror stream_band's saturating subtraction at the call site.
            assert_eq!(bands.map(|band| band.saturating_sub(drops[band as usize])), effective);
        }
    }

    #[test]
    fn a_card_with_room_is_never_thinned() {
        let mut p = Pressure::default();
        assert!(run(&mut p, CALM, 10_000).is_empty());
        assert_eq!(p.level, 0);
    }

    #[test]
    fn budget_growth_prevents_thinning_until_the_pool_stops_growing() {
        let mut p = Pressure::default();
        let mut budget = 3977 << 20;
        for _ in 0..RAISE_FRAMES * MOST_PRESSURE {
            let next = budget + (32 << 20);
            let refused = shortage(102, 0, budget, Some(next));
            assert_eq!(p.step(Sample { refused, ..PRESSED }), None);
            budget = next;
        }
        assert_eq!(p.level, 0);
        let refused = shortage(102, 0, budget, None);
        assert_eq!(run(&mut p, Sample { refused, ..PRESSED }, RAISE_FRAMES), [1]);
        assert_eq!(shortage(102, 0, budget, Some(budget)), 102);
        assert_eq!(shortage(102, 0, budget, Some(budget - 1)), 102);
    }

    #[test]
    fn a_space_refusal_is_counted_once_across_growing_and_steady_frames() {
        for grows_first in [true, false] {
            let mut seen = Refusals::default();
            for delayed in [false, true] {
                let mut charges = 0;
                for i in 0..2 {
                    let grows = grows_first == (i == 0);
                    let budget = seen.budget + u64::from(grows);
                    let space = seen.space + u64::from(delayed == (i == 1));
                    let d = seen.sample(budget, space);
                    let next = (d.budget > 0).then_some(2);
                    charges += shortage(d.budget + d.space, d.space, 1, next);
                }
                assert_eq!(charges, 1);
            }
        }
    }

    #[test]
    fn pool_growth_does_not_hide_arena_or_card_pressure() {
        let mut p = Pressure::default();
        let mixed = shortage(102, 2, 4 * GIB, Some(4 * GIB + (32 << 20)));
        assert_eq!(mixed, 2);
        assert_eq!(run(&mut p, Sample { refused: mixed, ..PRESSED }, RAISE_FRAMES), [1]);
        let covered = shortage(102, 0, 4 * GIB, Some(4 * GIB + (32 << 20)));
        let over = Sample { refused: covered, card_floor: Some(CARD_OVER_MOST), ..PRESSED };
        assert_eq!(run(&mut p, over, RAISE_FRAMES * MOST_PRESSURE), [CARD_OVER_MOST]);
    }

    #[test]
    fn refusals_raise_fast_and_calm_lowers_slowly() {
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // Held at the most.
        assert!(run(&mut p, PRESSED, 1000).is_empty());
        // Without a usable card budget a full pool still holds the level.
        assert!(run(&mut p, Sample { pool_milli: 990, card_floor: None, ..CALM }, 10_000).is_empty());
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES - 1), Vec::<u32>::new());
        assert_eq!(run(&mut p, CALM, 1), [3]);
        // The card past its target presses as refusals do.
        let mut q = Pressure::default();
        assert_eq!(run(&mut q, OVER_TARGET, RAISE_FRAMES), [1]);
    }

    #[test]
    fn a_busy_pool_recovers_every_150_calm_frames_at_or_below_target() {
        let card = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 0 };
        let sample = |used| Sample {
            pool_milli: 920,
            card_floor: Some(Figures { used, ..card }.pressure_floor()),
            ..CALM
        };
        for used in [card.target(), card.target() - 1] {
            let mut p = Pressure::default();
            assert_eq!(run(&mut p, sample(card.budget + 1), RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
            assert_eq!(adaptive_drop(p.level, 3), 2);
            assert!(run(&mut p, sample(card.target() + 1), 600).is_empty());
            for (level, near_drop) in [(3, 1), (2, 0), (1, 0), (0, 0)] {
                assert!(run(&mut p, sample(used), 149).is_empty());
                assert_eq!(p.step(sample(used)), Some(level));
                assert_eq!(adaptive_drop(p.level, 3), near_drop);
            }
        }
    }

    #[test]
    fn a_small_cards_target_leaves_a_thirty_second_of_its_budget() {
        let f = |budget: u64| Figures { budget, system: budget, used: 0 };
        // A 6 GB laptop's budget: 5226 MB, the target 163 MB under it.
        assert_eq!(f(5226 << 20).target() >> 20, 5226 - 5226 / 32 - 1);
        // A small budget keeps the least margin.
        assert_eq!(f(4096 << 20).target(), (4096 - 160) << 20);
        // A large one a thirty-second.
        assert_eq!(f(16 << 30).target(), (16 << 30) - (512 << 20));
    }

    #[test]
    fn the_card_past_its_target_thins_far_bands_only_and_holds() {
        let mut p = Pressure::default();
        // Raised to the card's most and held there, however long.
        assert_eq!(run(&mut p, OVER_TARGET, 100_000), (1..=CARD_OVER_MOST).collect::<Vec<_>>());
        // Refusals raise past it; the card past its target alone then
        // lowers back to its most, not below.
        let hot = Sample { refused: 5, ..OVER_TARGET };
        assert_eq!(run(&mut p, hot, RAISE_FRAMES * 2), [3, 4]);
        let levels = run(&mut p, OVER_TARGET, 1_000_000);
        assert_eq!(levels.last(), Some(&CARD_OVER_MOST));
        assert!(levels.iter().all(|&l| l >= CARD_OVER_MOST));
    }

    #[test]
    fn only_usage_past_a_valid_budget_can_thin_near_bands_without_refusals() {
        for budget in [EIGHT_GB_BUDGET, 16 * GIB] {
            let f = Figures { budget, system: budget, used: 0 };
            for (used, floor) in [
                (0, 0),
                (f.target(), 0),
                (f.target() + 1, 2),
                (budget, 2),
                (budget + 1, 4),
            ] {
                assert_eq!(Figures { used, ..f }.pressure_floor(), floor);
            }
        }
        assert_eq!(Figures { budget: 0, system: 0, used: GIB }.pressure_floor(), 0);
    }

    #[test]
    fn a_series_x_pool_at_1440p_with_dlss_shares_above_one_fifth_of_the_budget() {
        // larpcity/larp #6849's measurement: 639 members on a 12 GB RTX 4070
        // SUPER, 1968x1104 upscaled to 2560x1440.
        let mib = |n: u64| n << 20;
        assert!(shares_by_need(true, mib(11229), mib(2774)).is_some());
        assert!(shares_by_need(true, mib(12000), mib(2400)).is_none());
        assert!(shares_by_need(true, mib(12000), mib(2400) + 1).is_some());
        assert!(shares_by_need(true, mib(15200), mib(2774)).is_none());
        assert!(shares_by_need(false, mib(11229), mib(2774)).is_none());
        // A card above the by-need line never shares by need.
        assert!(shares_by_need(true, mib(17000), mib(5000)).is_none());
    }

    #[test]
    fn sustained_card_overruns_raise_to_four_then_recover_through_the_margin() {
        // #1905: both the moving DXGI budget and a lower launch cap.
        for (budget, used) in [(6629_u64, 6813_u64), (5800, 6377)] {
            let f = Figures { budget: budget << 20, system: 6629 << 20, used: used << 20 };
            let over = Sample { card_floor: Some(f.pressure_floor()), ..CALM };
            let mut p = Pressure::default();
            for level in 1..=4 {
                assert!(run(&mut p, over, RAISE_FRAMES - 1).is_empty());
                assert_eq!(p.step(over), Some(level));
            }
            assert!(run(&mut p, over, 10_000).is_empty());
            let margin = Sample { card_floor: Some(Figures { used: f.budget, ..f }.pressure_floor()), ..CALM };
            assert_eq!(run(&mut p, margin, LOWER_FRAMES * 3), [3, 2]);
            assert_eq!(run(&mut p, CALM, LOWER_FRAMES * 2), [1, 0]);
        }
    }

    /// vodka #2669 (refs #2503, #2654, #2883): a card-only raise to 3/4
    /// (the levels that thin the *nearest* band) unwinds after the usual
    /// calm once the card is back under its budget, while a level the
    /// pool's refusals raised to is held: a full pool that keeps refusing
    /// needs it. Our tree took #6865's calm test (no pool_milli), so the
    /// hold is by `refused_level` alone.
    #[test]
    fn card_only_near_band_thinning_unwinds_with_a_full_pool() {
        let mut p = Pressure::default();
        let over = Sample { card_floor: Some(MOST_PRESSURE), ..CALM };
        assert_eq!(run(&mut p, over, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // The card back within budget but past the target holds only 2.
        let margin = Sample { card_floor: Some(CARD_OVER_MOST), ..CALM };
        assert_eq!(run(&mut p, margin, LOWER_FRAMES * 8), [3, 2]);
        assert!(run(&mut p, margin, 10_000).is_empty());
        assert_eq!(p.level, CARD_OVER_MOST);
        // A refusal-raised level is held while the refusals continue, and
        // still unwinds (as ever, larp #6865's calm) once they stop.
        let mut q = Pressure::default();
        assert_eq!(run(&mut q, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        assert!(run(&mut q, PRESSED, 10_000).is_empty());
        let unwound = run(&mut q, CALM, LOWER_FRAMES * 8);
        assert_eq!(unwound, [3, 2, 1, 0]);
        assert_eq!(q.level, 0);
    }

    /// #2766: with `LARP_NEAR_THIN_OVER_BUDGET=0` a card past its budget
    /// alone stops at v0.7.1's level 2 (the nearest band whole) and goes
    /// back down once under the target; refusals still reach level 4.
    #[test]
    fn capped_card_overrun_holds_the_nearest_band() {
        assert_eq!(over_budget_floor_for(None), MOST_PRESSURE);
        assert_eq!(over_budget_floor_for(Some("1")), MOST_PRESSURE);
        for off in ["0", " 0 ", "off", "false", "no"] {
            assert_eq!(over_budget_floor_for(Some(off)), CARD_OVER_MOST, "{off:?}");
        }
        let f = Figures { budget: 6629 << 20, system: 6629 << 20, used: 6813 << 20 };
        assert!(f.over_budget());
        assert_eq!(f.pressure_floor_capped(MOST_PRESSURE), MOST_PRESSURE);
        let over = Sample { card_floor: Some(f.pressure_floor_capped(CARD_OVER_MOST)), ..CALM };
        assert_eq!(over.card_floor, Some(CARD_OVER_MOST));
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, over, 100_000), [1, 2]);
        // Refusals are not capped.
        assert_eq!(run(&mut p, Sample { refused: 1, ..over }, RAISE_FRAMES * 2), [3, 4]);
        assert_eq!(run(&mut p, over, LOWER_FRAMES * 4), [3, 2]);
        // Under the target again: back to the title's own choice.
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES * 8), [1, 0]);
    }

    #[test]
    fn brief_budget_crossings_reset_the_raise_and_recovery_timers() {
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, OVER_TARGET, RAISE_FRAMES * 2), [1, 2]);
        let over = Sample { card_floor: Some(MOST_PRESSURE), ..CALM };
        for _ in 0..10 {
            assert!(run(&mut p, over, RAISE_FRAMES - 1).is_empty());
            assert_eq!(p.step(OVER_TARGET), None);
        }
        assert_eq!(run(&mut p, over, RAISE_FRAMES * 2), [3, 4]);
        assert!(run(&mut p, OVER_TARGET, LOWER_FRAMES - 1).is_empty());
        assert_eq!(p.step(over), None);
        assert!(run(&mut p, OVER_TARGET, LOWER_FRAMES - 1).is_empty());
        assert_eq!(p.step(OVER_TARGET), Some(3));
        assert_eq!(run(&mut p, over, RAISE_FRAMES), [4]);
        assert!(run(&mut p, OVER_TARGET, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(p.step(OVER_TARGET), Some(3));
    }

    #[test]
    fn a_lowering_undone_soon_after_asks_for_a_longer_calm() {
        let mut p = Pressure::default();
        run(&mut p, PRESSED, RAISE_FRAMES * 2);
        assert_eq!(p.level, 2);
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES), [1]);
        // Pressed again at once: a bounce.
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES), [2]);
        assert_eq!(p.bounces, 1);
        assert!(run(&mut p, CALM, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(run(&mut p, CALM, 1), [1]);
        // Bounces are bounded.
        for _ in 0..10 {
            run(&mut p, PRESSED, RAISE_FRAMES);
            run(&mut p, CALM, LOWER_FRAMES << MOST_BOUNCES);
        }
        assert!(p.bounces <= MOST_BOUNCES);
    }
}

/// The shared segment's tightness, adapted from larpcity/larp 34e3c363
/// (#6911, GPL-3.0-or-later, same lineage; source of record:
/// heicfast/larp-archive).
#[cfg(test)]
mod non_local_tight_tests {
    use super::non_local_tight;

    const GIB: u64 = 1 << 30;

    #[test]
    fn tight_starts_at_ninety_five_percent_of_the_shared_budget() {
        assert!(!non_local_tight(None), "no segment reported is not tight");
        assert!(!non_local_tight(Some((0, 0))), "no budget is not tight");
        assert!(!non_local_tight(Some((16 * GIB, 0))));
        assert!(!non_local_tight(Some((16 * GIB, 15 * GIB))), "94% is not tight");
        assert!(non_local_tight(Some((20 * GIB, 19 * GIB))), "95% is tight");
        assert!(non_local_tight(Some((20 * GIB, 20 * GIB))), "at the budget is tight");
        assert!(non_local_tight(Some((20 * GIB, 22 * GIB))), "past the budget is tight");
    }
}

/// The WDDM spill guard's state machine (vodka PR #4926): mid-VRAM cards
/// only, one warning per over-budget episode, trims on a cooldown.
#[cfg(test)]
mod wddm_spill_guard_tests {
    use super::{Figures, SPILL_SUSTAINED_LOOKS, SPILL_TRIM_COOLDOWN_LOOKS, WddmSpillAction, WddmSpillGuard};

    #[test]
    fn warns_once_and_cools_down_on_mid_vram_cards() {
        let mut guard = WddmSpillGuard::new();
        let mut excluded = WddmSpillGuard::new();
        let over = Figures { budget: 11 << 30, system: 11 << 30, used: (11 << 30) + (256 << 20) };
        let under = Figures { budget: 11 << 30, system: 11 << 30, used: 10 << 30 };
        let card_12gb = 12 << 30;
        let card_24gb = 24 << 30;

        // 24 GB card is outside [7, 17] GiB eligibility.
        for _ in 0..(SPILL_SUSTAINED_LOOKS + 5) {
            assert_eq!(excluded.observe(card_24gb, over), WddmSpillAction::default());
        }

        // First SPILL_SUSTAINED_LOOKS - 1 looks accumulate streak without trimming.
        for i in 1..SPILL_SUSTAINED_LOOKS {
            let a = guard.observe(card_12gb, over);
            assert_eq!(a, WddmSpillAction { warn: false, trim: false, sustained: i });
        }

        // Reaching SPILL_SUSTAINED_LOOKS warns once and requests trim.
        let trigger = guard.observe(card_12gb, over);
        assert_eq!(trigger, WddmSpillAction { warn: true, trim: true, sustained: SPILL_SUSTAINED_LOOKS });

        // Cooldown prevents spamming trims while still over budget.
        for _ in 0..SPILL_TRIM_COOLDOWN_LOOKS {
            let a = guard.observe(card_12gb, over);
            assert!(!a.warn);
            assert!(!a.trim);
        }

        // After cooldown expires, trim fires again without re-warning.
        let again = guard.observe(card_12gb, over);
        assert!(!again.warn);
        assert!(again.trim);

        // Dropping back under budget resets streak.
        let calm = guard.observe(card_12gb, under);
        assert_eq!(calm, WddmSpillAction { warn: false, trim: false, sustained: 0 });
    }
}
