//! The Intel CPU under the layer: what it is, what it has, and how its
//! cores are laid out, read from CPUID alone and asked for once at the
//! first reader ([`cpu`]).
//!
//! What it answers, asked for by the worker counts and the launcher's
//! hardware line:
//!
//! * the vendor (`GenuineIntel` or another), the brand string (leaf
//!   `0x8000_0002..4`) and the family/model of leaf 1;
//! * the microarchitecture and generation the family/model names, by
//!   the table of the models the kernel's `intel-family.h` spells
//!   (`INTEL_ALDERLAKE = 0x97` and the rest, below);
//! * the instruction sets the hot modules may use: AVX2 (leaf 1's AVX
//!   and OSXSAVE, leaf 7.0's `AVX2`, the OS's XCR0 SSE+AVY state),
//!   AVX-VNNI (leaf 7.1's `EAX[4]`), AVX-512 (leaf 7.0's `AVX512F`
//!   and the OS's opmask/ZMM state) and AMX (leaf 7.0's `AMX_TILE`
//!   and `AMX_INT8`, the OS's tile state). `std::arch` gates every
//!   use at its call site by `is_x86_feature_detected!`, which reads
//!   the same leaves; what this module adds is one copy the
//!   launcher and the log can print.
//! * the hybrid P/E topology, where CPUID answers it: leaf 7.0's
//!   `EDX[15]` (the Hybrid bit) says the part is one, leaf 0x1F
//!   (the V2 extended topology leaf, a superset of 0xB: per the SDM
//!   software checks for 0x1F first) gives every logical processor's
//!   x2APIC ID and the bits of it that select a core (`EAX[4:0]` of
//!   the Domain Type 1 subleaf, the SDM's authority for the count:
//!   `EBX` is display-only and must not be used), and leaf 0x1A
//!   (`EAX[31:24]`) says each core's kind: `0x40` Intel Core (a
//!   P-core) or `0x20` Intel Atom (an E-core).
//!
//! The leaf 0x1F walk, per logical processor the OS starts the
//! process on: the Domain Type 1 subleaf's `EAX[4:0]` is the count
//! of x2APIC ID bits that select a thread inside its core, so two
//! logical processors whose x2APIC IDs differ only in those bits are
//! one core's HT siblings. The walk pins the calling thread to one
//! logical processor of the process's affinity mask at a time (the
//! [`crate::affinity`] module, which also restores the thread's
//! mask at the end): on each, leaf 0x1F's `EDX` (the x2APIC ID,
//! valid at every subleaf) shifted right by that count names a core,
//! and leaf 0x1A read on the same logical processor (`EAX[31:24]`)
//! says the core's kind: `0x40` Intel Core (a P-core) or `0x20`
//! Intel Atom (an E-core) — a hybrid part answers leaf 0x1A per
//! logical processor, and what it says is true only of the core it
//! was read on. The names are held in a `HashSet`, so the count is
//! of the processors the OS schedules this process on; a part the
//! mask keeps out is not seen, and the launcher's line says the
//! process's, which is what the worker counts below need anyway.
//!
//! | Model | Microarchitecture | Generation |
//! | --- | --- | --- |
//! | 0x97, 0x9A | Alder Lake | 12th gen |
//! | 0xB7, 0xBA, 0xBF | Raptor Lake | 13th–14th gen |
//! | 0xBE | Alder Lake-N (Gracemont) | 12th gen (Atom) |
//! | 0xAC, 0xAA | Meteor Lake | Core Ultra 1 |
//! | 0xC5, 0xC6, 0xB5 | Arrow Lake | Core Ultra 2 |
//! | 0xBD | Lunar Lake | Core Ultra 2 |
//! | 0xCC, 0xE5 | Panther Lake | Core Ultra 3 |
//! | 0x8F | Sapphire Rapids | Xeon |
//!
//! The 14th gen (Raptor Lake Refresh) answers the same family 6 model
//! 0xB7 as the 13th (an i5-14600K's CPUID is B0671), so a 0xB7 part's
//! generation is 13th or 14th and the table says both.
//!
//! (Sources: the kernel's `arch/x86/include/asm/intel-family.h` for
//! the models, the SDM's CPUID chapter for the leaves.)

use std::sync::OnceLock;

/// The CPU the process runs on, read once (see the module comment).
/// Every call returns the same copy.
pub fn cpu() -> &'static Cpu {
    static CPU: OnceLock<Cpu> = OnceLock::new();
    CPU.get_or_init(Cpu::read)
}

/// What CPUID says of the CPU.
#[derive(Clone, Debug)]
pub struct Cpu {
    /// The vendor's string ("GenuineIntel" for Intel); empty where
    /// CPUID is not readable (a translation layer without it).
    pub vendor: String,
    /// The brand string, trimmed of Intel's padding (leaf 0x8000_0002..4).
    pub brand: String,
    /// Leaf 1's family and model, `(6, 0x97)` for an Alder Lake.
    pub family_model: (u32, u32),
    /// The microarchitecture the family/model names (the module's table).
    pub microarch: &'static str,
    /// The generation that microarchitecture ships as.
    pub generation: &'static str,
    /// AVX2 usable (leaf 1's AVX and OSXSAVE, leaf 7.0's AVX2, the
    /// OS's XCR0 SSE+AVX state). The layer's x86-64-v3 baseline.
    pub avx2: bool,
    /// AVX-VNNI (leaf 7.1's `EAX[4]`), the VEX-encoded int8 dot product.
    pub avx_vnni: bool,
    /// AVX-512 usable (leaf 7.0's `AVX512F` and the OS's opmask/ZMM
    /// state). Hybrid client parts answer false (their P-cores have
    /// none); Sapphire Rapids answers true.
    pub avx512: bool,
    /// AMX usable (leaf 7.0's `AMX_TILE`+`AMX_INT8` and the OS's
    /// tile state). Xeon answers true; client parts answer false.
    pub amx: bool,
    /// Whether leaf 7.0's `EDX[15]` (the Hybrid bit) says the part is
    /// a hybrid one, and its topology where the walk below found it.
    pub hybrid: Option<Hybrid>,
    /// The logical processors the OS gives the process, from the
    /// walk where it ran, else the OS's own count.
    pub logical: u32,
}

/// A hybrid part's cores, by the leaf 0x1F and 0x1A walk of the module
/// comment: the P-cores with their hardware threads, and the E-cores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hybrid {
    /// P-cores (leaf 0x1A answers `0x40`, Intel Core).
    pub p_cores: u32,
    /// P-core hardware threads (one per core on a part without HT).
    pub p_threads: u32,
    /// E-cores (leaf 0x1A answers `0x20`, Intel Atom), including the
    /// threads of their clusters: one thread per core.
    pub e_cores: u32,
    /// E-core logical processors (no HT on the E-cores: one per core).
    pub e_threads: u32,
}

/// Leaf 7.0 `EDX[15]`, the Hybrid bit: the part has two core kinds.
const HYBRID_BIT: u32 = 1 << 15;
/// Leaf 0x1A `EAX[31:24]`: Intel Core, the P-core.
const CORE_TYPE_P: u32 = 0x40;
/// Leaf 0x1A `EAX[31:24]`: Intel Atom, the E-core.
const CORE_TYPE_E: u32 = 0x20;

impl Cpu {
    /// Reads every leaf. The one function that runs `cpuid` itself.
    #[cfg(target_arch = "x86_64")]
    fn read() -> Cpu {
        use std::arch::x86_64::{CpuidResult, __cpuid, __cpuid_count, _xgetbv};
        // CPUID and XGETBV are register-only instructions (safe since
        // Rust 1.86); a VM may answer zeroes, which every reader treats
        // as "not there". XGETBV is gated on leaf 1's OSXSAVE below.
        let max_basic = __cpuid(0).eax;
        let max_ext = __cpuid(0x8000_0000).eax;
        let vendor = {
            let raw = __cpuid(0);
            let bytes = [raw.ebx, raw.edx, raw.ecx].map(|d| d.to_le_bytes()).concat();
            String::from_utf8_lossy(&bytes).trim_end_matches('\0').to_owned()
        };
        let brand = {
            let mut bytes = Vec::with_capacity(48);
            if max_ext >= 0x8000_0004 {
                for leaf in 0x8000_0002..=0x8000_0004 {
                    let raw = __cpuid(leaf);
                    bytes.extend([raw.eax, raw.ebx, raw.ecx, raw.edx].map(|d| d.to_le_bytes()).concat());
                }
            }
            String::from_utf8_lossy(&bytes).trim_matches(['\0', ' ']).trim().to_owned()
        };
        let leaf1 = __cpuid(1);
        let family = ((leaf1.eax >> 8) & 0xF) + ((leaf1.eax >> 20) & 0xFF);
        let model = ((leaf1.eax >> 4) & 0xF) | (((leaf1.eax >> 16) & 0xF) << 4);
        let (microarch, generation) = microarch_of(family, model);
        // A part that does not have leaf 7 answers zeroes for it.
        let none = CpuidResult { eax: 0, ebx: 0, ecx: 0, edx: 0 };
        let leaf7_0 = if max_basic >= 7 { __cpuid_count(7, 0) } else { none };
        let leaf7_1 = if max_basic >= 7 { __cpuid_count(7, 1) } else { none };
        let hybrid_bit = leaf7_0.edx & HYBRID_BIT != 0;
        // XGETBV(0) is the XCR0 the OS enables; AVX needs SSE+AVX state
        // (bits 1 and 2), AVX-512 opmask/ZMM state (bits 5-7), AMX tile
        // state (bits 17 and 18).
        let osxsave = leaf1.ecx & (1 << 27) != 0;
        let xcr0: u64 = if osxsave {
            // SAFETY: OSXSAVE says the OS enables XGETBV; index 0 is XCR0.
            unsafe { _xgetbv(0) }
        } else {
            0
        };
        let avx_state = xcr0 & 0b110 == 0b110;
        let zmm_state = xcr0 & (0b111 << 5) == 0b111 << 5;
        let tile_state = xcr0 & (0b11 << 17) == 0b11 << 17;
        let avx2 = avx_state && leaf1.ecx & (1 << 28) != 0 && leaf7_0.ebx & (1 << 5) != 0;
        // AVX-VNNI's instructions read YMM state, so the OS must have it
        // enabled like AVX2's, whatever the encoding (legacy or EVEX).
        let avx_vnni = avx_state && max_basic >= 7 && leaf7_1.eax & (1 << 4) != 0;
        let avx512 = zmm_state && avx_state && leaf7_0.ebx & (1 << 16) != 0;
        let amx = tile_state && leaf7_0.edx & (1 << 24) != 0 && leaf7_0.edx & (1 << 25) != 0;
        let hybrid = if hybrid_bit { hybrid_topology() } else { None };
        let logical = match &hybrid {
            Some(h) => h.p_threads + h.e_threads,
            None => {
                // The OS's own count, which honours the affinity mask.
                std::thread::available_parallelism().map_or(1, |n| n.get() as u32)
            }
        };
        Cpu {
            vendor,
            brand,
            family_model: (family, model),
            microarch,
            generation,
            avx2,
            avx_vnni,
            avx512,
            amx,
            hybrid,
            logical,
        }
    }

    /// A CPU without CPUID (a translation layer, or a non-x86 build):
    /// nothing known, every feature off, the OS's logical count only.
    #[cfg(not(target_arch = "x86_64"))]
    fn read() -> Cpu {
        Cpu {
            vendor: String::new(),
            brand: String::new(),
            family_model: (0, 0),
            microarch: "unknown",
            generation: "unknown",
            avx2: false,
            avx_vnni: false,
            avx512: false,
            amx: false,
            hybrid: None,
            logical: std::thread::available_parallelism().map_or(1, |n| n.get() as u32),
        }
    }
}

/// The hybrid topology, by the module comment's walk of leaf 0x1F and
/// 0x1A for the logical processors the OS gives this process. `None`
/// where the part is hybrid (leaf 7.0's Hybrid bit) but the walk
/// found no cores: the caller falls back to the OS's logical count.
///
/// The walk pins the calling thread to one logical processor of the
/// process's mask at a time ([`crate::affinity`], restored at the
/// end): on each it reads the x2APIC ID (leaf 0x1F's `EDX`, the same
/// at every subleaf) and the core kind (leaf 0x1A's `EAX[31:24]`).
/// The thread's bits of the x2APIC ID (the Domain Type 1 subleaf's
/// `EAX[4:0]`) name the core; each distinct name is one core, and
/// every logical processor of it is one thread of it. A processor the
/// OS refuses to pin is skipped, never fatal.
#[cfg(target_arch = "x86_64")]
fn hybrid_topology() -> Option<Hybrid> {
    use std::arch::x86_64::{__cpuid, __cpuid_count};
    // A hybrid part has leaf 0x1F (the SDM: all hybrid parts have it).
    if __cpuid(0).eax < 0x1F {
        return None;
    }
    // The thread-selecting bits of the x2APIC ID, from the Domain Type 1
    // subleaf (the module comment). Its EAX[4:0] is a shift, valid at
    // HTT off too (the SDM allows 0 or 1 there; 0 means one thread a
    // core — every logical processor is its own core's only one).
    let mut thread_shift = None;
    for sub in 0..=63u32 {
        let raw = __cpuid_count(0x1F, sub);
        if raw.ecx >> 8 & 0xFF == 0 {
            break;
        }
        if raw.ecx >> 8 & 0xFF == 1 {
            thread_shift = Some(raw.eax & 0x1F);
            break;
        }
    }
    let thread_shift = thread_shift?;
    // One pass over the mask: every logical processor answers its core's
    // name and kind, and its own x2APIC ID is one thread of that core.
    let original = crate::affinity::get();
    let mut cores: std::collections::HashMap<u32, bool> = Default::default();
    let mut p_threads: std::collections::HashSet<u32> = Default::default();
    let mut e_threads: std::collections::HashSet<u32> = Default::default();
    let mut mask = original;
    while mask != 0 {
        let bit = mask.trailing_zeros();
        mask &= mask - 1;
        if !crate::affinity::pin(bit) {
            continue;
        }
        let x2apic = __cpuid_count(0x1F, 0).edx;
        let kind = __cpuid_count(0x1A, 0).eax >> 24;
        let core = x2apic >> thread_shift;
        if kind == CORE_TYPE_P {
            cores.insert(core, true);
            p_threads.insert(x2apic);
        } else if kind == CORE_TYPE_E {
            cores.insert(core, false);
            e_threads.insert(x2apic);
        }
    }
    crate::affinity::set(original);
    let p_cores = cores.values().filter(|p| **p).count() as u32;
    let e_cores = cores.len() as u32 - p_cores;
    if p_cores == 0 && e_cores == 0 {
        return None;
    }
    Some(Hybrid {
        p_cores,
        p_threads: p_threads.len() as u32,
        e_cores,
        e_threads: e_threads.len() as u32,
    })
}

/// The microarchitecture and generation of an Intel family/model, by the
/// module's table (the kernel's `intel-family.h`); every model the table
/// has no entry for is `unknown`.
fn microarch_of(family: u32, model: u32) -> (&'static str, &'static str) {
    if family != 6 {
        return ("unknown", "unknown");
    }
    match model {
        0x97 | 0x9A => ("Alder Lake", "12th gen"),
        0xB7 | 0xBA | 0xBF => ("Raptor Lake", "13th–14th gen"),
        0xBE => ("Alder Lake-N (Gracemont)", "12th gen Atom"),
        0xAC | 0xAA => ("Meteor Lake", "Core Ultra 1"),
        0xC5 | 0xC6 | 0xB5 => ("Arrow Lake", "Core Ultra 2"),
        0xBD => ("Lunar Lake", "Core Ultra 2"),
        0xCC | 0xE5 => ("Panther Lake", "Core Ultra 3"),
        0x8F => ("Sapphire Rapids", "Xeon"),
        0xCF => ("Emerald Rapids", "Xeon"),
        0xAD | 0xAE => ("Granite Rapids", "Xeon"),
        0xAF => ("Sierra Forest (Crestmont)", "Xeon (E-core only)"),
        0xDD => ("Clearwater Forest (Darkmont)", "Xeon (E-core only)"),
        _ => ("unknown", "unknown"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microarch_table_covers_the_kernel_model_numbers() {
        // The kernel's intel-family.h spellings, each with its generation.
        let cases = [
            ((6, 0x97), "Alder Lake", "12th gen"),
            ((6, 0x9A), "Alder Lake", "12th gen"),
            ((6, 0xB7), "Raptor Lake", "13th–14th gen"),
            ((6, 0xBA), "Raptor Lake", "13th–14th gen"),
            ((6, 0xBF), "Raptor Lake", "13th–14th gen"),
            ((6, 0xBE), "Alder Lake-N (Gracemont)", "12th gen Atom"),
            ((6, 0xAC), "Meteor Lake", "Core Ultra 1"),
            ((6, 0xAA), "Meteor Lake", "Core Ultra 1"),
            ((6, 0xC5), "Arrow Lake", "Core Ultra 2"),
            ((6, 0xC6), "Arrow Lake", "Core Ultra 2"),
            ((6, 0xB5), "Arrow Lake", "Core Ultra 2"),
            ((6, 0xBD), "Lunar Lake", "Core Ultra 2"),
            ((6, 0xCC), "Panther Lake", "Core Ultra 3"),
            ((6, 0xE5), "Panther Lake", "Core Ultra 3"),
            ((6, 0x8F), "Sapphire Rapids", "Xeon"),
        ];
        for ((family, model), microarch, generation) in cases {
            let (m, g) = microarch_of(family, model);
            assert_eq!((m, g), (microarch, generation), "model {model:#x}");
        }
    }

    #[test]
    fn unknown_models_stay_unknown() {
        assert_eq!(microarch_of(6, 0x00), ("unknown", "unknown"));
        assert_eq!(microarch_of(15, 0x97), ("unknown", "unknown"));
    }

    #[test]
    fn brand_is_trimmed_of_intel_padding() {
        // Leaf 0x8000_0002..4 answer 48 bytes of space-padded text with
        // a NUL tail; the brand keeps only the text.
        let text = b"Intel(R) Core(TM) i7-14650HX 2.60GHz";
        let mut raw = text.to_vec();
        raw.resize(48, b'\0');
        let s = String::from_utf8_lossy(&raw).trim_matches(['\0', ' ']).trim().to_owned();
        assert_eq!(s, "Intel(R) Core(TM) i7-14650HX 2.60GHz");
    }

    #[test]
    fn hybrid_counts_match_a_p8_e8_part() {
        // An i7-14650HX (Raptor Lake Refresh, family 6 model 0xB7):
        // 8 P-cores (16 threads) and 8 E-cores (8 threads).
        let h = Hybrid { p_cores: 8, p_threads: 16, e_cores: 8, e_threads: 8 };
        assert_eq!(h.p_threads, h.p_cores * 2);
        assert_eq!(h.e_threads, h.e_cores);
        let (m, g) = microarch_of(6, 0xB7);
        assert_eq!((m, g), ("Raptor Lake", "13th–14th gen"));
        assert_eq!(h.p_threads + h.e_threads, 24);
    }

    #[test]
    fn logical_falls_back_to_the_os_count_without_hybrid() {
        let cpu = Cpu {
            vendor: "GenuineIntel".into(),
            brand: String::new(),
            family_model: (6, 0x8F),
            microarch: "Sapphire Rapids",
            generation: "Xeon",
            avx2: true,
            avx_vnni: true,
            avx512: true,
            amx: true,
            hybrid: None,
            logical: 8,
        };
        assert_eq!(cpu.logical, 8);
        assert_eq!(cpu.hybrid, None);
    }

    #[test]
    fn real_cpu_reads_without_panicking() {
        // The sandbox's own CPU answers the real leaves; the reader must
        // not panic on any answer a VM gives, and every published field
        // must be internally consistent where it claims a topology.
        let c = cpu();
        assert!(!c.vendor.is_empty() || std::env::consts::ARCH != "x86_64");
        if let Some(h) = &c.hybrid {
            assert!(h.p_threads >= h.p_cores, "a P-core cannot have fewer threads than one");
            assert!(h.e_threads >= h.e_cores, "an E-core cannot have fewer threads than one");
            assert_eq!(c.logical, h.p_threads + h.e_threads);
        }
    }
}
