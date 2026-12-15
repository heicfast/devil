//! Temporary worker placement for native NVIDIA preload on two unequal L3s
//! (larpcity/larp #6307, adapted for this fork's Intel-hybrid CPUs).
//!
//! On an Intel hybrid CPU the same shape applies where two cache domains of
//! unequal size exist (a big L3 domain and a smaller one): during background
//! startup warmup the NVIDIA driver's compiler workers benefit from the
//! larger L3's physical cores first, one logical processor per physical core
//! (SMT siblings left free), spilling onto the smaller domain only when the
//! pool exceeds it. Affinity is restored per compile so already requested
//! work and later jobs keep their original placement.
//! An empty plan leaves all slots to the scheduler.

use std::ptr::null_mut;
use std::sync::OnceLock;
use windows_sys::Win32::System::Threading::{
    GetActiveProcessorGroupCount, GetCurrentProcess, GetCurrentThread, GetProcessAffinityMask,
    GetProcessDefaultCpuSets, GetThreadSelectedCpuSets, SetThreadAffinityMask,
};

struct PreloadCores {
    system: usize,
    large: usize,
    small: usize,
}

static PRELOAD: OnceLock<PreloadCores> = OnceLock::new();

/// Records one logical processor per physical core on the larger-L3 domain
/// first, then the smaller-L3 domain, from title placement
/// (`larp_hle` `placement`). Called once before any workers start. A changed
/// process mask cancels placement.
pub fn set_preload_cores(system: usize, large: usize, small: usize) {
    let _ = PRELOAD.set(PreloadCores { system, large, small });
}

fn take_bits(mut mask: usize, count: usize, out: &mut Vec<usize>) {
    for _ in 0..count {
        if mask == 0 {
            break;
        }
        let cpu = mask & mask.wrapping_neg();
        mask ^= cpu;
        out.push(cpu);
    }
}

fn placement(large: usize, small: usize, workers: usize) -> Vec<usize> {
    if workers == 0 || large == 0 {
        return Vec::new();
    }
    let large_count = large.count_ones() as usize;
    let total = large_count + small.count_ones() as usize;
    if workers > total {
        return Vec::new();
    }
    let mut plan = Vec::with_capacity(workers);
    let from_large = workers.min(large_count);
    take_bits(large, from_large, &mut plan);
    take_bits(small, workers - from_large, &mut plan);
    plan
}

fn unrestricted_process(system_at_start: usize) -> bool {
    let (mut process, mut system, mut sets) = (0, 0, 0);
    // SAFETY: the current-process pseudo handle needs no close. Both masks
    // and the required ID count are writable, the zero-capacity query reads no IDs.
    unsafe {
        let handle = GetCurrentProcess();
        if GetActiveProcessorGroupCount() != 1
            || GetProcessAffinityMask(handle, &mut process, &mut system) == 0
            || process != system
            || system != system_at_start
            || GetProcessDefaultCpuSets(handle, null_mut(), 0, &mut sets) == 0
            || sets != 0
        {
            return false;
        }
    }
    true
}

/// Computes placement once for the startup pool, before spawning any workers.
pub(super) fn plan(workers: usize) -> Vec<usize> {
    let Some(cores) = PRELOAD.get() else { return Vec::new() };
    if !crate::host::host().is_some_and(|h| h.is_discrete_nvidia())
        || !unrestricted_process(cores.system)
    {
        return Vec::new();
    }
    placement(cores.large, cores.small, workers)
}

/// Checks the newly spawned worker's own CPU sets before taking work.
pub(super) fn unrestricted_thread() -> bool {
    let mut sets = 0;
    // SAFETY: current-thread pseudo handle and a writable count for a zero-capacity query.
    unsafe {
        GetThreadSelectedCpuSets(GetCurrentThread(), null_mut(), 0, &mut sets) != 0 && sets == 0
    }
}

struct AffinityGuard<F: Fn(usize) -> usize> {
    set: F,
    previous: usize,
    process_mask: fn() -> usize,
}

impl<F: Fn(usize) -> usize> Drop for AffinityGuard<F> {
    fn drop(&mut self) {
        if (self.set)(self.previous) == 0 {
            // A narrower process mask may have invalidated the previous mask.
            // Keep any still-allowed part of the original thread restriction.
            let allowed = (self.process_mask)();
            if allowed != 0 {
                let overlap = self.previous & allowed;
                (self.set)(if overlap == 0 { allowed } else { overlap });
            }
        }
    }
}

fn process_mask() -> usize {
    let (mut allowed, mut system) = (0, 0);
    // SAFETY: current process pseudo handle and two writable masks.
    if unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut allowed, &mut system) } == 0 {
        return 0;
    }
    allowed
}

fn enter(
    cpu: usize,
    warming: bool,
    asked: u64,
    process_mask: fn() -> usize,
    set: impl Fn(usize) -> usize,
) -> Option<impl Drop> {
    if !warming || asked != u64::MAX {
        return None;
    }
    let previous = set(cpu);
    if previous == 0 {
        return None;
    }
    Some(AffinityGuard { set, previous, process_mask })
}

/// Pins just the current background compile. Capturing the raw pseudo handle
/// keeps the guard on this thread, including when the compile unwinds.
pub(super) fn pin(cpu: usize, warming: bool, asked: u64) -> Option<impl Drop> {
    // SAFETY: this pseudo handle is valid on the calling thread and needs no close.
    let thread = unsafe { GetCurrentThread() };
    enter(cpu, warming, asked, process_mask, move |mask| {
        // SAFETY: thread is the calling worker and no pointers are passed for the mask.
        unsafe { SetThreadAffinityMask(thread, mask) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_large_l3_physical_cores_first_and_spills_to_small_physical_cores() {
        let large = 0x5555;
        let small = 0x5555_0000;
        let large_cpus = [1, 4, 16, 64, 256, 1024, 4096, 16384];
        let small_cpus = large_cpus.map(|cpu| cpu << 16);

        assert_eq!(placement(large, small, 8), large_cpus);
        assert_eq!(placement(large, small, 3), [1, 4, 16]);

        let mut all_16 = Vec::with_capacity(16);
        all_16.extend_from_slice(&large_cpus);
        all_16.extend_from_slice(&small_cpus);
        assert_eq!(placement(large, small, 16), all_16);
        assert_eq!(placement(large, small, 10), [1, 4, 16, 64, 256, 1024, 4096, 16384, 1 << 16, 1 << 18]);

        for workers in [0, 17, 24, 32] {
            assert!(placement(large, small, workers).is_empty(), "{workers}");
        }
        assert!(placement(0, small, 1).is_empty());
    }
}
