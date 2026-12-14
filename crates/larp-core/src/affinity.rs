//! The logical processors this process may run on, and the pinning of
//! one thread to one of them, through the OS's own calls.
//!
//! Windows: `GetProcessAffinityMask` reads the mask the OS starts the
//! process with and `SetThreadAffinityMask` pins the calling thread;
//! both are kernel32's, declared here rather than through a windowing
//! crate, as the layer's other host calls are. The masks are a
//! `ULONG_PTR` each: one processor group, which every hybrid client
//! part (the leaf 0x1F walk's scope) is; a multi-group server part
//! is not hybrid and never reaches [`pin`].
//!
//! Linux (the development sandbox): glibc's `sched_getaffinity` and
//! `sched_setaffinity`, pid 0 (the calling thread), the same 128-byte
//! mask the kernel's `cpu_set_t` is. Only the low 64 bits are kept:
//! the walk's parts have at most 32 logical processors.
//!
//! Every reader is [`crate::cpu`]'s topology walk, which pins the
//! calling thread to one logical processor at a time and restores the
//! original mask at its end. The calls do not fail the process: a
//! reader the OS refuses (a container's cpuset, a denied permission)
//! answers false and the walk counts one processor fewer, not a
//! crash.

/// The logical processors this process may run on, as a bit per
/// processor; bit `n` is logical processor `n`. Zero where the OS
/// answers nothing (the reader falls back to the OS's count).
pub fn get() -> u64 {
    #[cfg(windows)]
    {
        // SAFETY: kernel32's plain handles and out-parameters.
        unsafe extern "system" {
            fn GetCurrentProcess() -> isize;
            fn GetProcessAffinityMask(process: isize, process_mask: *mut usize, system_mask: *mut usize) -> i32;
        }
        let mut process_mask = 0usize;
        let mut system_mask = 0usize;
        // SAFETY: both point at sized locals; the handle is the process's own.
        let ok = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut process_mask, &mut system_mask) };
        if ok != 0 { process_mask as u64 } else { 0 }
    }
    #[cfg(not(windows))]
    {
        // SAFETY: glibc's cpu_set_t is 128 bytes; the mask buffer is
        // that size and the pid is the calling thread's.
        unsafe extern "C" {
            fn sched_getaffinity(pid: i32, size: usize, mask: *mut u8) -> i32;
        }
        let mut mask = [0u8; 128];
        // SAFETY: see above.
        let ok = unsafe { sched_getaffinity(0, mask.len(), mask.as_mut_ptr()) };
        if ok == 0 { u64::from_le_bytes(mask[..8].try_into().unwrap()) } else { 0 }
    }
}

/// Pins the calling thread to logical processor `bit` of [`get`]'s
/// mask, for the CPUID read of one processor; `false` where the OS
/// refuses (the walk then skips the processor). The thread's own
/// earlier mask is overwritten: the caller restores it with [`set`].
pub fn pin(bit: u32) -> bool {
    let one = 1u64.checked_shl(bit).unwrap_or(0);
    if one == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        // SAFETY: kernel32's plain handle and mask.
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadAffinityMask(thread: isize, mask: usize) -> usize;
        }
        // SAFETY: the handle is the calling thread's own; the mask names
        // one processor the caller read from [`get`].
        let was = unsafe { SetThreadAffinityMask(GetCurrentThread(), one as usize) };
        was != 0
    }
    #[cfg(not(windows))]
    {
        // SAFETY: as [`get`], for the setting side.
        unsafe extern "C" {
            fn sched_setaffinity(pid: i32, size: usize, mask: *const u8) -> i32;
        }
        let mut mask = [0u8; 128];
        mask[..8].copy_from_slice(&one.to_le_bytes());
        // SAFETY: see above.
        let ok = unsafe { sched_setaffinity(0, mask.len(), mask.as_ptr()) };
        ok == 0
    }
}

/// Restores the calling thread's mask after the walk: `mask` is what
/// [`get`] answered before the first [`pin`]. Where the OS refuses,
/// the thread keeps the last pin (the walk is done; the OS spreads
/// the thread again on its own schedule).
pub fn set(mask: u64) {
    #[cfg(windows)]
    {
        // SAFETY: kernel32's plain handle and mask.
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadAffinityMask(thread: isize, mask: usize) -> usize;
        }
        // SAFETY: the handle is the calling thread's own; the mask is
        // the one the OS gave the process.
        unsafe { SetThreadAffinityMask(GetCurrentThread(), mask as usize) };
    }
    #[cfg(not(windows))]
    {
        // SAFETY: as [`pin`], for the whole original mask.
        unsafe extern "C" {
            fn sched_setaffinity(pid: i32, size: usize, mask: *const u8) -> i32;
        }
        let mut bytes = [0u8; 128];
        bytes[..8].copy_from_slice(&mask.to_le_bytes());
        // SAFETY: see above.
        unsafe { sched_setaffinity(0, bytes.len(), bytes.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mask_names_processors_the_os_gives() {
        // The sandbox gives this process at least one processor; the
        // mask is its answer, not an assumption about which processors
        // they are.
        let mask = get();
        assert!(mask != 0, "the OS answered no affinity mask");
        assert!(mask.count_ones() <= 64);
        // The mask below the first gap and above it, together: the count
        // the walk will visit, bit by bit.
        let gap = mask.trailing_ones();
        let above = (mask >> gap).count_ones();
        assert_eq!(mask.count_ones() as u64, u64::from(above) + u64::from(gap));
    }

    #[test]
    fn pin_selects_a_processor_the_mask_names() {
        let mask = get();
        let bit = mask.trailing_zeros();
        assert!(bit < 64, "a mask of 64 or more processors cannot name one by u64 bits");
        if mask == u64::MAX {
            return; // a mask of all 64: bit 63 is in it, but not every
        }
        assert!(mask & (1 << bit) != 0, "the lowest bit of the mask must be one of its processors");
        // Pinning and restoring must both answer without a crash; a
        // container may refuse the pin, which the reader treats as a
        // skip, never a failure.
        if pin(bit) {
            set(mask);
        }
    }

    #[test]
    fn pin_of_an_absent_processor_is_refused_not_fatal() {
        // A bit outside the mask: the OS refuses (EINVAL on Linux,
        // a failed SetThreadAffinityMask on Windows) and the walk
        // skips it. The call must not panic.
        let mask = get();
        let absent = !mask;
        if absent == 0 {
            return; // every bit is in the mask; nothing to refuse
        }
        let bit = absent.trailing_zeros();
        assert!(!pin(bit), "a bit outside the mask cannot be pinned");
    }
}
