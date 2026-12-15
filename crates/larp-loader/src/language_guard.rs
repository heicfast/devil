//! The retail b99f876b language selector's null lookup (vodka #3042).
//!
//! The selector asks its audio-language lookup for the row of the chosen
//! language. On machines where the lookup's source returns null the title
//! faults reading the row: `mov al,[rax+0xe]` with `rax` 0, a read of
//! address `0xe` at `title+0x56edab`, on the thread walking the list
//! (`+0x56edae` is a shared tail for the sibling getters, so a byte patch
//! there breaks the other callers). The guard resumes the faulting thread
//! as if the row were empty: `al` 0 at the instruction's end
//! (`movzx eax,al` at `title+0x56edae`), which the selector takes as
//! "row absent", and the selector goes on.
//!
//! Vodka #3042's tested workaround, ported onto the parachute guard's
//! shape (vodka #4606 family): hash-gated, byte-verified read-only,
//! `LARP_LANGUAGE_GUARD=0` opts out, and the count of caught faults is
//! logged once per first catch and at a hundred. It is a workaround, not
//! a root-cause fix: why the lookup returns null is not known.

use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
use windows_sys::Win32::System::Diagnostics::Debug::{
    CONTEXT, EXCEPTION_RECORD, ReadProcessMemory,
};

use windows_sys::Win32::System::Threading::GetCurrentProcess;

const TITLE_HASH: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
/// `mov al,[rax+0xe]` — the faulting instruction.
const FAULT_RVA: usize = 0x56edab;
/// `movzx eax,al` — the instruction the guard resumes at.
const RESUME_RVA: usize = 0x56edae;
/// `8a 40 0e 0f b6 c0`: `mov al,[rax+0xe]`, then `movzx eax,al`.
const SITE_CODE: [u8; 6] = [0x8a, 0x40, 0x0e, 0x0f, 0xb6, 0xc0];
/// A read of exactly this address is the guarded fault (`rax` 0, `+0xe`).
const NULL_READ: usize = 0xe;

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);
static CAUGHT: AtomicUsize = AtomicUsize::new(0);

/// Enables the language-selector guard for one mapped retail image. Call
/// before running title code, with the original title hash and mapped
/// base. `false`, arming nothing, for any other image or a mismatched site.
pub fn enable_language_guard(hash: &str, base: usize) -> bool {
    // The site is read-only checked: nothing of the title is written.
    let enabled = hash == TITLE_HASH && matches_image(base);
    TITLE_BASE.store(if enabled { base } else { 0 }, Ordering::Relaxed);
    enabled
}

fn matches_image(base: usize) -> bool {
    base != 0 && base.checked_add(FAULT_RVA).and_then(read) == Some(SITE_CODE)
}

fn read<const N: usize>(address: usize) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    let mut copied = 0;
    // SAFETY: the OS checks the source range. The destination is a live N-byte array.
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            address as *const _,
            bytes.as_mut_ptr().cast(),
            N,
            &mut copied,
        )
    };
    (ok != 0 && copied == N).then_some(bytes)
}

/// Whether the vectored handler should treat `fault` on `ctx` as the
/// selector's null lookup, and resume past it (`crate::crash::handler`
/// routes here before its own reporting).
pub(crate) fn recover(fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let base = TITLE_BASE.load(Ordering::Relaxed);
    if base == 0 {
        return false;
    }
    let Some(resume) = base.checked_add(RESUME_RVA) else {
        return false;
    };
    if fault.ExceptionCode != EXCEPTION_ACCESS_VIOLATION
        || fault.ExceptionFlags != 0
        || fault.NumberParameters != 2
        // A read (`0`), of exactly the null row's `+0xe`.
        || fault.ExceptionInformation[..2] != [0, NULL_READ]
        || ctx.Rip as usize != fault.ExceptionAddress as usize
        || base.checked_add(FAULT_RVA) != Some(ctx.Rip as usize)
        || ctx.Rax != 0
        || !matches_image(base)
    {
        return false;
    }
    // `al` 0: the empty-row answer. `movzx eax,al` widens it at the resume.
    // SAFETY: the OS writes `al` through the context it will restore.
    ctx.Rax = 0;
    ctx.Rip = resume as u64;
    let seen = CAUGHT.fetch_add(1, Ordering::Relaxed) + 1;
    if seen == 1 {
        tracing::info!("language guard: caught the selector's null row lookup");
    } else if seen == 100 {
        tracing::info!(seen, "language guard: caught again; the selector is looping");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION as AV;

    fn fault_at(code: i32, rip: usize, read_of: usize) -> EXCEPTION_RECORD {
        let mut record = EXCEPTION_RECORD {
            ExceptionCode: code,
            ExceptionFlags: 0,
            ExceptionRecord: std::ptr::null_mut(),
            ExceptionAddress: rip as *mut _,
            NumberParameters: 2,
            ..unsafe { std::mem::zeroed() }
        };
        record.ExceptionInformation[0] = 0;
        record.ExceptionInformation[1] = read_of;
        record
    }

    #[test]
    fn only_the_hash_and_the_verified_site_arm_the_guard() {
        assert!(!enable_language_guard("other image", 0x1000));
        assert!(!enable_language_guard(TITLE_HASH, 0));
        assert!(!enable_language_guard(TITLE_HASH, usize::MAX));
        // The one image that passes has the site bytes at the fault's rva;
        // nothing else can be verified without a mapped image.
        assert_eq!(TITLE_BASE.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn an_unarmed_guard_recovers_nothing() {
        let mut ctx = CONTEXT {
            Rip: 0x56edab,
            Rax: 0,
            ..unsafe { std::mem::zeroed() }
        };
        let fault = fault_at(AV, 0x56edab, NULL_READ);
        assert!(!recover(&fault, &mut ctx));
    }
}
