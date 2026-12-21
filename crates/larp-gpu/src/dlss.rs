//! NVIDIA DLSS in place of the title's FidelityFX upscaler
//! (on by default; `LARP_UPSCALER=off` leaves the title as it is).
//!
//! The title calls FidelityFX through four imports of
//! `amd_fidelityfx_loader_xbox.dll`; `apps/larp` puts [`create_context`],
//! [`destroy_context`], [`query`] and [`dispatch`] in their slots, so the
//! console's FidelityFX code never runs. The descriptions are FidelityFX's
//! public API (`ffx_api.h`, `ffx_upscale.h`): a context is an object of
//! ours, made for DLSS as the upscaler taken when the title makes it. The
//! jitter queries are answered as FSR answers them, and a dispatch is a DLSS
//! evaluation recorded into the title's host list where the dispatch
//! stands. The title picks the FidelityFX path
//! only on a Series S; `apps/larp` detours its pick, after [`prepare`]
//!
//!
//! Which upscaler answers (the title's own or DLSS), and at what part
//! of the output size the title renders for DLSS, is asked for at any
//! time ([`ask_upscaler`], [`ask_scale`]: the layer's settings) and taken up
//! where the title takes up its own
//! settings: at its start and at its frame reset, which makes the
//! render-size targets, the upscaler and its context again from sizes it
//! asks for anew: every reset
//! destroys the title's FidelityFX context and makes it again (its callback
//! 18, "FidelityFX upscaler (FSR)"), so a change of upscaler is
//! a context of the other kind. The reset's
//! callback that sets those sizes is detoured ([`resetting`]) and what is
//! asked is taken there, so every size the reset reads is the new one and
//! none read before it is; outside a reset the title is answered as it was
//! at the last. A change asks the title for the reset by the request its
//! own settings raise, on the title's render thread as it begins a frame
//! ([`render_frame_begins`]). The thread matters: the render thread tests
//! the request twice at a frame's end, before and after it lets the update
//! thread go on. A reset found at the first test runs while the update
//! thread waits; one found only at the second runs while the update thread
//! builds the next frame, which is then recorded with pointers the reset
//! freed (the cascade shadows' shader instance, for one). Raised on the
//! render thread at its frame's begin, the request is there at the first test.
//!
//! NGX is called by function pointer from the driver's core library
//! (`_nvngx.dll`), not linked: nothing of NVIDIA's is part of this program.
//! Its parameter maps are a C++ interface, called through its table of
//! virtual functions, whose layout is checked at start ([`Layout`]).

// The FidelityFX ABI the title calls: every exported entry point takes the
// title's raw pointers (clippy::not_unsafe_ptr_arg_deref is the point of it).
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::{Acquire, AcqRel, Relaxed, Release}};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use windows::core::Interface;

use crate::console::Console;
use crate::object::This;

mod bias_mask;
pub mod nr;

/// The title's upscaler is answered by DLSS where the host has one
/// (checked when the title loads; with neither, the title keeps its own).
/// `LARP_UPSCALER=off` or `=0` leaves the title's own, unhooked.
pub fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| wanted_for(std::env::var("LARP_UPSCALER").ok().as_deref()))
}

/// [`wanted`] for the variable's value: every value but `off` or `0` — the
/// settings' off by its text or its number (Legend d9259d4, larp #1656's
/// ask: `LARP_UPSCALER=0` used to load and hook NGX anyway).
fn wanted_for(value: Option<&str>) -> bool {
    value.is_none_or(|v| {
        let v = v.trim();
        !(v.eq_ignore_ascii_case("off") || v == "0")
    })
}

/// The upscalers: the title's own (TAA2) or DLSS.
pub const OWN: u32 = 0;
pub const DLSS: u32 = 1;
/// Asked for: the default ([`ask_upscaler`]).
const DEFAULT: u32 = u32::MAX;

/// What is asked for: the upscaler, and the render size as a part of the
/// output size (an `f32`'s bits).
static ASKED_UPSCALER: AtomicU32 = AtomicU32::new(DEFAULT);
static ASKED_SCALE: AtomicU32 = AtomicU32::new(0x3F00_0000);

/// What the title is answered with: the scale's bits, the upscaler above
/// them ([`UPSCALER_SHIFT`]); nothing until the title first asks.
static TAKEN: AtomicU64 = AtomicU64::new(NOT_TAKEN);
const NOT_TAKEN: u64 = u64::MAX;
const UPSCALER_SHIFT: u32 = 32;

/// Why DLSS, by its number less one, cannot answer in this run.
static MISSING: [OnceLock<String>; 1] = [const { OnceLock::new() }; 1];

/// The title's request for its frame reset (`g_frame_reset_request`, a
/// byte), as an address; 0 where the reset is not hooked, and what is asked
/// later than the start is then for the next start.
static RESET_REQUEST: AtomicUsize = AtomicUsize::new(0);

/// The title's render thread tells its frames' begins
/// ([`render_frame_begins`]); without them the request is not raised.
static RENDER_THREAD: AtomicBool = AtomicBool::new(false);

/// Why DLSS does not answer in this run, where it cannot.
static NOT_USED: OnceLock<String> = OnceLock::new();

/// Tile edge used by the title's spatial filters and sixteenth-size targets.
const GRID: i32 = 16;

/// Whether `upscaler` can answer in this run.
fn ready(upscaler: u32) -> bool {
    match upscaler {
        DLSS => NGX.get().is_some(),
        _ => true,
    }
}

fn name(upscaler: u32) -> &'static str {
    match upscaler {
        DLSS => "DLSS",
        _ => "the title's own",
    }
}

/// The upscaler of what is asked or taken.
fn upscaler_of(taken: u64) -> u32 {
    (taken >> UPSCALER_SHIFT) as u32
}

/// The upscaler asked for, as it can answer: the default is DLSS where it
/// is ready, else the title's own; one asked that is
/// not ready leaves the title's own ([`status`] says why).
fn asked_upscaler() -> u32 {
    resolve_upscaler(ASKED_UPSCALER.load(Relaxed), ready)
}

// The one host backend this fork carries is DLSS (vodka also probes FSR
// and XeSS for the default ask); the default arm keeps this fork's
// existing behaviour of asking for DLSS unconditionally.
fn resolve_upscaler(requested: u32, available: impl Fn(u32) -> bool) -> u32 {
    match requested {
        DEFAULT => DLSS,
        // Only this fork's known backends resolve; an unknown id is the
        // title's own path even when the probe claims it available
        // (the adapted evidence test's `7` case).
        u if (u == DLSS || u == OWN) && available(u) => u,
        _ => OWN,
    }
}

#[test]
fn evidence_resolves_auto_and_explicit_backends_like_play() {
    assert_eq!(resolve_upscaler(DEFAULT, |_| true), DLSS);
    assert_eq!(resolve_upscaler(DLSS, |u| u != DLSS), OWN);
    assert_eq!(resolve_upscaler(DLSS, |_| true), DLSS);
    assert_eq!(resolve_upscaler(OWN, |_| true), OWN);
    assert_eq!(resolve_upscaler(7, |_| true), OWN);
}

// Play has already probed the runtimes. Full only needs to probe the
// requested candidates, once, after offline preparation has finished.
pub(crate) fn evidence_upscaler(requested: Option<u32>, offline: bool) -> u32 {
    if !wanted() || NOT_USED.get().is_some() {
        return OWN;
    }
    resolve_upscaler(requested.unwrap_or(DEFAULT), |u| {
        ready(u) || (offline && u == DLSS && prepare().is_ok())
    })
}

/// The settled output, only after the host has enlarged the write-combined
/// heap and alias pool and checked the back-buffer budget for this size.
/// Missing hooks, a partial patch or an unknown build leave this unset.
static BUDGETED_OUTPUT: OnceLock<(u32, u32)> = OnceLock::new();

/// Called once by the host's first settings apply after all budget patches succeed.
pub fn render_pools_ready(width: u32, height: u32) {
    if BUDGETED_OUTPUT.set((width, height)).is_ok()
        && TAKEN.load(Relaxed) == NOT_TAKEN && SIZES.load(Relaxed) == 0
        && RESET_REQUEST.load(Relaxed) != 0
        && let Some(scale) = dlss_mip_scale(selection(), None)
    {
        crate::mip_bias::set_scale(Some(scale));
    }
}

/// Series S needs the enlarged pools even when the output is a stock size.
/// Limit native mode to the output presets through 1440p.
fn native_allowed(console: Console, upscaler: u32, output: Option<(u32, u32)>) -> bool {
    console == Console::SeriesX
        || (upscaler == DLSS
            && matches!(output, Some((1280, 720 | 800) | (1664, 936) | (1680, 1050) | (1920, 1080 | 1200) | (2560, 1440))))
}

/// The same decision for F10 and the next frame reset, including Auto's
/// actual backend and the output the title settled on.
pub fn native_available() -> bool {
    let backend = if NOT_USED.get().is_some() { OWN } else { asked_upscaler() };
    native_allowed(crate::console::current(), backend, BUDGETED_OUTPUT.get().copied())
}

// Keep the previous Series S guard for custom near-native scales. Only
// exactly 1.0 opts into DLAA, including LARP_UPSCALER_SCALE overrides.
const NATIVE: f32 = 0.98;
const QUALITY: f32 = 2.0 / 3.0;

fn resolved_scale(scale: f32, console: Console, upscaler: u32, output: Option<(u32, u32)>) -> f32 {
    if console == Console::SeriesS && scale >= NATIVE && (scale != 1.0 || !native_allowed(console, upscaler, output)) {
        return QUALITY;
    }
    scale
}

fn asked_for() -> u64 {
    let upscaler = asked_upscaler();
    let scale = f32::from_bits(ASKED_SCALE.load(Relaxed));
    let scale = resolved_scale(scale, crate::console::current(), upscaler, BUDGETED_OUTPUT.get().copied());
    u64::from(scale.to_bits()) | u64::from(upscaler) << UPSCALER_SHIFT
}

fn native_fallback(taken: u64) -> bool {
    crate::console::current() == Console::SeriesS
        && upscaler_of(taken) != OWN
        && f32::from_bits(ASKED_SCALE.load(Relaxed)) >= NATIVE
        && f32::from_bits(taken as u32) == QUALITY
}

/// Asks for an upscaler: [`OWN`] or [`DLSS`]; `None` (or any other
/// number) for the default. From any thread, taken at the title's frame
/// reset (module comment).
pub fn ask_upscaler(which: Option<u32>) {
    let which = which.filter(|w| matches!(*w, OWN | DLSS)).unwrap_or(DEFAULT);
    ASKED_UPSCALER.store(which, Relaxed);
}

/// `upscaler` ([`DLSS`]) cannot answer in this run: why, for
/// [`status`].
pub fn missing(upscaler: u32, why: &str) {
    if let Some(slot) = upscaler.checked_sub(1).and_then(|i| MISSING.get(i as usize)) {
        let _ = slot.set(why.to_owned());
    }
}

/// Asks for a render size of `scale` of the output size (see
/// [`render_size`]); from any thread, taken at the title's frame
/// reset. The title's own asks go here: what it set is the dynamic
/// render scale's ceiling; the controller climbs back to it and waits
/// (crate::drs).
pub fn ask_scale(scale: f64) {
    ASKED_SCALE.store((scale as f32).to_bits(), Relaxed);
    crate::drs::user_changed(scale);
}

/// The dynamic render scale controller's own ask (crate::drs): the
/// render size moves, but the user's ceiling stands — the controller
/// steps toward it, never past it. Deliberately does NOT re-enter
/// `drs::user_changed`: the controller asks with its drift lock
/// released, and its own step must not reset the controller.
pub(crate) fn ask_scale_controlled(scale: f64) {
    ASKED_SCALE.store((scale as f32).to_bits(), Relaxed);
}

/// The scale the title last asked for (`ask_scale`), as set.
pub fn asked_scale_value() -> f64 {
    f64::from(f32::from_bits(ASKED_SCALE.load(Relaxed)))
}

/// The title's frame reset is hooked ([`resetting`] is called from it) and
/// its request is the byte at `request`.
pub fn reset_hooked(request: usize) {
    RESET_REQUEST.store(request, Relaxed);
    // Both upscaler hooks are installed and the title has not started.
    if let Some(scale) = dlss_mip_scale(selection(), None) {
        crate::mip_bias::set_scale(Some(scale));
    }
}

/// The begin of the render thread's frames is hooked
/// ([`render_frame_begins`] is called from it).
pub fn render_thread_hooked() {
    RENDER_THREAD.store(true, Relaxed);
}

/// DLSS cannot answer in this run: why, for [`status`].
pub fn not_used(why: &str) {
    let _ = NOT_USED.set(why.to_owned());
}

/// `Not there: {why}.` naming the upscaler whose runtime reported the
/// error, when the asked-for one has a recorded detail (vodka a99e7d9's
/// `unavailable`, reduced to this fork's single-DLSS MISSING table).
fn unavailable(asked: u32, why: &str) -> String {
    let detail = asked
        .checked_sub(1)
        .and_then(|i| MISSING.get(i as usize))
        .and_then(|slot| slot.get());
    match detail {
        Some(error) => format!("Not there: {why}. {}: {error}.", name(asked)),
        None => format!("Not there: {why}."),
    }
}

/// What is asked for is taken while the title runs.
pub fn live() -> bool {
    NOT_USED.get().is_none() && RESET_REQUEST.load(Relaxed) != 0 && RENDER_THREAD.load(Relaxed)
}

/// For the settings menu: how the upscaler stands against what was asked
/// for: which answers, why one asked is not there, or
/// when what is asked is taken; empty with nothing to say.
pub fn status() -> String {
    if let Some(why) = NOT_USED.get() {
        return unavailable(ASKED_UPSCALER.load(Relaxed), why);
    }
    let mut said = Vec::new();
    let asked = ASKED_UPSCALER.load(Relaxed);
    if matches!(asked, DLSS) && !ready(asked) {
        let why = MISSING[asked as usize - 1].get().map_or("not readied", String::as_str);
        said.push(format!("{} not there: {why}.", name(asked)));
    }
    match TAKEN.load(Relaxed) {
        taken if taken != NOT_TAKEN && taken != asked_for() => {
            said.push(if live() { "Waits for the title's frame reset." } else { "Taken at the next start." }.to_owned());
        }
        taken if taken != NOT_TAKEN && native_fallback(taken) => {
            said.push("Series S native mode unavailable. Using Quality.".to_owned());
        }
        taken => {
            if upscaler_of(if taken == NOT_TAKEN { asked_for() } else { taken }) == DLSS {
                said.push("DLSS answers.".to_owned());
            }
        }
    }
    said.join(" ")
}

/// What the title is answered with: at its first question what is asked,
/// from then on what its last frame reset took ([`resetting`]).
fn taken() -> u64 {
    let asked = asked_for();
    match TAKEN.compare_exchange(NOT_TAKEN, asked, Relaxed, Relaxed) {
        Ok(_) => asked,
        Err(taken) => taken,
    }
}

/// The title's render thread begins a frame: while what is asked is not
/// what the title was answered with, its request for the frame reset is
/// raised, here and on this thread so that the frame's end finds it at its
/// first test (module comment), and at every frame until the reset has
/// taken it.
pub fn render_frame_begins() {
    let request = RESET_REQUEST.load(Relaxed);
    let taken = TAKEN.load(Relaxed);
    if request != 0 && taken != NOT_TAKEN && taken != asked_for() {
        // SAFETY: the title's global in its mapped image, a byte its own
        // code sets to 1 (`frame_reset_request`) and reads on its update
        // and render threads.
        unsafe { (request as *mut u8).write_volatile(1) };
    }
}

/// The upscaler that answers as the title was last told, or as asked
/// before it was told anything (for the settings menu): [`OWN`], [`DLSS`]
/// or the title's own.
pub(crate) fn upscaler() -> u32 {
    upscaler_of(selection())
}

fn selection() -> u64 {
    match TAKEN.load(Relaxed) {
        NOT_TAKEN => asked_for(),
        taken => taken,
    }
}

/// DLSS answers as the title was last told, or as asked before it
/// was told anything (for the settings menu).
pub(crate) fn on() -> bool {
    upscaler() != OWN
}

// Tequila 94e3ef8: the first samplers can precede the first dispatch.
// Use only the selected, available DLSS backend and replace the provisional
// scale as soon as the title sizes its targets (including tile rounding).
fn dlss_mip_scale(selected: u64, measured: Option<f32>) -> Option<f32> {
    (upscaler_of(selected) == DLSS)
        .then(|| measured.unwrap_or_else(|| f32::from_bits(selected as u32)))
        .filter(|ratio| ratio.is_finite() && *ratio > 0.0)
}

/// The title's frame reset is about to set its output and render size, the
/// first thing it makes again: what is asked is taken from here on.
pub fn resetting() {
    SIZES.store(0, Relaxed);
    crate::slotfree::frame_reset();
    crate::rr::reset_guides(None);
    let asked = asked_for();
    let active = wanted() && NOT_USED.get().is_none() && upscaler_of(asked) != OWN;
    crate::mip_bias::set_scale(active.then(|| f32::from_bits(asked as u32)));
    let was = TAKEN.swap(asked, Relaxed);
    if was != asked {
        tracing::info!(
            upscaler = name(upscaler_of(asked)),
            scale = f32::from_bits(asked as u32),
            "x"
        );
    }
}

/// DLSS answers in place of the title's own upscaler (for the
/// detour of its pick): the layer answers the title's FidelityFX path.
pub fn answers() -> bool {
    upscaler_of(taken()) != OWN
}

/// Ask the title for the active image size before it builds its render targets.
/// NGX receives the actual dispatch rectangle, independent of context capacity.
pub fn render_size(width: i32, height: i32) -> (i32, i32) {
    let selected = taken();
    let mut scale = f32::from_bits(selected as u32);
    // Check the hook arguments too: a changed or substituted output must
    // never inherit a different size's permission to render natively.
    let mismatch = scale == 1.0
        && crate::console::current() == Console::SeriesS
        && BUDGETED_OUTPUT.get().copied() != Some((width as u32, height as u32));
    if mismatch {
        scale = QUALITY;
    }
    if mismatch || native_fallback(selected) {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                width, height, upscaler = name(upscaler_of(selected)),
                "Series S native mode unavailable. Using Quality. DLAA requires DLSS, scale 1.0 \
                 and verified render pools at a supported output up to 2560x1440."
            );
        }
    }
    let render = scaled_size(width, height, scale, upscaler_of(selected));
    // The size hook can be installed even if the mode hook failed.
    if width > 0 && render.0 > 0 && NOT_USED.get().is_none()
        && let Some(scale) = dlss_mip_scale(selected, Some(render.0 as f32 / width as f32))
    {
        crate::mip_bias::set_scale(Some(scale));
    }
    render
}

fn scaled_size(width: i32, height: i32, scale: f32, backend: u32) -> (i32, i32) {
    // Scaled render targets must agree with the number of full 16x16 tiles.
    // For example, 3440x1440 Balanced rounded to 1995x835 in 0.6.2 (#807).
    // Native DLAA uses the output rectangle itself, including 1080-line modes.
    let unit = if backend == DLSS && scale == 1.0 { 1 } else { GRID };
    let side = |output: i32| {
        let lines = (f64::from(output) * f64::from(scale) / f64::from(unit)).round() as i32;
        lines.min(output / unit).max(1) * unit
    };
    (side(width), side(height))
}

// FidelityFX API constants (`ffx_api.h`, `ffx_upscale.h`).
const FFX_OK: u32 = 0;
const FFX_ERROR: u32 = 1;
const FFX_UNKNOWN_DESCTYPE: u32 = 2;
const FFX_PARAMETER: u32 = 6;
const CREATE_UPSCALE: u64 = 0x0001_0000;
const DISPATCH_UPSCALE: u64 = 0x0001_0001;
const QUERY_PHASE_COUNT: u64 = 0x0001_0004;
const QUERY_JITTER_OFFSET: u64 = 0x0001_0005;
const QUERY_GPU_MEMORY: u64 = 0x0001_0008;
/// `FFX_UPSCALE_ENABLE_*` create flags.
const FFX_HDR: u32 = 1 << 0;
const FFX_DISPLAY_RESOLUTION_MV: u32 = 1 << 1;
const FFX_MV_JITTERED: u32 = 1 << 2;
const FFX_DEPTH_INVERTED: u32 = 1 << 3;
const FFX_AUTO_EXPOSURE: u32 = 1 << 5;

// NGX constants (`nvsdk_ngx_defs.h`).
const NGX_VERSION_API: u32 = 0x15;
const NGX_ENGINE_CUSTOM: i32 = 0;
const NGX_FEATURE_SUPER_SAMPLING: i32 = 1;
const NGX_FEATURE_SUPER_SAMPLING_DENOISING: i32 = 13;
const DLSS_IS_HDR: i32 = 1 << 0;
const DLSS_MV_LOW_RES: i32 = 1 << 1;
const DLSS_MV_JITTERED: i32 = 1 << 2;
const DLSS_DEPTH_INVERTED: i32 = 1 << 3;
const DLSS_AUTO_EXPOSURE: i32 = 1 << 6;
/// `NVSDK_NGX_DLSS_Hint_Render_Preset_Default` (0): NVIDIA's per-mode
/// official default (DLSS 310.5+: K for DLAA/Quality/Balanced, M for
/// Performance, L for Ultra Performance) — not forcing the heavier
/// transformer model onto every mode (Legend cc1a33f, 823a7ad).
const PRESET_DEFAULT: u32 = 0;
/// `NVSDK_NGX_DLSS_Hint_Render_Preset_K`: the first transformer model, asked
/// by `auto` on RTX 20/30, whose tensor cores have no FP8 math: there K runs
/// faster than the second transformer model (larpcity eeac34170, ported).
const PRESET_K: u32 = 11;

/// `NVSDK_NGX_SUCCEED`.
pub(crate) fn succeeded(result: u32) -> bool {
    result & 0xFFF0_0000 != 0xBAD0_0000
}

// The core's exports (`nvsdk_ngx.h`; `__cdecl`, the Win64 convention).
type InitProjectId = unsafe extern "C" fn(
    project: *const u8,
    engine: i32,
    engine_version: *const u8,
    data_path: *const u16,
    device: *mut c_void,
    version: u32,
    info: *const CommonInfo,
) -> u32;
pub(crate) type GetParams = unsafe extern "C" fn(out: *mut *mut Params) -> u32;
pub(crate) type DestroyParams = unsafe extern "C" fn(params: *mut Params) -> u32;
pub(crate) type CreateFeature =
    unsafe extern "C" fn(list: *mut c_void, feature: i32, params: *mut Params, handle: *mut *mut c_void) -> u32;
pub(crate) type EvaluateFeature =
    unsafe extern "C" fn(list: *mut c_void, handle: *const c_void, params: *const Params, progress: *const c_void) -> u32;
pub(crate) type ReleaseFeature = unsafe extern "C" fn(handle: *mut c_void) -> u32;
// Note: `_nvngx.dll`'s direct `NVSDK_NGX_D3D12_Shutdown1` export takes a second
// out-parameter (`remaining: *mut u32`, written unconditionally to report how
// many initialized devices remain — NVIDIA's static `nvsdk_ngx_d.lib` wrapper
// supplies this local pointer so it knows when to unload `_nvngx.dll`).
type Shutdown1 = unsafe extern "C" fn(device: *mut c_void, remaining: *mut u32) -> u32;
type LogCallback = unsafe extern "C" fn(message: *const u8, level: u32, feature: i32);

/// `NVSDK_NGX_FeatureCommonInfo`.
#[repr(C)]
struct CommonInfo {
    paths: *const *const u16,
    path_count: u32,
    internal: *mut c_void,
    log: Option<LogCallback>,
    log_level: u32,
    other_sinks_off: bool,
}

/// `NVSDK_NGX_Parameter`: a C++ object, its virtual function table first.
#[repr(C)]
pub(crate) struct Params {
    vtable: *const usize,
}

/// Where each `Set` and `Get` overload of `NVSDK_NGX_Parameter` is in its
/// table. Declared: `Set` for u64, f32, f64, u32, i32, D3D11, D3D12,
/// pointer, the same eight `Get`, then `Reset`. MSVC places the overloads
/// of one name in reverse order of declaration; which layout the core has
/// is found at start ([`probe`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    set_u32: usize,
    set_i32: usize,
    set_f32: usize,
    set_d3d12: usize,
    set_pointer: usize,
    get_u32: usize,
    get_i32: usize,
    get_f32: usize,
    name: &'static str,
}

const LAYOUTS: [Layout; 2] = [
    Layout {
        set_u32: 4,
        set_i32: 3,
        set_f32: 6,
        set_d3d12: 1,
        set_pointer: 0,
        get_u32: 12,
        get_i32: 11,
        get_f32: 14,
        name: "overloads in reverse order",
    },
    Layout {
        set_u32: 3,
        set_i32: 4,
        set_f32: 1,
        set_d3d12: 6,
        set_pointer: 7,
        get_u32: 11,
        get_i32: 12,
        get_f32: 9,
        name: "overloads in declared order",
    },
];

/// A parameter map of NGX's and the layout of its table.
#[derive(Clone, Copy)]
pub(crate) struct Map {
    pub(crate) params: *mut Params,
    pub(crate) layout: Layout,
}

impl Map {
    fn slot(&self, index: usize) -> usize {
        // SAFETY: a live map from the core; its table has 17 entries and
        // every index here is below that.
        unsafe { (*self.params).vtable.add(index).read() }
    }

    pub(crate) fn set_u32(&self, name: &std::ffi::CStr, value: u32) {
        // SAFETY: the table's entry for this overload ([`Layout`]).
        let f: unsafe extern "C" fn(*mut Params, *const u8, u32) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_u32)) };
        // SAFETY: a live map and a terminated name.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_i32(&self, name: &std::ffi::CStr, value: i32) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, i32) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_i32)) };
        // SAFETY: as `set_u32`.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_f32(&self, name: &std::ffi::CStr, value: f32) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, f32) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_f32)) };
        // SAFETY: as `set_u32`.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_resource(&self, name: &std::ffi::CStr, value: *mut c_void) {
        // SAFETY: as `set_u32`.
        let f: unsafe extern "C" fn(*mut Params, *const u8, *mut c_void) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_d3d12)) };
        // SAFETY: as `set_u32`; NGX holds no reference to the resource.
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    pub(crate) fn set_pointer(&self, name: &std::ffi::CStr, value: *const c_void) {
        // SAFETY: this is the void-pointer setter, with a live map and a terminated name.
        let f: unsafe extern "C" fn(*mut Params, *const u8, *const c_void) =
            unsafe { std::mem::transmute(self.slot(self.layout.set_pointer)) };
        unsafe { f(self.params, name.as_ptr().cast(), value) };
    }

    /// A `Get` overload into eight bytes (wider than any of the kinds read).
    fn get(&self, index: usize, name: &std::ffi::CStr) -> Option<u64> {
        let mut out = 0u64;
        // SAFETY: the table's entry; every overload takes a pointer to at
        // most eight bytes.
        let f: unsafe extern "C" fn(*const Params, *const u8, *mut u64) -> u32 =
            unsafe { std::mem::transmute(self.slot(index)) };
        // SAFETY: a live map, a terminated name and eight writable bytes.
        let result = unsafe { f(self.params, name.as_ptr().cast(), &mut out) };
        succeeded(result).then_some(out)
    }

    pub(crate) fn get_i32(&self, name: &std::ffi::CStr) -> Option<i32> {
        self.get(self.layout.get_i32, name).map(|v| v as u32 as i32)
    }

    pub(crate) fn get_u32(&self, name: &std::ffi::CStr) -> Option<u32> {
        self.get(self.layout.get_u32, name).map(|v| v as u32)
    }
}

/// The core's functions and what init gave.
pub(crate) struct Ngx {
    pub(crate) allocate: GetParams,
    /// `NVSDK_NGX_D3D12_GetCapabilityParameters`: a map of the caller's own
    /// with the core's capabilities in it ([`crate::dlss::nr`] makes its
    /// feature with one).
    pub(crate) capability: GetParams,
    /// Keep the model directory distinct from the other NGX search paths.
    model_dir: Option<String>,
    extra_dirs: Vec<String>,
    pub(crate) destroy: DestroyParams,
    pub(crate) create: CreateFeature,
    pub(crate) evaluate: EvaluateFeature,
    pub(crate) release: ReleaseFeature,
    shutdown1: Option<Shutdown1>,
    device: usize,
    _common_info: OwnedCommonInfo,
    pub(crate) layout: Layout,
    preset: u32,
    negate_jitter: bool,
    rr_available: bool,
}

/// Backing storage kept alive for `NVSDK_NGX_FeatureCommonInfo` without leaking.
struct OwnedCommonInfo {
    _wide_paths: Vec<Box<[u16]>>,
    _path_ptrs: Box<[*const u16]>,
    _info: Box<CommonInfo>,
}

// SAFETY: function pointers into the core, and plain values.
unsafe impl Send for Ngx {}
// SAFETY: as above; calls into NGX go under [`LOCK`].
unsafe impl Sync for Ngx {}

static NGX: OnceLock<Ngx> = OnceLock::new();

/// Set once [`begin_shutdown`] starts tearing down NGX for the host device.
static SHUTDOWN: AtomicBool = AtomicBool::new(false);
/// Set once `NVSDK_NGX_D3D12_Shutdown1` has been invoked.
static SHUTDOWN_DONE: AtomicBool = AtomicBool::new(false);
/// Number of NGX evaluations recorded into command lists that have not
/// retired yet.
static IN_FLIGHT_EVALS: AtomicUsize = AtomicUsize::new(0);

struct EvalGuard;

impl EvalGuard {
    fn new() -> Self {
        IN_FLIGHT_EVALS.fetch_add(1, Release);
        Self
    }
}

impl Drop for EvalGuard {
    fn drop(&mut self) {
        IN_FLIGHT_EVALS.fetch_sub(1, Release);
    }
}

/// Number of NGX evaluations currently recorded in unretired command lists.
pub(crate) fn in_flight_evals() -> usize {
    IN_FLIGHT_EVALS.load(Acquire)
}

/// Live DLSS Super Resolution features tracked weakly so [`finish_shutdown`]
/// releases every feature via `NVSDK_NGX_D3D12_ReleaseFeature` before invoking
/// `NVSDK_NGX_D3D12_Shutdown1` (even when the title exits without calling
/// `ffxDestroyContext`).
static LIVE_FEATURES: Mutex<Vec<Weak<Feature>>> = Mutex::new(Vec::new());

/// The core, once [`prepare`] made it ready (and before [`begin_shutdown`]).
/// Used for creating or evaluating features; returns `None` once shutdown starts.
pub(crate) fn ngx() -> Option<&'static Ngx> {
    if SHUTDOWN.load(Acquire) {
        return None;
    }
    NGX.get()
}

/// NGX for releasing an existing feature handle before `NVSDK_NGX_D3D12_Shutdown1`
/// has run. Must be called under [`lock`]; returns `None` once `Shutdown1` has begun.
pub(crate) fn ngx_for_release() -> Option<&'static Ngx> {
    if SHUTDOWN_DONE.load(Acquire) {
        return None;
    }
    NGX.get()
}

/// Phase 1 of NGX shutdown: prevents any new NGX feature creations or
/// evaluations from being recorded into command lists. Returns `true` when
/// NGX was initialized on this device.
pub(crate) fn begin_shutdown() -> bool {
    if NGX.get().is_none() {
        return false;
    }
    let _held = lock();
    SHUTDOWN.store(true, Release);
    true
}

/// Phase 2 of NGX shutdown: releases all remaining live DLSS features and
/// then invokes `NVSDK_NGX_D3D12_Shutdown1`, after the caller has drained all
/// in-flight NGX command lists from the GPU.
pub(crate) fn finish_shutdown() {
    let Some(ngx) = NGX.get() else { return };
    // Collect live features before taking `LOCK` so lock ordering stays acyclic.
    let live: Vec<Arc<Feature>> = {
        let mut tracked = LIVE_FEATURES.lock().unwrap_or_else(|e| e.into_inner());
        tracked.drain(..).filter_map(|w| w.upgrade()).collect()
    };
    let _held = lock();
    if SHUTDOWN_DONE.swap(true, AcqRel) {
        return;
    }
    let mut released_count = 0usize;
    for feature in &live {
        if feature.release_locked(ngx) {
            released_count += 1;
        }
    }
    if released_count != 0 {
        tracing::info!(features = released_count, "DLSS: released live features before NGX shutdown");
    }
    if let Some(shutdown1) = ngx.shutdown1 {
        let mut remaining: u32 = 0;
        // SAFETY: `device` is the live host D3D12 device passed to `Init_ProjectID`,
        // `remaining` is a valid writable `u32` required by `_nvngx.dll`'s internal
        // `Shutdown1(ID3D12Device*, uint32_t*)` ABI, all in-flight NGX command lists
        // have completed on the GPU, all live features have been released, and `LOCK`
        // prevents concurrent NGX calls.
        let result = unsafe { shutdown1(ngx.device as *mut c_void, &mut remaining) };
        if succeeded(result) {
            tracing::info!(remaining, "DLSS: NGX shut down cleanly (NVSDK_NGX_D3D12_Shutdown1)");
        } else {
            tracing::warn!(result = format_args!("{result:#x}"), remaining, "DLSS: NVSDK_NGX_D3D12_Shutdown1 returned an error");
        }
    }
}

pub fn rr_available() -> bool {
    NGX.get().is_some_and(|ngx| ngx.rr_available)
}

/// Whether startup would use DLSS with the RR runtime available.
pub fn rr_at_start() -> bool {
    rr_available() && asked_upscaler() == DLSS
}

/// NGX's calls are not thread-safe: every one goes under this.
static LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A UTF-16 string, terminated.
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// The folders the registry names for NGX's core, in the order NVIDIA's
/// own loader reads them (`nvsdk_ngx_loader.h`): the driver's keys (a
/// driver installed into the driver store), then the older location, which
/// is the one Wine and Proton set. The loader's first source, a query of
/// the adapter for the same path, is not made.
fn core_folders() -> Vec<String> {
    [
        (r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Parameters\NGXCore", "NGXPath"),
        (r"SYSTEM\CurrentControlSet\Services\nvlddmkm\NGXCore", "NGXPath"),
        (r"SOFTWARE\NVIDIA Corporation\Global\NGXCore", "FullPath"),
    ]
    .into_iter()
    .filter_map(|(key, value)| registry_text(key, value))
    .collect()
}

/// A text value under `HKEY_LOCAL_MACHINE`.
pub(super) fn registry_text(key: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let key = wide(key);
    let value = wide(value);
    let mut buffer = vec![0u16; 1024];
    let mut bytes = (buffer.len() * 2) as u32;
    // SAFETY: terminated strings and a buffer of `bytes` bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..len]))
}

/// Loads NGX's core: from the registry's folders, else by name.
fn load_core() -> Result<(usize, String), String> {
    use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
    let mut tried = Vec::new();
    let named = core_folders().into_iter().map(|folder| format!(r"{}\_nvngx.dll", folder.trim_end_matches('\\')));
    for path in named.chain(["_nvngx.dll".to_owned(), "nvngx.dll".to_owned()]) {
        let w = wide(&path);
        // SAFETY: a terminated path.
        let module = unsafe { LoadLibraryW(w.as_ptr()) };
        if !module.is_null() {
            return Ok((module as usize, path));
        }
        tried.push(path);
    }
    Err(format!("no NGX core ({})", tried.join(", ")))
}

fn export(module: usize, name: &std::ffi::CStr) -> Result<usize, String> {
    use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
    // SAFETY: a loaded module and a terminated name.
    match unsafe { GetProcAddress(module as _, name.as_ptr().cast()) } {
        Some(f) => Ok(f as usize),
        None => Err(format!("the NGX core has no {}", name.to_string_lossy())),
    }
}

/// NGX's own log lines (`LARP_DLSS_LOG=1`).
unsafe extern "C" fn ngx_log(message: *const u8, _level: u32, _feature: i32) {
    if message.is_null() {
        return;
    }
    // SAFETY: NGX passes a terminated string, valid for the call.
    let text = unsafe { std::ffi::CStr::from_ptr(message.cast()) };
    tracing::debug!("NGX: the library says: {}", text.to_string_lossy().trim_end());
}

/// Which layout the core's parameter maps have: an integer and a float set
/// and read back on a map of its own. None if neither layout reads them.
fn probe(allocate: GetParams, destroy: DestroyParams) -> Option<Layout> {
    for layout in LAYOUTS {
        let mut params = std::ptr::null_mut();
        // SAFETY: the core's export; it writes the map's pointer.
        if !succeeded(unsafe { allocate(&mut params) }) || params.is_null() {
            return None;
        }
        let map = Map { params, layout };
        map.set_u32(c"larp.probe.u32", 0x1234_5678);
        map.set_f32(c"larp.probe.f32", 2.5);
        let whole = map.get_u32(c"larp.probe.u32") == Some(0x1234_5678)
            && map.get(layout.get_f32, c"larp.probe.f32").map(|v| v as u32) == Some(2.5f32.to_bits());
        // SAFETY: a map from `allocate`.
        unsafe { destroy(params) };
        if whole {
            return Some(layout);
        }
    }
    None
}

/// The preset `auto` asks on this host: K (`PRESET_K`) on an Ampere or Turing
/// adapter, whose tensor cores have no FP8 math — there the first transformer
/// model runs faster than the second; NVIDIA's per-mode default (`0`) from
/// Ada on and on any adapter larp does not place.
fn default_preset() -> u32 {
    match crate::arch::arch() {
        crate::arch::Arch::AmpereTuring => PRESET_K,
        _ => PRESET_DEFAULT,
    }
}

/// The preset asked (`LARP_DLSS_PRESET`: `auto`/`default`, a letter `A`..`O`,
/// or a number `0`..`15`), else the host's `default_preset`.
/// Read once, at NGX's start: a value it does not know is said once.
fn preset() -> u32 {
    let value = std::env::var("LARP_DLSS_PRESET").ok();
    parse_preset(value.as_deref(), default_preset()).unwrap_or_else(|v| {
        tracing::warn!(
            "LARP_DLSS_PRESET=\"{v}\" is no preset NGX has (auto/default, A to O, or 0 to 15): the host's default preset is asked"
        );
        default_preset()
    })
}

/// `LARP_DLSS_PRESET`'s value as NGX's preset number: `A`..`O` are 1..15,
/// and a number is taken as it is if NGX has it (0, its per-mode default, to 15).
/// Unset, blank, `auto`, or `default` maps to `default` (the host's
/// `default_preset`: K before Ada, NVIDIA's per-mode `0` from Ada on);
/// anything else is the trimmed value, refused.
fn parse_preset(value: Option<&str>, default: u32) -> Result<u32, &str> {
    let v = value.unwrap_or("").trim();
    if v.is_empty() || v.eq_ignore_ascii_case("auto") || v.eq_ignore_ascii_case("default") {
        return Ok(default);
    }
    match v.parse::<u32>() {
        Ok(n @ 0..=15) => Ok(n),
        Ok(_) => Err(v),
        Err(_) => match v.to_ascii_uppercase().as_bytes() {
            [c @ b'A'..=b'O'] => Ok(u32::from(c - b'A') + 1),
            _ => Err(v),
        },
    }
}

fn preset_name(preset: u32) -> String {
    match preset {
        0 => "Auto (NVIDIA default)".to_owned(),
        1..=15 => char::from(b'A' + (preset - 1) as u8).to_string(),
        n => n.to_string(),
    }
}

/// Whether the DLSS backend negates its jitter: NGX says so and no other
/// upscaler was dispatched for this pass. (Upstream also consults FSR and
/// XeSS dispatch here — neither exists in this fork, so their disjuncts
/// are fixed `false`.)
fn dlss_negates(ngx: Option<bool>) -> bool {
    ngx == Some(true)
}

/// The jitter, negated when `negate`.
pub(crate) fn signed_jitter(jitter: [f32; 2], negate: bool) -> [f32; 2] {
    if negate { [-jitter[0], -jitter[1]] } else { jitter }
}

/// `LARP_DLSS_JITTER=negate`, trimmed and case-insensitive (Legend
/// 7f1a213: whitespace or CRLF around the word used to disable it).
fn parse_negate_jitter(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim().eq_ignore_ascii_case("negate"))
}

/// NGX searches the executable and the optional model directory. An
/// already-loaded runtime can also come from the driver or an interposer.
fn rr_runtime_present(model: Option<&str>) -> bool {
    const DLL: &str = "nvngx_dlssd.dll";
    let name = wide(DLL);
    // SAFETY: the module name is terminated; this lookup leaves NGX in charge of loading it.
    let loaded = unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(name.as_ptr()) };
    !loaded.is_null()
        || model.is_some_and(|dir| std::path::Path::new(dir).join(DLL).is_file())
        || std::env::current_exe().ok().is_some_and(|exe| exe.with_file_name(DLL).is_file())
        || std::path::Path::new(DLL).is_file()
}

/// Makes NGX ready on the host device, before the title runs: loads the
/// core, initialises it with a project identifier, asks whether DLSS is
/// there and checks the parameter maps' layout. Ok: the line to print;
/// Err: why DLSS is not used.
pub fn prepare() -> Result<String, String> {
    let _zone = larp_tracy::zone!("upscaler: prepare");
    let host = crate::host::host().ok_or("no host D3D12 device")?;
    if crate::vendor::policy().vendor != crate::vendor::Vendor::Nvidia {
        return Err("DLSS requires an NVIDIA adapter".to_owned());
    }
    let (module, core) = load_core()?;
    let init = export(module, c"NVSDK_NGX_D3D12_Init_ProjectID")?;
    let get_capability = export(module, c"NVSDK_NGX_D3D12_GetCapabilityParameters")?;
    let allocate = export(module, c"NVSDK_NGX_D3D12_AllocateParameters")?;
    let destroy = export(module, c"NVSDK_NGX_D3D12_DestroyParameters")?;
    let create = export(module, c"NVSDK_NGX_D3D12_CreateFeature")?;
    let evaluate = export(module, c"NVSDK_NGX_D3D12_EvaluateFeature")?;
    let release = export(module, c"NVSDK_NGX_D3D12_ReleaseFeature")?;
    // Optional: an older core without the export still shuts down through
    // the feature-release path, just without Shutdown1's own cleanup.
    let shutdown1: Option<Shutdown1> = export(module, c"NVSDK_NGX_D3D12_Shutdown1")
        .ok()
        .map(|f| unsafe { std::mem::transmute::<usize, Shutdown1>(f) });
    // SAFETY: the core's exports, of these signatures (`nvsdk_ngx.h`).
    let (init, get_capability, allocate, destroy, create, evaluate, release): (
        InitProjectId,
        GetParams,
        GetParams,
        DestroyParams,
        CreateFeature,
        EvaluateFeature,
        ReleaseFeature,
    ) = unsafe {
        (
            std::mem::transmute::<usize, InitProjectId>(init),
            std::mem::transmute::<usize, GetParams>(get_capability),
            std::mem::transmute::<usize, GetParams>(allocate),
            std::mem::transmute::<usize, DestroyParams>(destroy),
            std::mem::transmute::<usize, CreateFeature>(create),
            std::mem::transmute::<usize, EvaluateFeature>(evaluate),
            std::mem::transmute::<usize, ReleaseFeature>(release),
        )
    };
    // The model's folder (plus any Reflex 2 latewarp folder), searched after the program's own.
    let model = std::env::var("LARP_DLSS_PATH").ok().filter(|p| !p.trim().is_empty());
    let mut extra_dirs: Vec<String> = Vec::new();
    for extra in [
        std::env::var("LARP_LATEWARP_PATH").ok(),
        std::env::var("LARP_STREAMLINE_DIR").ok(),
        crate::framewarp::latewarp_search_dir(),
    ]
    .into_iter()
    .flatten()
    {
        let t = extra.trim();
        if !t.is_empty() && !model.iter().chain(&extra_dirs).any(|d| d.eq_ignore_ascii_case(t)) {
            extra_dirs.push(t.to_owned());
        }
    }
    // Kept for the run: NGX may look in these folders after init returns.
    // Owned by the `Ngx` from here on — no leaks (Legend cc1a33f).
    let wide_paths: Vec<Box<[u16]>> = model
        .iter()
        .chain(&extra_dirs)
        .map(|p| wide(p).into_boxed_slice())
        .collect();
    let path_ptrs: Box<[*const u16]> = wide_paths.iter().map(|p| p.as_ptr()).collect();
    let log = std::env::var_os("LARP_DLSS_LOG").is_some_and(|v| v == "1");
    let info: Box<CommonInfo> = Box::new(CommonInfo {
        paths: if path_ptrs.is_empty() { std::ptr::null() } else { path_ptrs.as_ptr() },
        path_count: path_ptrs.len() as u32,
        internal: std::ptr::null_mut(),
        log: log.then_some(ngx_log as LogCallback),
        log_level: u32::from(log),
        other_sinks_off: false,
    });
    // NGX writes its own files (logs) under this folder.
    let data = wide(&std::env::temp_dir().to_string_lossy());
    // A project identifier of ours (GUID form), engine "custom".
    const PROJECT: &std::ffi::CStr = c"6e0c1f52-5b0a-4c1e-9d63-2f1a7c9b4d10";
    // SAFETY: the export, with terminated strings, the live host device and
    // an information block that outlives the call.
    let result = unsafe {
        init(
            PROJECT.as_ptr().cast(),
            NGX_ENGINE_CUSTOM,
            c"1.0".as_ptr().cast(),
            data.as_ptr(),
            host.device.as_raw(),
            NGX_VERSION_API,
            info.as_ref(),
        )
    };
    if !succeeded(result) {
        return Err(format!("NGX init refused ({result:#x}; core {core})"));
    }
    let held = lock();
    let layout = probe(allocate, destroy).ok_or("NGX's parameter maps have neither known layout")?;
    let mut caps = std::ptr::null_mut();
    // SAFETY: the export; it writes the map's pointer.
    let result = unsafe { get_capability(&mut caps) };
    if !succeeded(result) || caps.is_null() {
        return Err(format!("NGX gave no capability parameters ({result:#x})"));
    }
    let map = Map { params: caps, layout };
    let available = map.get_i32(c"SuperSampling.Available");
    let old_driver = map.get_i32(c"SuperSampling.NeedsUpdatedDriver");
    let init_result = map.get_i32(c"SuperSampling.FeatureInitResult");
    let rr_capable = map.get_i32(c"SuperSamplingDenoising.Available") == Some(1);
    let rr_available = rr_capable && rr_runtime_present(model.as_deref());
    // SAFETY: a map from `get_capability`, which the caller destroys.
    unsafe { destroy(caps) };
    drop(held);
    if old_driver.is_some_and(|v| v != 0) {
        return Err("DLSS needs a newer driver".to_owned());
    }
    if available != Some(1) {
        return Err(format!(
            "DLSS is not available (SuperSampling.Available {available:?}, FeatureInitResult {init_result:?}; \
             model folder {})",
            model.as_deref().unwrap_or("none: LARP_DLSS_PATH unset")
        ));
    }
    let preset = preset();
    let negate_jitter = parse_negate_jitter(std::env::var("LARP_DLSS_JITTER").ok().as_deref());
    let _ = NGX.set(Ngx {
        allocate,
        capability: get_capability,
        model_dir: model.clone(),
        extra_dirs,
        destroy,
        create,
        evaluate,
        release,
        shutdown1,
        device: host.device.as_raw() as usize,
        _common_info: OwnedCommonInfo { _wide_paths: wide_paths, _path_ptrs: path_ptrs, _info: info },
        layout,
        preset,
        negate_jitter,
        rr_available,
    });
    Ok(format!(
        "NGX core {core}, model folder {}, preset {}, RR {}, parameter maps with {}{}",
        model.as_deref().unwrap_or("none (the program's own)"),
        preset_name(preset),
        if rr_available { "available" } else { "unavailable" },
        layout.name,
        if negate_jitter { ", jitter negated (LARP_DLSS_JITTER=negate)" } else { "" }
    ))
}

/// The title's mode pick went through the detour: `picked` is what the
/// title's function gave, `answered` what the title is told.
pub fn mode_picked(picked: u32, answered: u32) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if picked != answered && !SAID.swap(true, Relaxed) {
        tracing::debug!(picked, answered, "upscaler: the title's mode pick answered with FidelityFX in place of its own, run by DLSS");
    }
    FORCED.fetch_add(u64::from(picked != answered), Relaxed);
}

/// A DLSS feature and the parameter map it is evaluated with. Released
/// when the last share goes: the context's, and each host list's that
/// evaluated it ([`crate::host::HostList::hold`]), let go once it has run.
struct Feature {
    handle: usize,
    params: usize,
    /// Idempotent release: set once `NVSDK_NGX_D3D12_ReleaseFeature` ran.
    released: AtomicBool,
    /// Render and output size it was made for.
    render: [u32; 2],
    output: [u32; 2],
    quality: i32,
    /// Made to find the exposure itself (the context's flag, or a dispatch
    /// without an exposure texture).
    auto_exposure: bool,
    /// None for Super Resolution, or whether RR packs roughness with normals.
    packed: Option<bool>,
    last_evaluated: AtomicU64,
}

impl Feature {
    /// Releases the NGX handle and parameter map once. Caller must hold
    /// [`lock`] and guarantee no GPU command list still references this
    /// feature.
    fn release_locked(&self, ngx: &Ngx) -> bool {
        if self.released.swap(true, AcqRel) {
            return false;
        }
        // SAFETY: a handle and a map from the core, used by nothing that is
        // still to run (every list that evaluated it held a share, or the GPU
        // was drained before shutdown).
        unsafe {
            let result = (ngx.release)(self.handle as *mut c_void);
            if !succeeded(result) {
                tracing::warn!(result = format_args!("{result:#x}"), "DLSS: a feature could not be released");
            }
            (ngx.destroy)(self.params as *mut Params);
        }
        RELEASED.fetch_add(1, Relaxed);
        true
    }
}

impl Drop for Feature {
    fn drop(&mut self) {
        let Some(ngx) = ngx_for_release() else { return };
        let _held = lock();
        self.release_locked(ngx);
    }
}

/// A context the title made.
struct Context {
    flags: u32,
    max_render: [u32; 2],
    max_upscale: [u32; 2],
    feature: Mutex<FeatureSlot>,
    rr_feature: Mutex<FeatureSlot>,
    dispatches: AtomicU64,
}

/// Since the start: features made and released, the detour's answers that
/// were not the title's.
static CREATED: AtomicU64 = AtomicU64::new(0);
static RELEASED: AtomicU64 = AtomicU64::new(0);
static FORCED: AtomicU64 = AtomicU64::new(0);
/// Since the last report: evaluations, failed evaluations or creations,
/// resets asked, dispatches with nothing recorded (no host list or
/// resource), dispatches without an exposure texture, queries by type
/// (phase count, jitter, memory, other), and descriptions not known.
static EVALUATED: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static RESETS: AtomicU64 = AtomicU64::new(0);
static SKIPPED: AtomicU64 = AtomicU64::new(0);
static NO_EXPOSURE: AtomicU64 = AtomicU64::new(0);
static QUERIES: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// One snapshot so the overlay never mixes two dispatches during a resize.
static SIZES: AtomicU64 = AtomicU64::new(0);

fn pack_sizes(sizes: [u32; 4]) -> u64 {
    if sizes.iter().any(|&side| side == 0 || side > u16::MAX as u32) {
        return 0;
    }
    sizes.into_iter().fold(0, |bits, side| (bits << 16) | u64::from(side))
}

fn unpack_sizes(bits: u64) -> [u32; 4] {
    [48, 32, 16, 0].map(|shift| ((bits >> shift) & 0xffff) as u32)
}

pub(crate) fn dispatch_sizes() -> Option<[u32; 4]> {
    let bits = SIZES.load(Relaxed);
    (bits != 0).then(|| unpack_sizes(bits))
}

/// The jitter passed since the last report: x and y, least and most.
static JITTER: Mutex<Option<[f32; 4]>> = Mutex::new(None);
/// Diagnostics: the pre-exposure passed since the last report, least and
/// most, and how many were not finite.
#[cfg(feature = "diagnostics")]
static PRE_EXPOSURE: Mutex<Option<([f32; 2], u64)>> = Mutex::new(None);

/// Diagnostics: what a dispatch asks, as far as it stays the same from
/// frame to frame: the five resources (colour, depth, motion vectors,
/// exposure, output), the render and output sizes, a reset, and whether
/// the pre-exposure and the frame's time are finite and above 0.
#[cfg(feature = "diagnostics")]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Asked {
    resources: [usize; 5],
    sizes: [u32; 4],
    reset: bool,
    sound: [bool; 2],
}

/// Diagnostics: a line at each dispatch that asks something other than the
/// one before it ([`Asked`]), the first 200: the log then has the frame at
/// which the title changed a resource, asked a reset or passed a value no
/// evaluation can use (a picture that goes black and stays so after a
/// change of scene is one of these, or is not the upscaler's).
#[cfg(feature = "diagnostics")]
fn asked(now: Asked, pre_exposure: f32, frame_ms: f32) {
    static LAST: Mutex<Option<Asked>> = Mutex::new(None);
    static SAID: AtomicU64 = AtomicU64::new(0);
    {
        let mut p = PRE_EXPOSURE.lock().unwrap_or_else(|e| e.into_inner());
        let p = p.get_or_insert(([f32::MAX, f32::MIN], 0));
        if pre_exposure.is_finite() {
            p.0 = [p.0[0].min(pre_exposure), p.0[1].max(pre_exposure)];
        } else {
            p.1 += 1;
        }
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last == Some(now) {
        return;
    }
    let first = last.is_none();
    *last = Some(now);
    drop(last);
    if first || SAID.fetch_add(1, Relaxed) >= 200 {
        return;
    }
    let [colour, depth, vectors, exposure, output] = now.resources;
    tracing::debug!(
        frame = crate::frame::current(),
        colour = format_args!("{colour:#x}"),
        depth = format_args!("{depth:#x}"),
        motion_vectors = format_args!("{vectors:#x}"),
        exposure = format_args!("{exposure:#x}"),
        output = format_args!("{output:#x}"),
        render = format_args!("{}x{}", now.sizes[0], now.sizes[1]),
        upscale = format_args!("{}x{}", now.sizes[2], now.sizes[3]),
        reset = now.reset,
        pre_exposure,
        frame_ms,
        "upscaler: a dispatch asks other than the one before it"
    );
}

fn header_type(desc: *const u8) -> u64 {
    // SAFETY: the title passes a description, its type first.
    unsafe { desc.cast::<u64>().read_unaligned() }
}

fn read<T: Copy>(desc: *const u8, offset: usize) -> T {
    // SAFETY: a field of the description the title passed, by the layout
    // of `ffx_upscale.h`.
    unsafe { desc.add(offset).cast::<T>().read_unaligned() }
}

/// `ffxCreateContext(context, description, allocator)`: a context for the
/// upscaler taken ([`upscaler_of`]), fixed for its life; with the title's
/// own taken (the title took the FidelityFX path itself), for the default.
/// A context is written whatever the runtime answered: the title does not
/// test the result (`gctx_ffx_fsr_create_context_q`).
pub extern "system" fn create_context(context: *mut *mut c_void, desc: *const u8, _alloc: *const c_void) -> u32 {
    let _zone = larp_tracy::zone!("upscaler: create context");
    if context.is_null() || desc.is_null() {
        return FFX_PARAMETER;
    }
    if header_type(desc) != CREATE_UPSCALE {
        once_unknown("create", header_type(desc));
        return FFX_UNKNOWN_DESCTYPE;
    }
    let upscaler = match upscaler_of(taken()) {
        OWN => DLSS,
        u => u,
    };
    let ctx = Context {
        flags: read(desc, 0x10),
        max_render: [read(desc, 0x14), read(desc, 0x18)],
        max_upscale: [read(desc, 0x1C), read(desc, 0x20)],
        feature: Mutex::default(),
        rr_feature: Mutex::default(),
        dispatches: AtomicU64::new(0),
    };
    tracing::info!(
        upscaler = name(upscaler),
        flags = format_args!("{:#x}", ctx.flags),
        hdr = ctx.flags & FFX_HDR != 0,
        depth_inverted = ctx.flags & FFX_DEPTH_INVERTED != 0,
        auto_exposure = ctx.flags & FFX_AUTO_EXPOSURE != 0,
        max_render = format_args!("{}x{}", ctx.max_render[0], ctx.max_render[1]),
        max_upscale = format_args!("{}x{}", ctx.max_upscale[0], ctx.max_upscale[1]),
        "upscaler: the title made its FidelityFX context"
    );
    // SAFETY: the title's slot for the context.
    unsafe { context.write(Box::into_raw(Box::new(ctx)).cast()) };
    FFX_OK
}

/// `ffxDestroyContext(context, allocator)`.
pub extern "system" fn destroy_context(context: *mut *mut c_void, _alloc: *const c_void) -> u32 {
    if context.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: the title's slot, holding what `create_context` wrote.
    let ctx = unsafe { context.read() };
    if ctx.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: made by `create_context`; the title destroys it once.
    drop(unsafe { Box::from_raw(ctx.cast::<Context>()) });
    // SAFETY: the title's slot.
    unsafe { context.write(std::ptr::null_mut()) };
    tracing::debug!("upscaler: the title destroyed its FidelityFX context");
    FFX_OK
}

/// FSR's Halton number (`ffx_fsr3upscaler.cpp` `halton`).
fn halton(index: i32, base: i32) -> f32 {
    let (mut f, mut result) = (1.0f32, 0.0f32);
    let mut current = index;
    while current > 0 {
        f /= base as f32;
        result += f * (current % base) as f32;
        current = (current as f32 / base as f32).floor() as i32;
    }
    result
}

/// `ffxQuery(context, description)`: answered here.
pub extern "system" fn query(_context: *mut *mut c_void, desc: *mut u8) -> u32 {
    if desc.is_null() {
        return FFX_PARAMETER;
    }
    let desc = desc.cast_const();
    match header_type(desc) {
        QUERY_PHASE_COUNT => {
            QUERIES[0].fetch_add(1, Relaxed);
            let render: u32 = read(desc, 0x10);
            let display: u32 = read(desc, 0x14);
            let out: *mut i32 = read(desc, 0x18);
            if render == 0 || out.is_null() {
                return FFX_PARAMETER;
            }
            // As FSR: 8 times the ratio of pixel areas, ceiled and floored at
            // 16 phases (the NVIDIA DLSS Programming Guide's count, which
            // keeps Native/DLAA and Ultra Quality on full temporal sub-pixel
            // coverage; Legend 0f66450/cc1a33f, following the same fix that
            // made reconstruction hold at small ratios).
            let ratio = display as f32 / render as f32;
            let count = ((8.0f32 * ratio * ratio).ceil() as i32).max(16);
            // SAFETY: the title's out pointer.
            unsafe { out.write(count) };
            FFX_OK
        }
        QUERY_JITTER_OFFSET => {
            QUERIES[1].fetch_add(1, Relaxed);
            let index: i32 = read(desc, 0x10);
            let count: i32 = read(desc, 0x14);
            let (x, y): (*mut f32, *mut f32) = (read(desc, 0x18), read(desc, 0x20));
            if count <= 0 || x.is_null() || y.is_null() {
                return FFX_PARAMETER;
            }
            let i = index.rem_euclid(count) + 1;
            // SAFETY: the title's out pointers.
            unsafe {
                x.write(halton(i, 2) - 0.5);
                y.write(halton(i, 3) - 0.5);
            }
            FFX_OK
        }
        QUERY_GPU_MEMORY => {
            QUERIES[2].fetch_add(1, Relaxed);
            let out: *mut u64 = read(desc, 0x10);
            if out.is_null() {
                return FFX_PARAMETER;
            }
            // SAFETY: `FfxApiEffectMemoryUsage`: total, aliasable.
            unsafe {
                out.write_unaligned(0);
                out.add(1).write_unaligned(0);
            }
            FFX_OK
        }
        other => {
            QUERIES[3].fetch_add(1, Relaxed);
            once_unknown("query", other);
            FFX_UNKNOWN_DESCTYPE
        }
    }
}

fn once_unknown(call: &str, kind: u64) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::warn!(call, kind = format_args!("{kind:#x}"), "DLSS: a FidelityFX description of a kind not answered (said once)");
    }
}

fn once_failed(what: &str, result: u32) {
    FAILED.fetch_add(1, Relaxed);
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Relaxed) {
        tracing::error!(
            what,
            result = format_args!("{result:#x}"),
            "DLSS: a call failed; the title's upscaled picture is not written (said once; counted)"
        );
    }
}

/// The perf-quality value for a render-to-output ratio. Ultra Quality (0.77) is told as MaxQuality: NGX has a value for
/// UltraQuality (4) but refuses to make a feature with it (0xBAD00010,
/// for DLSS and Ray Reconstruction alike), and takes any render size up to
/// the output's under MaxQuality.
fn perf_quality(ratio: f32) -> i32 {
    match ratio {
        r if r >= NATIVE => 5, // DLAA
        r if r >= 0.65 => 2,   // MaxQuality (0.667; Ultra Quality's 0.77 too)
        r if r >= 0.57 => 1,   // Balanced (0.58)
        r if r >= 0.49 => 0,   // MaxPerf (0.5)
        _ => 3,                // UltraPerformance (0.333)
    }
}

/// Makes a feature on `list` for a render size up to `render` and an output
/// of `output`.
fn make_feature(
    ngx: &Ngx,
    ctx: &Context,
    list: *mut c_void,
    request: FeatureRequest,
) -> Option<Feature> {
    let FeatureRequest { render, output, quality, auto_exposure, packed } = request;
    let started = Instant::now();
    let _zone = larp_tracy::zone!("upscaler: make the feature");
    let mut params = std::ptr::null_mut();
    // SAFETY: the export; it writes the map's pointer.
    let result = unsafe { (ngx.allocate)(&mut params) };
    if !succeeded(result) || params.is_null() {
        once_failed("allocating a parameter map", result);
        return None;
    }
    let map = Map { params, layout: ngx.layout };
    let mut flags = 0;
    if ctx.flags & FFX_HDR != 0 {
        flags |= DLSS_IS_HDR;
    }
    if ctx.flags & FFX_DISPLAY_RESOLUTION_MV == 0 {
        flags |= DLSS_MV_LOW_RES;
    }
    if ctx.flags & FFX_MV_JITTERED != 0 {
        flags |= DLSS_MV_JITTERED;
    }
    if ctx.flags & FFX_DEPTH_INVERTED != 0 {
        flags |= DLSS_DEPTH_INVERTED;
    }
    if auto_exposure {
        flags |= DLSS_AUTO_EXPOSURE;
    }
    map.set_u32(c"CreationNodeMask", 1);
    map.set_u32(c"VisibilityNodeMask", 1);
    map.set_u32(c"Width", render[0]);
    map.set_u32(c"Height", render[1]);
    map.set_u32(c"OutWidth", output[0]);
    map.set_u32(c"OutHeight", output[1]);
    map.set_i32(c"PerfQualityValue", quality);
    map.set_i32(c"DLSS.Feature.Create.Flags", flags);
    map.set_i32(c"DLSS.Enable.Output.Subrects", 0);
    map.set_i32(c"FreeMemOnReleaseFeature", 1);
    let (feature_id, hints, preset_val) = if let Some(is_packed) = packed {
        map.set_i32(c"DLSS.Denoise.Mode", 1);
        map.set_i32(c"DLSS.Roughness.Mode", i32::from(is_packed));
        map.set_i32(c"DLSS.Use.HW.Depth", 1);
        (
            NGX_FEATURE_SUPER_SAMPLING_DENOISING,
            [
                c"RayReconstruction.Hint.Render.Preset.DLAA",
                c"RayReconstruction.Hint.Render.Preset.Quality",
                c"RayReconstruction.Hint.Render.Preset.Balanced",
                c"RayReconstruction.Hint.Render.Preset.Performance",
                c"RayReconstruction.Hint.Render.Preset.UltraPerformance",
                c"RayReconstruction.Hint.Render.Preset.UltraQuality",
            ],
            crate::rr::preset(),
        )
    } else {
        (
            NGX_FEATURE_SUPER_SAMPLING,
            [
                c"DLSS.Hint.Render.Preset.DLAA",
                c"DLSS.Hint.Render.Preset.Quality",
                c"DLSS.Hint.Render.Preset.Balanced",
                c"DLSS.Hint.Render.Preset.Performance",
                c"DLSS.Hint.Render.Preset.UltraPerformance",
                c"DLSS.Hint.Render.Preset.UltraQuality",
            ],
            ngx.preset,
        )
    };
    for hint in hints {
        map.set_u32(hint, preset_val);
    }
    let mut handle = std::ptr::null_mut();
    // (What the feature takes of the card is in no pool of the account:
    // the system's figures around its making say it.)
    let memory = |when| {
        if let Some(host) = crate::host::host() {
            host.log_video_memory(when);
        }
    };
    memory(if packed.is_some() {
        "right before the DLSS Ray Reconstruction feature is made"
    } else {
        "right before the DLSS feature is made"
    });
    // SAFETY: an open host list, a map of the core's and its out pointer.
    // The VRAM trace's NGX/DLSS site (`crate::vramtrace`).
    let result = {
        let _vt = crate::vramtrace::scope(crate::vramtrace::Site::Ngx);
        unsafe { (ngx.create)(list, feature_id, params, &mut handle) }
    };
    memory(if packed.is_some() {
        "right after the DLSS Ray Reconstruction feature is made"
    } else {
        "right after the DLSS feature is made"
    });
    if !succeeded(result) || handle.is_null() {
        // SAFETY: a map from `allocate`.
        unsafe { (ngx.destroy)(params) };
        once_failed(if packed.is_some() { "creating Ray Reconstruction feature" } else { "creating the feature" }, result);
        return None;
    }
    CREATED.fetch_add(1, Relaxed);
    if packed.is_none() {
        // Count successful SR creation (including standby) from the start of
        // the request, so a slow NGX call cannot hide a quick fallback.
        SR_BACKOFF.lock().unwrap_or_else(|e| e.into_inner()).created(started);
    }
    tracing::info!(
        render = format_args!("{}x{}", render[0], render[1]),
        output = format_args!("{}x{}", output[0], output[1]),
        perf_quality = quality,
        preset = preset_name(preset_val),
        flags = format_args!("{flags:#x}"),
        ray_reconstruction = packed.is_some(),
        packed_roughness = packed,
        "DLSS: feature made"
    );
    Some(Feature {
        handle: handle as usize,
        params: params as usize,
        released: AtomicBool::new(false),
        render,
        output,
        quality,
        auto_exposure,
        packed,
        last_evaluated: AtomicU64::new(0),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FeatureRequest {
    render: [u32; 2],
    output: [u32; 2],
    quality: i32,
    auto_exposure: bool,
    packed: Option<bool>,
}

// The exposure policy itself (use_auto_exposure, exposure_override,
// auto_exposure_override, parse_auto_exposure_override) is the parallel
// lane's 156149b, already landed above; the first-dispatch reset below
// and the feature-key tests are this lane's unique deltas on top of it.

#[cfg(test)]
type FeatureKey = ([u32; 2], [u32; 2], bool);

#[cfg(test)]
fn feature_fits((max, output, auto): FeatureKey, (render, upscale, requested): FeatureKey) -> bool {
    output == upscale && render[0] <= max[0] && render[1] <= max[1] && auto == requested
}

/// Choose the NGX mode from the active rectangle, never the allocation ceiling.
/// A near-native or one-axis match is still super resolution.
fn feature_request(
    console: Console,
    native_output: Option<(u32, u32)>,
    maximum: [u32; 2],
    render: [u32; 2],
    output: [u32; 2],
    auto_exposure: bool,
) -> FeatureRequest {
    let native = render == output
        && !output.contains(&0)
        && native_allowed(console, DLSS, native_output)
        && (console == Console::SeriesX || native_output == Some((output[0], output[1])));
    let quality = match perf_quality(render[0] as f32 / output[0].max(1) as f32) {
        5 if !native => 2,
        mode => mode,
    };
    FeatureRequest {
        render: if native { render } else { std::array::from_fn(|i| maximum[i].min(output[i]).max(render[i])) },
        output,
        quality,
        auto_exposure,
        packed: None,
    }
}

struct FeatureSlot<T = Feature> {
    feature: Option<Arc<T>>,
    /// A refused creation is only retried with a different request.
    refused: Option<FeatureRequest>,
    /// The idle-release tracker (only SR's slot uses it).
    idle: SrIdle,
}

impl<T> Default for FeatureSlot<T> {
    fn default() -> Self {
        Self { feature: None, refused: None, idle: SrIdle::default() }
    }
}

// Skip guide preparation only for a known refusal. Leave busy slots and
// any resident feature to ensure_feature, which checks reuse first
// (vodka #3033).
fn rr_refused<T>(slot: &Mutex<FeatureSlot<T>>, request: FeatureRequest, packed: bool) -> bool {
    let rr = FeatureRequest {
        packed: Some(packed),
        ..request
    };
    slot.try_lock()
        .is_ok_and(|slot| slot.feature.is_none() && slot.refused == Some(rr))
}

fn ensure_feature(
    ngx: &Ngx,
    ctx: &Context,
    slot: &Mutex<FeatureSlot>,
    raw: *mut c_void,
    render: [u32; 2],
    request: FeatureRequest,
) -> (Option<Arc<Feature>>, bool) {
    let mut slot = slot.lock().unwrap_or_else(|e| e.into_inner());
    if slot.feature.as_ref().is_some_and(|f| {
        f.output == request.output
            && f.quality == request.quality
            && render[0] <= f.render[0]
            && render[1] <= f.render[1]
            && f.auto_exposure == request.auto_exposure
            && f.packed == request.packed
    }) {
        return (slot.feature.clone(), false);
    }
    // A refused request can coexist with a different, prewarmed SR
    // feature. A cache hit on the refusal must leave that fallback intact.
    if slot.refused == Some(request) {
        return (None, false);
    }
    let feature = {
        let _held = lock();
        make_feature(ngx, ctx, raw, request).map(Arc::new)
    };
    if let Some(feature) = feature.as_ref() {
        // Tracked weakly so finish_shutdown can release strays before
        // NVSDK_NGX_D3D12_Shutdown1 (Legend cc1a33f).
        let mut tracked = LIVE_FEATURES.lock().unwrap_or_else(|e| e.into_inner());
        tracked.retain(|w| w.strong_count() > 0);
        tracked.push(Arc::downgrade(feature));
    }
    slot.refused = feature.is_none().then_some(request);
    let old = std::mem::replace(&mut slot.feature, feature.clone());
    // Dropping the last share calls NGX and takes its lock.
    drop(slot);
    drop(old);
    (feature, true)
}

fn release_idle<T>(slot: &Mutex<FeatureSlot<T>>, release: impl FnOnce(&mut SrIdle) -> bool) -> bool {
    let mut slot = slot.lock().unwrap_or_else(|e| e.into_inner());
    if slot.feature.is_none() || !release(&mut slot.idle) {
        return false;
    }
    let feature = slot.feature.take();
    drop(slot);
    drop(feature);
    true
}

/// Keep the DLSS Super Resolution feature resident in VRAM while DLSS Ray
/// Reconstruction is active (`LARP_DLSS_KEEP_SR`: default on; set `0`/`off`
/// to free SR when RR runs). Prevents synchronous NGX feature re-creation
/// freezes on cutscenes and black fades that briefly drop back from RR to SR
/// (credit: Xmarc / @recompdev).
fn keep_sr_with_rr() -> Option<bool> {
    static KEEP: OnceLock<Option<bool>> = OnceLock::new();
    *KEEP.get_or_init(|| std::env::var("LARP_DLSS_KEEP_SR").ok().and_then(|s| sr_override(&s)))
}

fn sr_override(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Avoid recreating a resident fallback on larger budgets just because
/// headroom dropped below 1 GiB: the recreation itself is the hitch
/// (vodka #3544 — 0.7.6's release-then-recreate cycle measured 235-475 ms
/// per SR recreation on a 16 GiB card). Still release it at the budget
/// limit. The smaller-budget rule, explicit override and prewarming are
/// unchanged. (ryaav's patch from the upstream thread.)
fn keep_sr_room(budget: u64, used: u64) -> bool {
    const GIB: u64 = 1 << 30;
    const LARGE_BUDGET: u64 = 12 * GIB;

    if budget >= LARGE_BUDGET {
        return used < budget;
    }
    budget >= 10 * GIB && budget.saturating_sub(used) >= GIB
}

// A context can be replaced during a settings change. Keep the backoff for
// the whole session, independently of each slot's consecutive RR frames.
enum SrBackoff {
    Armed,
    Released(Instant),
    Disabled,
}

static SR_BACKOFF: Mutex<SrBackoff> = Mutex::new(SrBackoff::Armed);

impl SrBackoff {
    fn created(&mut self, started: Instant) {
        if let Self::Released(released) = *self
            && let Some(elapsed) = started.checked_duration_since(released)
            && elapsed < Duration::from_secs(15)
        {
            *self = Self::Disabled;
            tracing::info!("DLSS: SR needed again soon after release, keeping it resident for this session");
        } else if let Self::Released(_) = *self {
            *self = Self::Armed;
        }
    }
}

#[derive(Default)]
struct SrIdle {
    last_rr: u64,
    clean: u32,
    since: Option<Instant>,
}

impl SrIdle {
    /// Whether the idle SR feature should be released after this clean RR
    /// dispatch. Brief fades can alternate RR and SR (Xmarc / @recompdev):
    /// require both consecutive dispatches and elapsed time before asking
    /// DXGI for the room, and at most once per grace interval.
    fn after_rr(
        &mut self,
        dispatch: u64,
        keep: Option<bool>,
        now: Instant,
        backoff: &Mutex<SrBackoff>,
        room: impl FnOnce() -> bool,
    ) -> bool {
        if let Some(keep) = keep {
            return !keep;
        }
        if self.last_rr.checked_add(1) != Some(dispatch) {
            *self = Self::default();
        }
        self.last_rr = dispatch;
        self.clean = self.clean.saturating_add(1);
        let since = *self.since.get_or_insert(now);
        if self.clean < 4 || now.duration_since(since) < Duration::from_secs(3) {
            return false;
        }
        // Recheck a retained feature at most once per grace interval.
        *self = Self::default();
        let mut backoff = backoff.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*backoff, SrBackoff::Disabled) || room() {
            return false;
        }
        *backoff = SrBackoff::Released(now);
        true
    }
}

// Tequila 94e3ef8: RR can first succeed well after dispatch one. Prepare
// SR on that creation if there's room and the fallback slot is vacant.
// Check vacancy under the same lock as creation so a concurrent SR
// evaluation can never lose its feature or its refusal history.
fn standby_request(rr: FeatureRequest, resident: bool, refused: Option<FeatureRequest>) -> Option<FeatureRequest> {
    let sr = FeatureRequest { packed: None, ..rr };
    (!resident && refused != Some(sr)).then_some(sr)
}

fn prewarm_room(budget: u64, used: u64) -> bool {
    budget >= 10 << 30 && budget.saturating_sub(used) >= 2 << 30
}

// Only the feature changes on success. A prior refusal belongs to the
// real SR request and must survive either outcome of this speculative one.
impl<T> FeatureSlot<T> {
    fn install_standby(&mut self, standby: &Option<Arc<T>>) {
        debug_assert!(self.feature.is_none());
        self.feature.clone_from(standby);
    }
}

// Adapted from vaststudios #672 (e52c97c1). Return the reset NGX actually
// used only on success. A failed RR attempt leaves SR's history independent.
fn evaluate_with_history(
    last_evaluated: &AtomicU64,
    dispatch: u64,
    reset: bool,
    evaluate: impl FnOnce(bool) -> u32,
) -> Result<bool, u32> {
    let last = last_evaluated.load(Relaxed);
    // A fresh feature (or one whose last evaluation failed) has no history
    // to build on: its first dispatch resets, as a missed dispatch does
    // (Legend cc1a33f's next_dispatch starts 0 and never equals 1).
    let reset = reset || last == 0 || last.checked_add(1) != Some(dispatch);
    let result = evaluate(reset);
    if succeeded(result) {
        last_evaluated.store(dispatch, Relaxed);
        Ok(reset)
    } else {
        last_evaluated.store(0, Relaxed);
        Err(result)
    }
}

fn view_to_clip(planes: [f32; 2], fov: f32, aspect: f32, depth_inverted: bool) -> Option<[[f32; 4]; 4]> {
    let near = planes[0].min(planes[1]);
    let far = planes[0].max(planes[1]);
    if !(near > 0.0 && far > near && far.is_finite() && fov > 0.01 && fov < 3.1 && aspect > 0.1 && aspect < 10.0) {
        return None;
    }
    let sx = 1.0 / ((fov / 2.0).tan() * aspect);
    let sy = 1.0 / (fov / 2.0).tan();
    let (a, b) = if depth_inverted {
        (near / (far - near), near * far / (far - near))
    } else {
        (far / (near - far), near * far / (near - far))
    };
    Some([[sx, 0.0, 0.0, 0.0], [0.0, sy, 0.0, 0.0], [0.0, 0.0, a, -1.0], [0.0, 0.0, b, 0.0]])
}

#[allow(clippy::too_many_arguments)]
fn set_eval_common(
    map: &Map,
    color: *mut c_void,
    out: *mut c_void,
    depth: *mut c_void,
    vectors: *mut c_void,
    exposure: Option<*mut c_void>,
    jitter: [f32; 2],
    scale: [f32; 2],
    render: [u32; 2],
    frame_ms: f32,
    pre_exposure: f32,
    reset: bool,
) {
    map.set_resource(c"Color", color);
    map.set_resource(c"Output", out);
    map.set_resource(c"Depth", depth);
    map.set_resource(c"MotionVectors", vectors);
    map.set_resource(c"ExposureTexture", exposure.unwrap_or(std::ptr::null_mut()));
    map.set_f32(c"Jitter.Offset.X", jitter[0]);
    map.set_f32(c"Jitter.Offset.Y", jitter[1]);
    map.set_f32(c"MV.Scale.X", if scale[0] == 0.0 { 1.0 } else { scale[0] });
    map.set_f32(c"MV.Scale.Y", if scale[1] == 0.0 { 1.0 } else { scale[1] });
    map.set_i32(c"Reset", i32::from(reset));
    map.set_f32(c"Sharpness", 0.0);
    map.set_u32(c"DLSS.Render.Subrect.Dimensions.Width", render[0]);
    map.set_u32(c"DLSS.Render.Subrect.Dimensions.Height", render[1]);
    map.set_f32(c"DLSS.Pre.Exposure", sanitize_pre_exposure(pre_exposure));
    map.set_f32(c"DLSS.Exposure.Scale", 1.0);
    map.set_f32(c"FrameTimeDeltaInMsec", frame_ms);
}

/// The title's pre-exposure where DLSS can use it (finite and above 0),
/// else 1: a NaN, an infinity, a 0 or a negative one would darken or blank
/// the picture DLSS hands back.
fn sanitize_pre_exposure(pre_exposure: f32) -> f32 {
    if pre_exposure.is_finite() && pre_exposure > 0.0 { pre_exposure } else { 1.0 }
}

/// A title resource's host copy, made readable as a draw's shader view is
/// (`draw.rs` `readable`): the title hands its upscaler inputs in a layout
/// shaders read them in.
fn input(list: &crate::host::HostList, resource: This) -> Option<*mut c_void> {
    input_resource(list, resource).map(ID3D12Resource::as_raw)
}

/// As [`input`], the host copy itself.
pub(crate) fn input_resource<'a>(list: &crate::host::HostList, resource: This) -> Option<&'a ID3D12Resource> {
    resolved_input(list, resource, crate::resource::alias_of(resource))
}

fn resolved_input<'a>(
    list: &crate::host::HostList,
    resource: This,
    source: Option<This>,
) -> Option<&'a ID3D12Resource> {
    const NON_PIXEL_SHADER_RESOURCE: u32 = 0x40;
    if resource.is_null() {
        return None;
    }
    let aliased = source.is_some_and(|source| crate::texture::alias(list, resource, source));
    #[cfg(feature = "diagnostics")]
    if !aliased
        && let Some(t) = crate::resource::host_resource(resource)
        && crate::texture::title_written(t)
    {
        crate::texture::used(resource);
    }
    #[cfg(not(feature = "diagnostics"))]
    let _ = aliased;
    crate::list::uses(list, resource, NON_PIXEL_SHADER_RESOURCE);
    crate::resource::host_resource(resource)
}

/// The output's host copy: the title hands its upscaler an output in the
/// unordered access layout.
fn output(list: &crate::host::HostList, resource: This) -> Option<*mut c_void> {
    output_resource(list, resource).map(ID3D12Resource::as_raw)
}

/// As [`output`], the host copy itself.
pub(crate) fn output_resource<'a>(list: &crate::host::HostList, resource: This) -> Option<&'a ID3D12Resource> {
    const UNORDERED_ACCESS: u32 = 0x8;
    if resource.is_null() {
        return None;
    }
    crate::list::uses(list, resource, UNORDERED_ACCESS);
    crate::resource::host_resource(resource)
}

// Adapted from ZerefDragnee1l's LarpCity #1558. The title can leave the
// reactive mask in its producer's UAV layout. input() tracks use, while
// transitions on title textures must be recorded as enhanced barriers.
const MASK_READ: u32 = 0x40; // D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
const MASK_OFFSET: usize = 0xD8;
const MASK_STATE: usize = 0x100;
const _: () = assert!(MASK_STATE == 0x100);

/// `FfxApiResourceState` bits as the legacy D3D12 states the runtime's
/// barriers give them (`ffxGetDX12StateFromResourceState`): unordered access,
/// compute/pixel read, copy source or destination, render target, depth
/// attachment, common.
fn legacy_state(state: u32) -> u32 {
    const UNORDERED_ACCESS: u32 = 1 << 1;
    const COMPUTE_READ: u32 = 1 << 2;
    const MAP: [(u32, u32); 9] = [
        (UNORDERED_ACCESS, 0x8),
        (COMPUTE_READ, 0x40),
        (1 << 3, 0x80),   // pixel read
        (1 << 4, 0x800),  // copy source
        (1 << 5, 0x400),  // copy destination
        (1 << 6, 0x200),  // indirect argument
        (1 << 8, 0x4),    // render target
        (1 << 9, 0x10),   // depth attachment
        (1 << 0, 0),      // common
    ];
    MAP.iter().filter(|(bit, _)| state & bit != 0).fold(0, |s, (_, legacy)| s | legacy)
}

/// A texture state a title producer can hold, in the `FfxApiResource`
/// state field's bits, as the legacy D3D12 state to transition from: `None`
/// where it is one no copy or shader read of ours can go from. Read states
/// combine; a write layout stands alone; neither an unsupported bit nor an
/// empty state means COMMON.
fn legacy_texture_state(state: u32) -> Option<u32> {
    const READS: u32 = (1 << 3) | (1 << 2) | (1 << 4);
    const SINGLE: u32 = (1 << 0) | (1 << 1) | (1 << 5) | (1 << 8) | (1 << 9);
    let readable = state != 0 && state & !READS == 0;
    (readable || (state.is_power_of_two() && state & SINGLE != 0)).then(|| legacy_state(state))
}

/// RR and its SR fallback borrow the same title texture. Restore the
/// producer's layout once, including on a failed fallback's early return.
struct RestoreMask<F: Fn(u32, u32)> {
    transition: F,
    before: u32,
}

impl<F: Fn(u32, u32)> Drop for RestoreMask<F> {
    fn drop(&mut self) {
        (self.transition)(MASK_READ, self.before);
    }
}

fn reactive_input<T, F: Fn(u32, u32)>(
    state: Option<u32>,
    placed_alias: bool,
    transition: F,
    input: impl FnOnce() -> Option<T>,
) -> (Option<T>, Option<RestoreMask<F>>) {
    let Some(state) = state else { return (None, None) };
    let Some(before) = legacy_texture_state(state) else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                state = format_args!("{state:#x}"),
                "DLSS: skipping title reactive mask with unsupported texture state (said once)"
            );
        }
        return (None, None);
    };
    // For a format alias the input path copies into an untracked placed
    // texture in COMMON. The producer layout does not describe that copy.
    let restore = (!placed_alias && before & MASK_READ == 0).then(|| {
        transition(before, MASK_READ);
        RestoreMask { transition, before }
    });
    match input() {
        Some(resource) => (Some(resource), restore),
        None => (None, None), // drop any restore guard before returning
    }
}

/// `ffxDispatch(context, description)`: DLSS evaluated where the title's
/// list stands.
/// `LARP_DLSS_AUTO_EXPOSURE` / `LARP_UPSCALER_AUTO_EXPOSURE`:
/// `0`/`off` forces the title texture's exposure when there is one,
/// `1`/`auto` forces NGX's automatic exposure, unset follows the texture.
fn parse_auto_exposure_override(raw: Option<&str>) -> Option<bool> {
    match raw.map(str::trim).map(str::to_ascii_lowercase) {
        Some(v) if v == "0" || v == "off" || v == "false" => Some(false),
        Some(v) if v == "1" || v == "on" || v == "auto" || v == "true" => Some(true),
        _ => None,
    }
}

/// Legend G02 (sov87 PR #248 a815f149; RicerBoy/DropItLikeItsHot 3cce948,
/// GPL-3.0-or-later): the DLSS-specific override first, then the general
/// upscaler one. `None` leaves the texture's presence to decide.
fn exposure_override(dlss: Option<&str>, general: Option<&str>) -> Option<bool> {
    parse_auto_exposure_override(dlss).or_else(|| parse_auto_exposure_override(general))
}

/// Automatic exposure only without a title exposure texture, or with an
/// explicit override: a feature made for the wrong exposure source never
/// serves the other kind.
fn use_auto_exposure(texture: bool, value: Option<bool>) -> bool {
    !texture || value.unwrap_or(false)
}

fn auto_exposure_override() -> Option<bool> {
    static OVERRIDE: OnceLock<Option<bool>> = OnceLock::new();
    *OVERRIDE.get_or_init(|| {
        let value = exposure_override(
            std::env::var("LARP_DLSS_AUTO_EXPOSURE").ok().as_deref(),
            std::env::var("LARP_UPSCALER_AUTO_EXPOSURE").ok().as_deref(),
        );
        if let Some(enabled) = value {
            tracing::info!(
                enabled,
                "DLSS: auto-exposure override active (LARP_DLSS_AUTO_EXPOSURE, then LARP_UPSCALER_AUTO_EXPOSURE)"
            );
        }
        value
    })
}

pub extern "system" fn dispatch(context: *mut *mut c_void, desc: *const u8) -> u32 {
    let _zone = larp_tracy::zone!("upscaler: evaluate");
    if context.is_null() || desc.is_null() {
        return FFX_PARAMETER;
    }
    if header_type(desc) != DISPATCH_UPSCALE {
        once_unknown("dispatch", header_type(desc));
        return FFX_UNKNOWN_DESCTYPE;
    }
    // SAFETY: the title's slot, holding what `create_context` wrote.
    let ctx = unsafe { context.read() };
    if ctx.is_null() {
        return FFX_PARAMETER;
    }
    // SAFETY: made by `create_context`, alive until the title destroys it.
    let ctx = unsafe { &*ctx.cast::<Context>() };
    let title_list = read::<usize>(desc, 0x10) as This;
    // `FfxApiResource`: the resource first, 0x30 bytes each.
    let resource = |offset: usize| read::<usize>(desc, offset) as This;
    let (color, depth, vectors, exposure, out) =
        (resource(0x18), resource(0x48), resource(0x78), resource(0xA8), resource(0x138));
    let title_mask = resource(MASK_OFFSET);
    let jitter = signed_jitter(
        [read(desc, 0x168), read(desc, 0x16C)],
        dlss_negates(NGX.get().map(|ngx| ngx.negate_jitter)),
    );
    let scale: [f32; 2] = [read(desc, 0x170), read(desc, 0x174)];
    let render: [u32; 2] = [read(desc, 0x178), read(desc, 0x17C)];
    let upscale: [u32; 2] = [read(desc, 0x180), read(desc, 0x184)];
    let frame_ms: f32 = read(desc, 0x190);
    let pre_exposure: f32 = read(desc, 0x194);
    let reset = read::<u8>(desc, 0x198) != 0;
    let dispatch_flags: u32 = read(desc, 0x1AC);
    if dispatch_flags != 0 {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(flags = format_args!("{dispatch_flags:#x}"), "DLSS: a dispatch has FidelityFX flags DLSS has no input for (said once)");
        }
    }
    SIZES.store(pack_sizes([render[0], render[1], upscale[0], upscale[1]]), Relaxed);
    if upscale[0] > 0 && render[0] > 0 {
        crate::mip_bias::set_scale(Some(render[0] as f32 / upscale[0] as f32));
    }
    {
        let mut j = JITTER.lock().unwrap_or_else(|e| e.into_inner());
        let j = j.get_or_insert([f32::MAX, f32::MIN, f32::MAX, f32::MIN]);
        *j = [j[0].min(jitter[0]), j[1].max(jitter[0]), j[2].min(jitter[1]), j[3].max(jitter[1])];
    }
    {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::debug!(
                render = format_args!("{}x{}", render[0], render[1]),
                upscale = format_args!("{}x{}", upscale[0], upscale[1]),
                jitter = format_args!("{} {}", jitter[0], jitter[1]),
                motion_scale = format_args!("{} {}", scale[0], scale[1]),
                frame_ms,
                pre_exposure,
                reset,
                exposure_given = !exposure.is_null(),
                upscaler = "DLSS",
                "upscaler: the title's first upscaler dispatch"
            );
        }
    }
    #[cfg(feature = "diagnostics")]
    asked(
        Asked {
            resources: [color, depth, vectors, exposure, out].map(|r| r as usize),
            sizes: [render[0], render[1], upscale[0], upscale[1]],
            reset,
            sound: [pre_exposure.is_finite() && pre_exposure > 0.0, frame_ms.is_finite() && frame_ms > 0.0],
        },
        pre_exposure,
        frame_ms,
    );
    let Some(ngx) = ngx() else { return FFX_ERROR };
    let mut evaluated_reset = None;
    let mut ran = false;
    let (title_color, title_depth, title_vectors) = (color, depth, vectors);
    let dispatch = ctx.dispatches.fetch_add(1, Relaxed) + 1;
    if reset {
        crate::rr::reset_guides(Some(crate::queue::presented() + 1));
    }
    crate::list::with_state(title_list, |list, state| {
        ran = true;
        // The colour's host copy once, for the upscaler and Ray Reconstruction both.
        let color_res = input_resource(list, title_color).cloned();
        let found = (color_res.as_ref().map(Interface::as_raw), input(list, depth), input(list, vectors), output(list, out));
        let (Some(color), Some(depth), Some(vectors), Some(out)) = found else {
            SKIPPED.fetch_add(1, Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Relaxed) {
                tracing::warn!(
                    colour = found.0.is_some(),
                    depth = found.1.is_some(),
                    motion_vectors = found.2.is_some(),
                    output = found.3.is_some(),
                    "DLSS: a dispatch recorded nothing; a resource the title named has no host copy (false), and the \
                     output keeps what it had (said once; counted)"
                );
            }
            return;
        };
        let exposure = input(list, exposure);
        let mask_state = (bias_mask::use_title()
            && !title_mask.is_null()
            && crate::resource::host_side(title_mask).is_some())
            .then(|| read::<u32>(desc, MASK_STATE));
        let mask_alias = mask_state.and_then(|_| crate::resource::alias_of(title_mask));
        let (reactive, restore_mask) = reactive_input(
            mask_state,
            mask_alias.is_some(),
            |from, to| crate::barriers::title_transition(list, title_mask as usize, u32::MAX, from, to),
            || resolved_input(list, title_mask, mask_alias).map(ID3D12Resource::as_raw),
        );
        if exposure.is_none() {
            NO_EXPOSURE.fetch_add(1, Relaxed);
        }
        let raw = list.list.as_raw();
        // Legend G02 (sov87 PR #248, a815f149; RicerBoy/DropItLikeItsHot
        // 3cce948, GPL-3.0-or-later): prefer the title's exposure texture
        // when there is one — a feature made for automatic exposure (the
        // context's flag, or an early dispatch without a texture)
        // reconstructs with exposure the title never intended, which reads
        // as "upscale, not reconstruct" (lmb #9's vegetation).
        let auto_exposure = use_auto_exposure(exposure.is_some(), auto_exposure_override());
        static SEEN: [std::sync::Once; 2] = [const { std::sync::Once::new() }; 2];
        SEEN[usize::from(exposure.is_some())].call_once(|| {
            tracing::info!(texture = exposure.is_some(), auto_exposure, "DLSS: exposure source");
        });
        let native_output = BUDGETED_OUTPUT.get().copied().filter(|_| f32::from_bits(selection() as u32) == 1.0);
        let request = feature_request(crate::console::current(), native_output, ctx.max_render, render, upscale, auto_exposure);
        let hdr = ctx.flags & FFX_HDR != 0;
        let planes = [read(desc, 0x19C), read(desc, 0x1A0)];
        let fov = read(desc, 0x1A4);
        let depth_inverted = ctx.flags & FFX_DEPTH_INVERTED != 0;
        let sharpen_src = crate::sharpen::prepare_dlss_target(out, hdr);
        let dlss_out = sharpen_src.as_ref().map_or(out, |(r, _, _)| {
            list.keep(r);
            r.as_raw()
        });

        let refused = |packed| rr_refused(&ctx.rr_feature, request, packed);
        if let Some(guides) =
            crate::rr::gather(list, render, ctx.flags, color_res.as_ref(), refused)
        {
            let request = FeatureRequest { packed: Some(guides.packed), ..request };
            let (feature, made) = ensure_feature(ngx, ctx, &ctx.rr_feature, raw, render, request);
            if let Some(feature) = feature {
                crate::cardzones::own(list, "layer: DLSS Ray Reconstruction");
                let map = Map { params: feature.params as *mut Params, layout: ngx.layout };
                let aspect = guides
                    .view
                    .filter(|v| v.scale[0] > 0.0 && v.scale[1] > 0.0)
                    .map_or(upscale[0] as f32 / upscale[1].max(1) as f32, |v| v.scale[1] / v.scale[0]);
                let wtv = guides.view.map(|v| v.world_to_view);
                let vtc = view_to_clip(planes, fov, aspect, depth_inverted);
                let rr_reset = reset || crate::rr::switching(true);
                let rr_reactive = bias_mask::for_dispatch(true, reactive, guides.reactive.as_ref().map(Interface::as_raw));
                let guard = EvalGuard::new();
                let result = {
                    let _held = lock();
                    evaluate_with_history(&feature.last_evaluated, dispatch, rr_reset, |reset| {
                        set_eval_common(&map, color, dlss_out, depth, vectors, exposure, jitter, scale, render, frame_ms, pre_exposure, reset);
                        map.set_resource(c"DLSS.Input.DiffuseAlbedo", guides.albedo.as_raw());
                        map.set_resource(c"DLSS.Input.SpecularAlbedo", guides.specular.as_raw());
                        map.set_resource(c"GBuffer.Normals", guides.normals.as_raw());
                        map.set_resource(c"GBuffer.Roughness", guides.roughness.as_ref().map_or(std::ptr::null_mut(), Interface::as_raw));
                        map.set_resource(c"DLSSD.SpecularHitDistance", guides.hit.as_ref().map_or(std::ptr::null_mut(), Interface::as_raw));
                        map.set_resource(c"DLSS.Input.Bias.Current.Color.Mask", rr_reactive.unwrap_or(std::ptr::null_mut()));
                        map.set_resource(c"GBuffer.SpecularMvec", guides.specular_mv.as_ref().map_or(std::ptr::null_mut(), Interface::as_raw));
                        map.set_pointer(c"WorldToViewMatrix", wtv.as_ref().map_or(std::ptr::null(), |m| m.as_ptr().cast()));
                        map.set_pointer(c"ViewToClipMatrix", vtc.as_ref().map_or(std::ptr::null(), |m| m.as_ptr().cast()));
                        // SAFETY: open host list, live RR feature, guide textures and parameter map.
                        unsafe { (ngx.evaluate)(raw, feature.handle as *const c_void, map.params, std::ptr::null()) }
                    })
                };
                state.after_foreign(list);
                list.hold(Box::new((feature, guard)));
                evaluated_reset = result.map_err(crate::rr::eval_failed).ok();
                if evaluated_reset.is_some() {
                    let keep = keep_sr_with_rr();
                    if keep != Some(true)
                        && release_idle(&ctx.feature, |idle| {
                            idle.after_rr(dispatch, keep, Instant::now(), &SR_BACKOFF, || {
                                crate::cardmem::fresh_figures()
                                    .is_some_and(|m| keep_sr_room(m.budget, m.used))
                            })
                        })
                    {
                        tracing::info!("DLSS: released idle SR while RR is active");
                    } else if keep != Some(false) && made && crate::enabled_by_default("LARP_RR_PREWARM_SR") {
                        let mut slot = ctx.feature.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(sr) = standby_request(request, slot.feature.is_some(), slot.refused)
                            && crate::cardmem::fresh_figures().is_some_and(|m| prewarm_room(m.budget, m.used))
                        {
                            let standby = {
                                let _held = lock();
                                make_feature(ngx, ctx, raw, sr).map(Arc::new)
                            };
                            // A speculative failure must not poison a real SR request.
                            slot.install_standby(&standby);
                            drop(slot);
                            state.after_foreign(list);
                            if let Some(feature) = standby {
                                list.hold(Box::new(feature));
                            }
                        }
                    }
                    crate::rr::took(true);
                    crate::rr::eval_succeeded();
                }
            } else {
                if made || guides.converted {
                    state.after_foreign(list);
                }
                crate::rr::creation_failed();
            }
        }

        if evaluated_reset.is_none() {
            if !crate::rr::ready() && release_idle(&ctx.rr_feature, |_| true) {
                crate::rr::release_guides();
            }
            let (feature, made) = ensure_feature(ngx, ctx, &ctx.feature, raw, render, request);
            let Some(feature) = feature else {
                if made {
                    state.after_foreign(list);
                }
                return;
            };
            let map = Map { params: feature.params as *mut Params, layout: ngx.layout };
            crate::cardzones::own(list, "layer: DLSS upscale");
            let sr_reset = reset || crate::rr::switching(false);
            let sr_reactive = bias_mask::for_dispatch(false, reactive, None);
            let guard = EvalGuard::new();
            let result = {
                let _held = lock();
                evaluate_with_history(&feature.last_evaluated, dispatch, sr_reset, |reset| {
                    set_eval_common(&map, color, dlss_out, depth, vectors, exposure, jitter, scale, render, frame_ms, pre_exposure, reset);
                    map.set_resource(c"DLSS.Input.Bias.Current.Color.Mask", sr_reactive.unwrap_or(std::ptr::null_mut()));
                    // SAFETY: an open host list, a live feature and its map.
                    unsafe { (ngx.evaluate)(raw, feature.handle as *const c_void, map.params, std::ptr::null()) }
                })
            };
            state.after_foreign(list);
            list.hold(Box::new((feature, guard)));
            evaluated_reset = result.map_err(|result| once_failed("evaluating", result)).ok();
            if evaluated_reset.is_some() {
                crate::rr::took(false);
            }
        }

        drop(restore_mask);
        if let Some(reset) = evaluated_reset {
            EVALUATED.fetch_add(1, Relaxed);
            RESETS.fetch_add(u64::from(reset), Relaxed);
            if dispatch == 1 {
                tracing::info!(
                    input = format_args!("{}x{}", render[0], render[1]),
                    output = format_args!("{}x{}", upscale[0], upscale[1]),
                    perf_quality = request.quality,
                    "DLSS: first frame evaluated"
                );
            }
            if let Some((src, strength, mode)) = sharpen_src {
                crate::sharpen::record_from(list, state, &src, out, hdr, strength, mode);
            }
            // The frame's depth, motion vectors and camera, for the frame
            // generated at its present.
            crate::dlssfg::dispatched(
                list,
                title_list,
                &crate::dlssfg::Dispatched {
                    depth: title_depth,
                    vectors: title_vectors,
                    render,
                    upscale,
                    vectors_scale: scale,
                    jitter,
                    reset,
                    planes,
                    fov,
                    depth_inverted,
                    vectors_jittered: ctx.flags & FFX_MV_JITTERED != 0,
                    vectors_at_output: ctx.flags & FFX_DISPLAY_RESOLUTION_MV != 0,
                },
            );
        }
    });
    if !ran {
        SKIPPED.fetch_add(1, Relaxed);
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::warn!(
                list = format_args!("{:#x}", title_list as usize),
                "DLSS: a dispatch recorded nothing; the list the title named has no host list, and the output keeps \
                 what it had (said once; counted)"
            );
        }
    }
    if evaluated_reset.is_some() {
        FFX_OK
    } else {
        crate::dlssfg::missed_upscale(ran.then_some(title_list));
        FFX_ERROR
    }
}

// SAFETY: two integers that name NGX objects; they are used under `LOCK`.
unsafe impl Send for Feature {}
// SAFETY: as above.
unsafe impl Sync for Feature {}

/// The report's line (diagnostics builds): what was counted since the last.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) {
    if NGX.get().is_none() {
        return;
    }
    let per = |v: &AtomicU64| v.swap(0, Relaxed) as f64 / frames;
    let jitter = JITTER.lock().unwrap_or_else(|e| e.into_inner()).take();
    let jitter = jitter.map_or("none".to_owned(), |j| format!("x {:.3}..{:.3}, y {:.3}..{:.3}", j[0], j[1], j[2], j[3]));
    let s = unpack_sizes(SIZES.load(Relaxed));
    let pre = PRE_EXPOSURE.lock().unwrap_or_else(|e| e.into_inner()).take();
    let pre = pre.map_or("none".to_owned(), |(p, bad)| format!("{}..{}, {bad} not finite", p[0], p[1]));
    tracing::debug!(
        "  upscaler (LARP_UPSCALER) per frame: DLSS {:.2} evaluated, {:.2} failed, {:.2} resets, {:.2} dispatches \
         with nothing recorded (no host list or resource), {:.2} without an exposure texture; queries {:.2} \
         phase counts, {:.2} jitters, {:.2} memory, {:.2} other; jitter passed {jitter}; pre-exposure passed {pre}; \
         last render {}x{}, output {}x{}; since the start {} DLSS features made, {} released, {} mode picks answered \
         with FidelityFX",
        per(&EVALUATED),
        per(&FAILED),
        per(&RESETS),
        per(&SKIPPED),
        per(&NO_EXPOSURE),
        per(&QUERIES[0]),
        per(&QUERIES[1]),
        per(&QUERIES[2]),
        per(&QUERIES[3]),
        s[0],
        s[1],
        s[2],
        s[3],
        CREATED.load(Relaxed),
        RELEASED.load(Relaxed),
        FORCED.load(Relaxed),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn jitter_overrides_apply_only_to_the_selected_backend() {
        let j = [0.25, -0.5];
        for ngx in [None, Some(false), Some(true)] {
            // (Upstream walks the FSR/XeSS dispatch combinations too; this
            // fork has only DLSS, so the pair is fixed.)
            let parsed = super::signed_jitter(j, super::dlss_negates(ngx));
            let flip = ngx == Some(true);
            assert_eq!(parsed, if flip { [-0.25, 0.5] } else { j });
        }
    }

    use super::{
        Console, DLSS, OWN, QUALITY, feature_request, scaled_size, native_allowed, perf_quality,
        resolved_scale, sanitize_pre_exposure,
    };

    #[test]
    fn exposure_policy_and_strict_feature_key() {
        use super::{exposure_override, parse_auto_exposure_override, use_auto_exposure};
        // The lane-landed parser also maps "auto" to forcing automatic.
        assert_eq!(exposure_override(Some("0"), Some("1")), Some(false));
        assert_eq!(exposure_override(Some("auto"), Some("1")), Some(true));
        assert_eq!(exposure_override(None, Some("0")), Some(false));
        assert_eq!(parse_auto_exposure_override(Some(" on ")), Some(true));
        assert_eq!(parse_auto_exposure_override(Some("NEGATIVE")), None);
        // A title texture wins unless the override forces otherwise.
        assert!(!use_auto_exposure(true, None));
        assert!(use_auto_exposure(true, Some(true)));
        assert!(!use_auto_exposure(true, Some(false)));
        assert!(use_auto_exposure(false, None));
        assert!(use_auto_exposure(false, Some(false)));
    }

    #[test]
    fn dlss_jitter_phase_count_floors_at_sixteen_and_ceils() {
        // Native/DLAA and Ultra Quality hold full sub-pixel coverage; the
        // ratio-squared steps ceil, never truncate.
        let count = |render: u32, display: u32| {
            let ratio = display as f32 / render as f32;
            ((8.0f32 * ratio * ratio).ceil() as i32).max(16)
        };
        assert_eq!(count(2560, 2560), 16);
        assert_eq!(count(1968, 2560), 16);
        assert_eq!(count(1712, 2560), 18);
        assert_eq!(count(1488, 2560), 24);
        assert_eq!(count(1280, 2560), 32);
        assert_eq!(count(848, 2560), 73);
    }

    #[test]
    fn unavailable_names_the_asked_upscalers_recorded_error_only() {
        // vodka a99e7d9's unavailable test, reduced to this fork's
        // single-runtime MISSING table: a recorded detail is appended for
        // the DLSS slot; anything else stays the plain "Not there" line.
        let _ = super::MISSING[0].set("driver too old".to_owned());
        assert_eq!(super::unavailable(DLSS, "none"), "Not there: none. DLSS: driver too old.");
        assert_eq!(super::unavailable(super::DEFAULT, "none"), "Not there: none.");
    }

    #[test]
    fn exposure_policy_and_feature_key() {
        use super::{exposure_override, feature_fits, use_auto_exposure};
        assert_eq!(exposure_override(Some("0"), Some("1")), Some(false));
        assert_eq!(exposure_override(Some("auto"), Some("1")), Some(true));
        assert_eq!(exposure_override(None, None), None);
        assert!(use_auto_exposure(false, Some(false)));
        assert!(use_auto_exposure(true, Some(true)));
        assert!(!use_auto_exposure(true, None));
        for made in [false, true] {
            for asked in [false, true] {
                let key = ([1200, 800], [2400, 1600], made);
                assert_eq!(feature_fits(key, ([960, 720], key.1, asked)), made == asked);
                assert!(!feature_fits(key, ([1201, 720], key.1, asked)));
                assert!(!feature_fits(key, (key.0, [1800, 1200], asked)));
            }
        }
    }

    #[test]
    fn the_dlss_preset_is_a_letter_or_a_number_ngx_knows_else_refused() {
        use super::{parse_preset, preset_name};
        // Unset, blank, auto, or default -> the default handed in (on a host
        // that asks K, auto is K; on one that asks 0, auto is 0).
        for value in [None, Some(""), Some("  "), Some("\t"), Some("auto"), Some("AUTO"), Some("default"), Some(" Default ")] {
            assert_eq!(parse_preset(value, 0), Ok(0), "{value:?}");
            assert_eq!(parse_preset(value, 11), Ok(11), "{value:?}");
        }
        assert_eq!(preset_name(0), "Auto (NVIDIA default)");
        assert_eq!(parse_preset(Some("L"), 0), Ok(12));
        assert_eq!(parse_preset(Some(" k "), 0), Ok(11));
        assert_eq!(parse_preset(Some("m"), 0), Ok(13));
        assert_eq!(parse_preset(Some("13"), 0), Ok(13));
        assert_eq!(parse_preset(Some("0"), 11), Ok(0));
        assert_eq!(parse_preset(Some("15"), 0), Ok(15));
        // Refused, with the trimmed value for the warning: the caller asks Default (0).
        assert_eq!(parse_preset(Some("Z"), 0), Err("Z"));
        assert_eq!(parse_preset(Some(" z "), 0), Err("z"));
        assert_eq!(parse_preset(Some("KL"), 0), Err("KL"));
        assert_eq!(parse_preset(Some("16"), 0), Err("16"));
        assert_eq!(parse_preset(Some("99"), 0), Err("99"));
        assert_eq!(parse_preset(Some("-1"), 0), Err("-1"));
        assert_eq!(parse_preset(Some("1.5"), 0), Err("1.5"));
    }

    #[test]
    fn the_upscaler_env_says_off_by_text_or_number() {
        use super::wanted_for;
        assert!(wanted_for(None));
        assert!(wanted_for(Some("")));
        assert!(wanted_for(Some("dlss")));
        assert!(wanted_for(Some("1")));
        assert!(!wanted_for(Some("off")));
        assert!(!wanted_for(Some(" OFF ")));
        assert!(!wanted_for(Some("Off")));
        // `0` is the settings' off too (larp #1656, Legend d9259d4).
        assert!(!wanted_for(Some("0")));
        assert!(!wanted_for(Some(" 0 ")));
    }

    #[test]
    fn the_negate_jitter_word_is_trimmed_and_case_insensitive() {
        use super::parse_negate_jitter;
        assert!(parse_negate_jitter(Some("negate")));
        assert!(parse_negate_jitter(Some(" negate\r\n")));
        assert!(parse_negate_jitter(Some("NEGATE")));
        assert!(!parse_negate_jitter(None));
        assert!(!parse_negate_jitter(Some("")));
        assert!(!parse_negate_jitter(Some("negated")));
    }

    #[test]
    fn frame_history_forwards_the_evaluated_reset_across_gaps_and_switches() {
        use super::{AtomicU64, evaluate_with_history};
        let sr = AtomicU64::new(0);
        let rr = AtomicU64::new(0);
        // The caller supplies the title reset or a change of mode. A gap
        // in this feature's dispatch numbers — or a fresh feature's very
        // first dispatch — can also force a reset.
        for (feature, dispatch, requested, expected) in [
            (&sr, 1, false, true),
            (&sr, 2, false, false),
            (&sr, 4, false, true),
            (&sr, 5, false, false),
            (&sr, 6, true, true),
            (&rr, 7, true, true),
            (&rr, 8, false, false),
            (&sr, 9, true, true),
            (&sr, 10, false, false),
        ] {
            let published = evaluate_with_history(feature, dispatch, requested, |reset| {
                assert_eq!(reset, expected, "NGX dispatch {dispatch}");
                1
            });
            assert_eq!(published, Ok(expected), "generation dispatch {dispatch}");
        }
    }

    #[test]
    fn frame_history_only_publishes_the_successful_fallback() {
        use super::{AtomicU64, evaluate_with_history};
        const FAILED: u32 = 0xBAD0_0001;
        // A failed switch away from continuous SR must not reset SR.
        // Conversely, falling back from continuous RR must reset SR.
        for was_rr in [false, true] {
            let rr = AtomicU64::new(if was_rr { 5 } else { 4 });
            let sr = AtomicU64::new(if was_rr { 4 } else { 5 });
            let attempt = evaluate_with_history(&rr, 6, !was_rr, |reset| {
                assert_eq!(reset, !was_rr);
                FAILED
            });
            assert_eq!(attempt, Err(FAILED));
            assert_eq!(evaluate_with_history(&sr, 6, was_rr, |_| 1), Ok(was_rr));
            assert_eq!(evaluate_with_history(&sr, 7, false, |_| 1), Ok(false));
        }
        let sr = AtomicU64::new(5);
        assert_eq!(evaluate_with_history(&sr, 6, false, |_| FAILED), Err(FAILED));
        assert_eq!(evaluate_with_history(&sr, 7, false, |_| 1), Ok(true));
    }

    #[test]
    fn reactive_mask_missing_or_invalid_does_not_bind_or_transition() {
        // None covers an opt-out, null resource or absent host copy. The
        // unsupported state must not accidentally turn into COMMON.
        for state in [None, Some(0), Some(1 << 7), Some(1 << 6), Some(0x8000_0004), Some(2 | 4)] {
            let (input, restore) = super::reactive_input::<u32, _>(
                state,
                false,
                |_, _| panic!("unexpected barrier"),
                || panic!("unexpected input"),
            );
            assert_eq!(input, None);
            assert!(restore.is_none());
        }
    }

    #[test]
    fn reactive_mask_alias_keeps_the_copy_destination_in_common() {
        let (input, restore) = super::reactive_input(
            Some(2),
            true,
            |_, _| panic!("producer state does not apply to the alias"),
            || Some(7),
        );
        assert_eq!(input, Some(7));
        assert!(restore.is_none());
    }

    #[test]
    fn reactive_mask_compute_read_needs_no_transition() {
        for state in [4, 4 | 8, 4 | 16] {
            let (input, restore) = super::reactive_input(
                Some(state),
                false,
                |_, _| panic!("unexpected barrier"),
                || Some(7),
            );
            assert_eq!(input, Some(7));
            assert!(restore.is_none());
        }
    }

    #[test]
    fn reactive_mask_scopes_both_evaluations_and_restores_on_early_exit() {
        use std::cell::RefCell;
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Step { Barrier(u32, u32), Lookup, Rr, Sr }
        use Step::*;
        for (state, before) in [(1, 0), (2, 8), (8, 0x80), (16, 0x800), (32, 0x400), (256, 4), (512, 0x10)] {
            for (found, rr_ok, sr_ready) in [(false, false, false), (true, true, false), (true, false, false), (true, false, true)] {
                let trace = RefCell::new(Vec::new());
                let execute = || {
                    let (input, restore) = super::reactive_input(
                        Some(state),
                        false,
                        |from, to| trace.borrow_mut().push(Barrier(from, to)),
                        || {
                            trace.borrow_mut().push(Lookup);
                            found.then_some(7)
                        },
                    );
                    if !found {
                        assert_eq!(input, None);
                        assert!(restore.is_none());
                        return;
                    }
                    assert_eq!(input, Some(7));
                    trace.borrow_mut().push(Rr);
                    if !rr_ok {
                        if !sr_ready {
                            return; // failure to create the fallback feature
                        }
                        trace.borrow_mut().push(Sr);
                    }
                    drop(restore);
                };
                execute();
                let mut expected = vec![Barrier(before, 0x40), Lookup];
                if found { expected.push(Rr); }
                if sr_ready { expected.push(Sr); }
                expected.push(Barrier(0x40, before));
                assert_eq!(trace.into_inner(), expected);
            }
        }
    }

    #[test]
    fn aligned_dlss_sizes_and_ngx_modes_do_not_depend_on_capacity() {
        for (scale, expected, mode) in [
            (1.0, (1920, 1080), 5), (0.77, (1472, 832), 2), (QUALITY, (1280, 720), 2),
            (0.58, (1120, 624), 1), (0.5, (960, 544), 0), (1.0 / 3.0, (640, 368), 3),
        ] {
            let (w, h) = scaled_size(1920, 1080, scale, DLSS);
            assert_eq!((w, h), expected);
            for console in [Console::SeriesS, Console::SeriesX] {
                let request = feature_request(console, Some((1920, 1080)), [1920, 1088], [w as u32, h as u32], [1920, 1080], true);
                assert_eq!(request.quality, mode);
                assert_eq!(request.render, [1920, 1080]);
            }
        }
    }

    #[test]
    fn scaled_reflection_buffers_have_no_partial_tiles() {
        assert_eq!(scaled_size(3440, 1440, 0.58, DLSS), (2000, 832));
        assert_eq!(scaled_size(2560, 1440, 0.58, DLSS), (1488, 832));
        assert_eq!(scaled_size(3440, 1440, 0.6003, DLSS), (2064, 864));
        for (width, height) in [(1920, 1080), (2560, 1440), (3440, 1440), (3840, 2160)] {
            for scale in [0.77, QUALITY, 0.58, 0.5, 1.0 / 3.0] {
                let (w, h) = scaled_size(width, height, scale, DLSS);
                assert_eq!((w % 16, h % 16), (0, 0));
                assert!(w <= width && h <= height);
            }
            assert_eq!(scaled_size(width, height, 1.0, DLSS), (width, height));
        }
    }

    #[test]
    fn overlay_reads_one_complete_dispatch() {
        let sizes = [1707, 960, 2560, 1440];
        assert_eq!(super::unpack_sizes(super::pack_sizes(sizes)), sizes);
        assert_eq!(super::pack_sizes([1920, 0, 1920, 1080]), 0);
        assert_eq!(super::pack_sizes([65536, 720, 1920, 1080]), 0);
    }

    #[test]
    fn series_s_native_requires_checked_pools_dlss_and_an_exact_supported_output() {
        let s = Console::SeriesS;
        for (w, h) in [(1280, 720), (1280, 800), (1664, 936), (1680, 1050), (1920, 1080), (1920, 1200), (2560, 1440)] {
            assert_eq!(resolved_scale(1.0, s, DLSS, Some((w, h))), 1.0);
            assert_eq!(scaled_size(w as i32, h as i32, 1.0, DLSS), (w as i32, h as i32));
        }
        for output in [None, Some((0, 0)), Some((2560, 1600)), Some((3840, 2160))] {
            assert!(!native_allowed(s, DLSS, output));
            assert_eq!(resolved_scale(1.0, s, DLSS, output), QUALITY);
        }
        let ok = Some((1280, 720));
        assert_eq!(resolved_scale(1.0, s, OWN, ok), QUALITY);
        for scale in [0.98, 0.99] {
            assert_eq!(resolved_scale(scale, s, DLSS, ok), QUALITY);
        }
        for scale in [0.77, QUALITY, 0.58, 0.5, 1.0 / 3.0] {
            assert_eq!(resolved_scale(scale, s, DLSS, None), scale);
        }
        assert_eq!(resolved_scale(1.0, Console::SeriesX, DLSS, None), 1.0);
    }

    #[test]
    fn series_s_ngx_does_not_infer_dlaa_from_capacity_or_width_alone() {
        let output = [1280, 720];
        for render in [[1280, 704], [1264, 720], [848, 480]] {
            let request = feature_request(Console::SeriesS, Some((1280, 720)), output, render, output, false);
            assert_eq!(request.quality, 2);
        }
        for budget in [None, Some((1280, 800))] {
            let request = feature_request(Console::SeriesS, budget, output, output, output, false);
            assert_eq!(request.quality, 2);
        }
    }

    #[test]
    fn early_mip_scale_tracks_only_dlss_then_uses_the_aligned_width() {
        let selected = |backend: u32| (u64::from(backend) << super::UPSCALER_SHIFT) | u64::from(QUALITY.to_bits());
        assert_eq!(super::dlss_mip_scale(selected(DLSS), None), Some(QUALITY));
        let measured = 848.0 / 1280.0;
        assert_eq!(super::dlss_mip_scale(selected(DLSS), Some(measured)), Some(measured));
        for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(super::dlss_mip_scale(selected(DLSS), Some(invalid)), None);
        }
        assert_eq!(super::dlss_mip_scale(selected(OWN), None), None);
        assert_eq!(super::dlss_mip_scale(selected(OWN), Some(measured)), None);
    }

    #[test]
    fn rr_refused_requires_the_exact_request_and_an_empty_slot() {
        use super::{FeatureRequest, FeatureSlot, rr_refused};
        use std::sync::{Arc, Mutex};

        let slot = Mutex::new(FeatureSlot::<()>::default());
        let request = FeatureRequest {
            render: [1280, 720],
            output: [1920, 1080],
            quality: 2,
            auto_exposure: false,
            packed: None,
        };
        assert!(!rr_refused(&slot, request, true));
        slot.lock().unwrap().refused = Some(request);
        assert!(!rr_refused(&slot, request, false));
        for packed in [true, false] {
            slot.lock().unwrap().refused = Some(FeatureRequest {
                packed: Some(packed),
                ..request
            });
            assert!(rr_refused(&slot, request, packed));
            assert!(!rr_refused(&slot, request, !packed));
            for changed in [
                FeatureRequest {
                    render: [1600, 900],
                    ..request
                },
                FeatureRequest {
                    output: [2560, 1440],
                    ..request
                },
                FeatureRequest {
                    quality: 1,
                    ..request
                },
                FeatureRequest {
                    auto_exposure: true,
                    ..request
                },
            ] {
                assert!(!rr_refused(&slot, changed, packed));
            }
            let busy = slot.lock().unwrap();
            assert!(!rr_refused(&slot, request, packed));
            drop(busy);
            assert!(rr_refused(&slot, request, packed));
        }
        slot.lock().unwrap().feature = Some(Arc::new(()));
        assert!(!rr_refused(&slot, request, false));
    }



/// vodka #3544 (ryaav's patch from the upstream thread): on large budgets
/// the resident SR fallback stays until the limit, never released on a
/// 1 GiB headroom dip and recreated (the 235-475 ms hitches).
#[test]
fn sr_on_large_budgets_stays_resident_until_the_limit() {
    use super::keep_sr_room;
    let gib = 1u64 << 30;
    let budget = 14 * gib;
    assert!(keep_sr_room(budget, budget - gib / 2));
    assert!(keep_sr_room(12 * gib, 12 * gib - 1));
    assert!(!keep_sr_room(budget, budget));
    assert!(!keep_sr_room(budget, budget + 1));
    assert!(!keep_sr_room(12 * gib - 1, 12 * gib - 2));
    // The old rule stays for the smaller budgets.
    assert!(keep_sr_room(10 * gib, 10 * gib - gib));
    assert!(!keep_sr_room(10 * gib, 10 * gib - gib / 2));
    assert!(!keep_sr_room(9 * gib, 0));
}

    #[test]
    fn sr_on_8gb_requires_three_seconds_of_consecutive_rr_before_release() {
        use super::{Arc, FeatureSlot, SrBackoff, keep_sr_room, release_idle};
        use std::sync::Mutex;
        use std::time::{Duration, Instant};
        let in_flight = Arc::new(());
        let slot: Mutex<FeatureSlot<()>> =
            Mutex::new(FeatureSlot { feature: Some(in_flight.clone()), ..Default::default() });
        let backoff = Mutex::new(SrBackoff::Armed);
        let start = Instant::now();
        let rr = |dispatch, ms| {
            release_idle(&slot, |idle| {
                idle.after_rr(dispatch, None, start + Duration::from_millis(ms), &backoff, || {
                    keep_sr_room(7 << 30, 5 << 30)
                })
            })
        };
        assert!(!rr(1, 0));
        assert!(!rr(2, 3000)); // A pause alone is not enough.
        // Missing dispatches represent SR fallbacks or skipped evaluations.
        assert!(!rr(4, 4000));
        assert!(!rr(5, 4022));
        assert!(!rr(6, 4044));
        assert!(!rr(7, 4066));
        assert!(!rr(8, 6999));
        assert_eq!(Arc::strong_count(&in_flight), 2);
        assert!(rr(9, 7000));
        assert_eq!(Arc::strong_count(&in_flight), 1);
        assert!(!rr(10, 7016));
    }

    #[test]
    fn sr_on_12gb_stays_until_headroom_changes() {
        use super::{FeatureSlot, SrBackoff, SrIdle, keep_sr_room, prewarm_room, release_idle};
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};
        let gb = 1u64 << 30;
        let (budget, used) = (101 * gb / 10, 88 * gb / 10);
        assert!(keep_sr_room(budget, used));
        assert!(!prewarm_room(budget, used));
        assert!(keep_sr_room(10 * gb, 9 * gb));
        assert!(!keep_sr_room(10 * gb - 1, 0));
        assert!(!keep_sr_room(budget, budget + 1));
        let in_flight = Arc::new(());
        let slot: Mutex<FeatureSlot<()>> =
            Mutex::new(FeatureSlot { feature: Some(in_flight), ..Default::default() });
        let backoff = Mutex::new(SrBackoff::Armed);
        let start = Instant::now();
        let mut queries = 0;
        for dispatch in 0..=80u64 {
            let now = start + Duration::from_millis(dispatch * 100);
            let released = release_idle(&slot, |idle| {
                idle.after_rr(dispatch, None, now, &backoff, || {
                    queries += 1;
                    keep_sr_room(budget, used)
                })
            });
            assert!(!released, "a roomy GPU never releases");
        }
        // The first check lands at the 3 s mark (dispatch 30), the grace
        // resets, and the second at dispatch ~61: two checks in 8 s, not
        // one per frame.
        assert!((1..=3).contains(&queries), "the room is rechecked once per grace interval, saw {queries}");
        // A session whose backoff was disabled (SR re-needed soon after a
        // release) never asks the room again — set up as upstream's own
        // `sr_explicit_overrides` path sets it, which the ported phase had
        // dropped while keeping the expectation.
        *backoff.lock().unwrap_or_else(|e| e.into_inner()) = SrBackoff::Disabled;
        let mut idle = SrIdle::default();
        let mut room_queries = 0;
        let disabled = Mutex::new(SrBackoff::Disabled);
        for dispatch in 0..=30u64 {
            let now = start + Duration::from_millis(dispatch * 100);
            idle.after_rr(dispatch, None, now, &disabled, || {
                room_queries += 1;
                false
            });
        }
        assert_eq!(room_queries, 0, "a Disabled backoff never asks the room");
    }

    #[test]
    fn late_rr_creation_only_prepares_a_vacant_non_refused_sr_request() {
        let output = [1920, 1080];
        let sr = feature_request(Console::SeriesX, None, output, [1280, 720], output, true);
        for packed in [true, false] {
            let rr = super::FeatureRequest { packed: Some(packed), ..sr };
            assert!(super::standby_request(rr, false, None) == Some(sr));
            assert!(super::standby_request(rr, true, None).is_none());
            assert!(super::standby_request(rr, false, Some(sr)).is_none());
            let other = super::FeatureRequest { quality: 0, ..sr };
            let refused = Some(other);
            assert!(super::standby_request(rr, false, refused) == Some(sr));
            let mut slot = super::FeatureSlot { feature: None, refused, ..Default::default() };
            slot.install_standby(&None);
            assert!(slot.feature.is_none() && slot.refused == refused);
            slot.install_standby(&Some(std::sync::Arc::new(sr)));
            assert!(slot.feature.as_deref() == Some(&sr));
            assert!(super::standby_request(other, false, slot.refused).is_none());
        }
    }

    #[test]
    fn sr_prewarm_respects_budget_and_available_room() {
        assert!(!super::prewarm_room(8 << 30, 1 << 30));
        assert!(!super::prewarm_room(11 << 30, 10 << 30));
        assert!(!super::prewarm_room(11 << 30, 12 << 30));
        assert!(super::prewarm_room(11 << 30, 9 << 30));
    }

    #[test]
    fn sanitize_pre_exposure_guards_non_finite_and_non_positive() {
        assert_eq!(sanitize_pre_exposure(0.0), 1.0);
        assert_eq!(sanitize_pre_exposure(-0.0), 1.0);
        assert_eq!(sanitize_pre_exposure(-2.5), 1.0);
        assert_eq!(sanitize_pre_exposure(f32::NAN), 1.0);
        assert_eq!(sanitize_pre_exposure(f32::INFINITY), 1.0);
        assert_eq!(sanitize_pre_exposure(f32::NEG_INFINITY), 1.0);
        assert_eq!(sanitize_pre_exposure(f32::MIN_POSITIVE), f32::MIN_POSITIVE);
        assert_eq!(sanitize_pre_exposure(0.25), 0.25);
        assert_eq!(sanitize_pre_exposure(4.0), 4.0);
    }

    /// Each mode's render width on the title's grid, at the common output
    /// widths, gives that mode's perf-quality value.
    #[test]
    fn perf_quality_by_mode_on_the_grid() {
        let modes = [(1.0, 5), (0.77, 2), (2.0 / 3.0, 2), (0.58, 1), (0.5, 0), (1.0 / 3.0, 3)];
        for output in [1280, 1920, 2560, 3440, 3840] {
            for (scale, expected) in modes {
                let lines = (f64::from(output) * scale / 16.0 + 0.5).floor() as i32;
                let width = lines.min(output / 16).max(1) * 16;
                assert_eq!(perf_quality(width as f32 / output as f32), expected, "{output} at {scale}");
            }
        }
    }
}
