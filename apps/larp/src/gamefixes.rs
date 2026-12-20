//! Small fixes to the title's own code, for stops a console never reaches, build 1.0.2.1: each is
//! a few bytes of the retail build, compared before anything is written and placed before the
//! title runs. Ported from Vilocity 85e8db98 and 129841fa (GPL-3.0-or-later); every site there
//! was read in the disassembly of this build (b99f876b).
//!
//! - **A full element pool** (title+0xC32580 takes an element): with no free element, or no
//!   storage, it ran `int3` at +0xC32642 (0x80000003). It now leaves by its own way out for
//!   "nothing", 0, which every caller tests for.
//! - **A child object that is gone**: a composite object calls each of its children through the
//!   child's function table. A child whose memory was cleared has none (freed memory keeps its
//!   contents on the console), and the call read 0x28 (0xC0000005 at +0xDAB0F1). Such a child is
//!   skipped, in both loops.
//! - **The batch contexts of the frame's jobs**: the title makes a fixed number at boot and runs
//!   `int3` at +0x8F67E7 when a batch finds none free, as it can with few processors. Four times
//!   as many are made (4,096 at most).
//! - **A person's object with no model info** (title+0x625430): the model info of the second
//!   object it is given is looked up by the object's model id (+0x9C) and read without a check,
//!   where the first object's is checked; an id with none faulted reading +0x15 (title+0x62569D),
//!   about ten minutes into busy play. That one call now gives an empty model info when there is
//!   none: no flag set, so the code goes on its own way for neither flag.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// Code changed in place: its offset in the image, its bytes and what replaces them.
struct Patch {
    what: &'static str,
    rva: usize,
    old: &'static [u8],
    new: &'static [u8],
}

/// `xor edi, edi; jmp <the epilogue, which returns rdi>`, then the stop both checks of the pool
/// jump to: it becomes a jump back to the first instruction. Nothing else enters the two bytes
/// after it.
const FULL_POOL: Patch = Patch {
    what: "a full element pool gives nothing",
    rva: 0xC3_263B,
    old: &[0x31, 0xFF, 0xE9, 0xA6, 0, 0, 0, 0xCC, 0x31, 0xFF],
    new: &[0x31, 0xFF, 0xE9, 0xA6, 0, 0, 0, 0xEB, 0xF7, 0xCC],
};

/// `mov rax, [r15]; call [rax+0x28]`: the state handed to each child. The stand-in does the same,
/// or for a child with no table returns 0x2C further on, at the loop's test (+0xDAB11F).
const CHILD_STATE: Patch = Patch {
    what: "a child object that is gone is not called",
    rva: 0xDA_B0EE,
    old: &[0x49, 0x8B, 0x07, 0xFF, 0x50, 0x28],
    // mov rax, [r15]; test rax, rax; jz +3; jmp [rax+0x28]; add qword [rsp], 0x2C; ret
    new: &[
        0x49, 0x8B, 0x07, 0x48, 0x85, 0xC0, 0x74, 0x03, 0xFF, 0x60, 0x28, 0x48, 0x83, 0x04, 0x24,
        0x2C, 0xC3,
    ],
};
/// `mov edx, 0x1D458290`: the first of three questions asked of each child. The stand-in does the
/// same, or for a child with no table returns 0x3A further on, at the next child (+0xDAB196).
const CHILD_ASKED: Patch = Patch {
    what: "a child object that is gone is not asked",
    rva: 0xDA_B157,
    old: &[0xBA, 0x90, 0x82, 0x45, 0x1D],
    // cmp qword [rdi], 0; je +6; mov edx, 0x1D458290; ret; add qword [rsp], 0x3A; ret
    new: &[
        0x48, 0x83, 0x3F, 0, 0x74, 0x06, 0xBA, 0x90, 0x82, 0x45, 0x1D, 0xC3, 0x48, 0x83, 0x04,
        0x24, 0x3A, 0xC3,
    ],
};
/// Their `new` is a stand-in put elsewhere and called ([`larp_loader::call_stub`]).
const STUBS: [Patch; 2] = [CHILD_STATE, CHILD_ASKED];

/// The one call, by the maker of the batch contexts, of the title's lookup of a pool's size.
const CONTEXTS_ASKED: usize = 0x5AD_A160;
const CONTEXTS_ASKED_OLD: [u8; 5] = [0xE8, 0xDB, 0x4D, 0x5F, 0xFF];
const POOL_SIZE: usize = 0x50C_EF40;
/// 38.5 KB each, made once: 4,096 are 150 MB, and far below the title's 17-bit index.
const MOST_CONTEXTS: u32 = 4096;

/// The title's pool-size lookup, as it is.
static LOOKUP: AtomicUsize = AtomicUsize::new(0);

/// The call of the model-info lookup for a person's second object, the only place its answer
/// goes unchecked.
const MODEL_INFO_CALL: usize = 0x62_5698;
const MODEL_INFO_CALL_OLD: [u8; 5] = [0xE8, 0xE3, 0x0B, 0x8D, 0x04];
/// The lookup `(model id) -> model info, or 0`.
const MODEL_INFO_LOOKUP: usize = 0x4EF_6280;
/// The title's model-info lookup, as it is.
static MODEL_INFO: AtomicUsize = AtomicUsize::new(0);
/// What that call gives for an id with no model info. The code after it reads two bytes, +0x15
/// and +0xA1, for one flag each: none is set, and it keeps nothing of it.
static NO_MODEL_INFO: [u8; 0xA2] = [0; 0xA2];
/// How often an id had none (said in the log at 1, 2, 4, 8, ...).
static NO_MODEL_INFO_GIVEN: AtomicU32 = AtomicU32::new(0);

/// In place of that one call of the model-info lookup.
extern "system" fn model_info_or_none(id: u32) -> usize {
    // SAFETY: the title's lookup (`install`), with the call's own argument.
    let lookup: extern "system" fn(u32) -> usize =
        unsafe { std::mem::transmute(MODEL_INFO.load(Ordering::Acquire)) };
    let found = lookup(id);
    if found != 0 {
        return found;
    }
    let times = NO_MODEL_INFO_GIVEN
        .fetch_add(1, Ordering::Relaxed)
        .saturating_add(1);
    if times.is_power_of_two() {
        tracing::warn!(
            id,
            times,
            "game fixes: a person's object with no model info, read as one with no flags"
        );
    }
    NO_MODEL_INFO.as_ptr() as usize
}

fn more_contexts(own: u32) -> u32 {
    own.saturating_mul(4).min(MOST_CONTEXTS).max(own)
}

/// In place of that one call of the lookup `(table, buckets, pool, default) -> count`.
extern "system" fn contexts_asked(table: usize, buckets: u32, pool: u32, default: u32) -> u32 {
    // SAFETY: the title's lookup (`install`), with the call's own arguments.
    let lookup: extern "system" fn(usize, u32, u32, u32) -> u32 =
        unsafe { std::mem::transmute(LOOKUP.load(Ordering::Acquire)) };
    let own = lookup(table, buckets, pool, default);
    let made = more_contexts(own);
    tracing::info!(own, made, "game fixes: batch contexts for the frame's jobs");
    made
}

/// Places them in the image at `base`, if it is build 1.0.2.1. Call before the title runs.
pub fn install(blake3_hex: &str, base: usize) {
    if blake3_hex != BUILD {
        tracing::warn!("game fixes: none for this build");
        return;
    }
    let said = |what: &str, rva: usize, placed: Result<(), larp_loader::DetourError>| match placed {
        Ok(()) => tracing::info!("game fixes: {what} (title+{rva:#x})"),
        Err(e) => tracing::warn!("game fixes: {what}: not placed at title+{rva:#x}: {e}"),
    };
    // SAFETY: the bytes are this build's (its hash), mapped at `base`, and compared before they
    // are written; no title code runs yet.
    said(FULL_POOL.what, FULL_POOL.rva, unsafe {
        larp_loader::patch(base + FULL_POOL.rva, FULL_POOL.old, FULL_POOL.new)
    });
    for p in STUBS {
        // SAFETY: as above; no branch enters either site but at its first instruction, and each
        // stand-in leaves the registers the code after it reads.
        said(p.what, p.rva, unsafe {
            larp_loader::call_stub(base + p.rva, p.old, p.new)
        });
    }
    LOOKUP.store(base + POOL_SIZE, Ordering::Release);
    // SAFETY: as above; `contexts_asked` has the lookup's signature.
    said("more batch contexts", CONTEXTS_ASKED, unsafe {
        larp_loader::call_site(
            base + CONTEXTS_ASKED,
            &CONTEXTS_ASKED_OLD,
            contexts_asked as *const () as usize,
        )
    });
    MODEL_INFO.store(base + MODEL_INFO_LOOKUP, Ordering::Release);
    // SAFETY: as above; `model_info_or_none` has the lookup's signature, and keeps the registers
    // the code after the call reads (rbx, rbp, rsi, rdi and r14 are callee-saved).
    said(
        "a person's object with no model info is read as one with no flags",
        MODEL_INFO_CALL,
        unsafe {
            larp_loader::call_site(
                base + MODEL_INFO_CALL,
                &MODEL_INFO_CALL_OLD,
                model_info_or_none as *const () as usize,
            )
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(
            address: *const std::ffi::c_void,
            size: usize,
            kind: u32,
            protect: u32,
        ) -> *mut std::ffi::c_void;
    }
    const MEM_COMMIT: u32 = 0x1000;
    const MEM_RESERVE: u32 = 0x2000;
    const PAGE_EXECUTE_READWRITE: u32 = 0x40;

    /// `code` in a page that can run, kept for the test process's life (its stand-ins lie near it).
    fn page(code: &[u8]) -> usize {
        // SAFETY: a new page, larger than the code.
        unsafe {
            let page = VirtualAlloc(
                std::ptr::null(),
                0x1000,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            )
            .cast::<u8>();
            assert!(!page.is_null() && code.len() <= 0x1000);
            page.copy_from_nonoverlapping(code.as_ptr(), code.len());
            page as usize
        }
    }

    /// A take shaped as the title's: an empty list (`0x1FFFE`) jumps to the stop, anything else
    /// makes 7.
    fn take(full: &Patch) -> (usize, usize) {
        let mut code = vec![
            0x57, 0x81, 0xF9, 0xFE, 0xFF, 0x01, 0x00, 0x74, 0x00, 0xBF, 7, 0, 0, 0, 0xE9, 0, 0, 0,
            0,
        ];
        let window = code.len();
        code[8] = (window + 7 - 9) as u8;
        let done = window + 7 + 0xA6;
        code[15..19].copy_from_slice(&((done - window) as u32).to_le_bytes());
        code.extend_from_slice(full.old);
        code.resize(done, 0xCC);
        code.extend_from_slice(&[0x48, 0x89, 0xF8, 0x5F, 0xC3]); // mov rax, rdi; pop rdi; ret
        (page(&code), window)
    }

    #[test]
    fn a_full_pool_gives_nothing_and_others_are_as_before() {
        let (at, window) = take(&FULL_POOL);
        // SAFETY: the page above, which nothing runs yet; then code with this signature.
        let run: extern "system" fn(u32) -> usize = unsafe {
            larp_loader::patch(at + window, FULL_POOL.old, FULL_POOL.new).unwrap();
            std::mem::transmute(at)
        };
        assert_eq!(run(3), 7);
        assert_eq!(run(0x1_FFFE), 0);
    }

    static CALLED: AtomicU32 = AtomicU32::new(0);

    /// A child's function, at 0x28 and 0x90 of its table: keeps its second argument.
    extern "system" fn child_called(_: usize, asked: u32) -> u8 {
        CALLED.store(asked, Ordering::Relaxed);
        0
    }

    /// Runs a loop body shaped as the title's around `site` (`head`, the site, `after`, then the
    /// place the stand-in skips to, `skip` bytes past the site) on a child with a table and on one
    /// without. Gives the function's result for each: 1 when `after` ran to its end, 0 when it was
    /// skipped, with what the child was asked.
    fn child(site: &Patch, head: &[u8], after: &[u8], skip: usize, tail: &[u8]) -> [(u32, u32); 2] {
        let mut code = head.to_vec();
        let at = code.len();
        code.extend_from_slice(site.old);
        code.extend_from_slice(after);
        code.resize(at + skip, 0x90);
        code.extend_from_slice(tail);
        let start = page(&code);
        // SAFETY: the page above, which nothing runs yet; then code with this signature.
        let run: extern "system" fn(*mut u64) -> u32 = unsafe {
            larp_loader::call_stub(start + at, site.old, site.new).unwrap();
            std::mem::transmute(start)
        };
        let table = [child_called as *const () as usize as u64; 0x98 / 8];
        [table.as_ptr() as u64, 0].map(|first| {
            let mut object = [0u64; 0x150 / 8];
            object[0] = first;
            CALLED.store(0, Ordering::Relaxed);
            let result = run(object.as_mut_ptr());
            (result, CALLED.load(Ordering::Relaxed))
        })
    }

    #[test]
    fn a_child_that_is_gone_is_skipped_and_others_are_called() {
        // push r15; sub rsp, 0x20; mov r15, rcx; mov edx, 5
        let head = [
            0x41, 0x57, 0x48, 0x83, 0xEC, 0x20, 0x49, 0x89, 0xCF, 0xBA, 5, 0, 0, 0,
        ];
        // mov dword [r15+0x148], 1: the state copied into the child
        let after = [0x41, 0xC7, 0x87, 0x48, 0x01, 0, 0, 1, 0, 0, 0];
        // mov eax, [r15+0x148]; add rsp, 0x20; pop r15; ret
        let tail = [
            0x41, 0x8B, 0x87, 0x48, 0x01, 0, 0, 0x48, 0x83, 0xC4, 0x20, 0x41, 0x5F, 0xC3,
        ];
        assert_eq!(
            child(
                &CHILD_STATE,
                &head,
                &after,
                0xDA_B11F - CHILD_STATE.rva,
                &tail
            ),
            [(1, 5), (0, 0)]
        );

        // push rdi; sub rsp, 0x20; mov rdi, rcx
        let head = [0x57, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCF];
        // mov rax, [rdi]; mov rcx, rdi; call [rax+0x90]; mov dword [rdi+0x148], 1
        let after = [
            0x48, 0x8B, 0x07, 0x48, 0x89, 0xF9, 0xFF, 0x90, 0x90, 0, 0, 0, 0xC7, 0x87, 0x48, 0x01,
            0, 0, 1, 0, 0, 0,
        ];
        // mov eax, [rdi+0x148]; add rsp, 0x20; pop rdi; ret
        let tail = [
            0x8B, 0x87, 0x48, 0x01, 0, 0, 0x48, 0x83, 0xC4, 0x20, 0x5F, 0xC3,
        ];
        assert_eq!(
            child(
                &CHILD_ASKED,
                &head,
                &after,
                0xDA_B196 - CHILD_ASKED.rva,
                &tail
            ),
            [(1, 0x1D45_8290), (0, 0)]
        );
    }

    /// A lookup that knows every id but 0.
    static FOUND: [u8; 0xA2] = [0x20; 0xA2];
    extern "system" fn lookup_all_but_zero(id: u32) -> usize {
        if id == 0 { 0 } else { FOUND.as_ptr() as usize }
    }

    #[test]
    fn an_object_with_no_model_info_reads_as_one_with_no_flags() {
        MODEL_INFO.store(lookup_all_but_zero as *const () as usize, Ordering::Release);
        assert_eq!(model_info_or_none(7), FOUND.as_ptr() as usize);
        let none = model_info_or_none(0);
        assert_eq!(none, NO_MODEL_INFO.as_ptr() as usize);
        // SAFETY: NO_MODEL_INFO, 0xA2 bytes long.
        let flags = unsafe {
            [
                *(none as *const u8).add(0x15),
                *(none as *const u8).add(0xA1),
            ]
        };
        assert_eq!(flags, [0, 0]);
    }

    #[test]
    fn the_hooked_calls_are_the_lookups() {
        for (call, old, to) in [
            (MODEL_INFO_CALL, MODEL_INFO_CALL_OLD, MODEL_INFO_LOOKUP),
            (CONTEXTS_ASKED, CONTEXTS_ASKED_OLD, POOL_SIZE),
        ] {
            let displacement = i32::from_le_bytes(old[1..].try_into().unwrap());
            assert_eq!(old[0], 0xE8);
            assert_eq!((call + 5).wrapping_add_signed(displacement as isize), to);
        }
    }

    #[test]
    fn four_times_the_contexts_never_fewer_and_not_past_the_most() {
        assert_eq!(more_contexts(1), 4);
        assert_eq!(more_contexts(256), 1024);
        assert_eq!(more_contexts(2000), MOST_CONTEXTS);
        assert_eq!(more_contexts(5000), 5000);
        assert_eq!(more_contexts(u32::MAX), u32::MAX);
    }
}
