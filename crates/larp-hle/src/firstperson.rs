//! The title's first-person view, which no control of its reaches
//! (`larp_game::hooks::FirstPerson`): the settings' `first_person`, its
//! row of the menu, or F7.
//!
//! The title's own test for that view is true when its view mode is 2; its
//! camera selector then picks the first-person camera. While the option is
//! on, the mode is kept at 2 from the selector's entry ([`selecting`]),
//! which runs on the title's camera thread; switched off, the value found
//! there is put back. A short black cut, as when the title changes view.
//! The hook: `apps/larp` `hooks.rs` `first_person`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

const FIRST_PERSON: u32 = 2;

static ON: AtomicBool = AtomicBool::new(false);
/// The mode is ours, and what the title's was.
static HELD: AtomicBool = AtomicBool::new(false);
static SAVED: AtomicU32 = AtomicU32::new(0);
/// Where the title's view mode lives, from the last selector run: the
/// restore on switching off cannot wait for a selector that no longer runs
/// (vodka #2782). A `usize` address, `0` before the first run.
static MODE_AT: AtomicUsize = AtomicUsize::new(0);

/// The option's value (`crate::settings`).
pub fn set(on: bool) {
    ON.store(on, Ordering::Release);
    if !on && HELD.swap(false, Ordering::AcqRel) {
        // The option went off between two selector runs: the title's camera
        // selector may not run again to restore the mode itself, so the held
        // value goes back through the field it was taken from. The selector's
        // own restore arm stays (it re-writes the same value, harmless).
        let saved = SAVED.load(Ordering::Acquire);
        let mode_at = MODE_AT.load(Ordering::Acquire);
        if mode_at != 0 {
            // SAFETY: the title's view-mode field, whose address the camera
            // thread left; a u32 store, aligned by the title's layout.
            unsafe { (mode_at as *mut u32).write_unaligned(saved) };
        }
    }
    larp_gpu::framewarp::set_first_person(on);
}

pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

/// At the entry of the title's camera selector: the view mode at `mode`
/// is made first person while the option is on, and the title's own again
/// once it is off.
///
/// # Safety
/// `mode` is the title's view mode, readable and writable, on the thread
/// that selects the camera.
pub unsafe fn selecting(mode: *mut u32) {
    MODE_AT.store(mode as usize, Ordering::Release);
    // SAFETY: the caller's view mode.
    let now = unsafe { mode.read_unaligned() };
    if on() {
        if now != FIRST_PERSON {
            if !HELD.swap(true, Ordering::Relaxed) {
                SAVED.store(now, Ordering::Relaxed);
            }
            // SAFETY: as above.
            unsafe { mode.write_unaligned(FIRST_PERSON) };
        }
    } else if HELD.swap(false, Ordering::Relaxed) {
        // SAFETY: as above.
        unsafe { mode.write_unaligned(SAVED.load(Ordering::Relaxed)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests share the module's globals (HELD, SAVED, MODE_AT) and each
    /// points MODE_AT at its own local: they must not interleave, or one
    /// test's restore writes the other's buffer.
    static TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn switching_off_between_selector_runs_restores_the_title_at_once() {
        let _held = TESTS.lock().unwrap_or_else(|e| e.into_inner());
        // (vodka #2782: the toggle went off after a selector run; the view
        // must leave first person without waiting for another run.)
        let mut mode = 1u32;
        // SAFETY: a u32 of the test's own.
        unsafe { selecting(&mut mode) };
        set(true);
        // SAFETY: as above.
        unsafe { selecting(&mut mode) };
        assert_eq!(mode, FIRST_PERSON);
        set(false);
        assert_eq!(mode, 1, "the held mode is restored at once");
        // And a later selector run keeps the title's mode.
        // SAFETY: as above.
        unsafe { selecting(&mut mode) };
        assert_eq!(mode, 1);
        set(false);
    }

    #[test]
    fn holds_first_person_and_gives_the_titles_mode_back() {
        let _held = TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let mut mode = 1u32;
        // SAFETY: a u32 of the test's own.
        let mut select = || unsafe {
            selecting(&mut mode);
            mode
        };
        assert_eq!(select(), 1);
        set(true);
        assert_eq!(select(), FIRST_PERSON);
        // Held: a second look does not take 2 for the title's mode.
        assert_eq!(select(), FIRST_PERSON);
        set(false);
        assert_eq!(select(), 1);
        assert_eq!(select(), 1);
    }
}
