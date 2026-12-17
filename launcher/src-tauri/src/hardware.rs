use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdditionalAdapter {
    pub gpu: String,
    pub vram_bytes: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver_version: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub gpu: Option<String>,
    pub arch: String,
    pub vendor_id: Option<u32>,
    /// How much dedicated video memory the adapter reports, in bytes.
    pub vram_bytes: Option<usize>,
    /// Logical processors, as the launcher's own placement helpers see them.
    pub logical_cores: usize,
    /// The CPU's brand string, for the hardware line.
    pub cpu_brand: Option<String>,
    /// Intel hybrid topology (`larp-core` `cpu.rs`'s reader, in the
    /// launcher's own copy): P-cores and their hardware threads, and
    /// the E-cores' logical processors. `None` on a part CPUID does not
    /// answer as hybrid.
    pub hybrid: Option<Hybrid>,
    /// Whether the CPU has AVX2 (the x86-64-v3 baseline the runtime
    /// needs); the requirement line says why not where it is false.
    pub avx2: bool,
    pub os: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver_version: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) additional_adapters: Vec<AdditionalAdapter>,
}

/// A hybrid Intel part's cores, by the CPUID leaf 0x1F/0x1A walk
/// (`larp-core` `cpu.rs` documents the leaves and the walk).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hybrid {
    pub p_cores: u32,
    pub p_threads: u32,
    pub e_cores: u32,
    pub e_threads: u32,
}

#[cfg(windows)]
pub fn detect() -> Hardware {
    use windows::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::{
            Graphics::Dxgi::{
                CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
                DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1,
                IDXGIFactory6,
            },
            System::SystemInformation::OSVERSIONINFOW,
        },
        core::Interface,
    };

    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // DXGI fills the adapter descriptors, the UMD versions and the sized
    // version structure. The preference order is the one setup, launch and
    // diagnostics keep to (vodka a635166).
    let cards: Vec<(
        windows::Win32::Foundation::LUID,
        String,
        u32,
        usize,
        Option<u64>,
    )> = unsafe {
        CreateDXGIFactory1::<IDXGIFactory1>()
            .ok()
            .map(|factory| {
                let preferred = factory.cast::<IDXGIFactory6>().ok();
                (0..)
                    .map_while(|index| {
                        preferred
                            .as_ref()
                            .map_or_else(
                                || factory.EnumAdapters1(index),
                                |factory| {
                                    factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                                        index,
                                        DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                                    )
                                },
                            )
                            .ok()
                    })
                    .filter_map(|adapter| {
                        let desc = adapter.GetDesc1().ok()?;
                        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0
                            || (desc.DedicatedVideoMemory == 0
                                && !matches!(desc.VendorId, 0x10de | 0x1002 | 0x8086))
                        {
                            return None;
                        }
                        // Never borrow another card's version when this query fails.
                        let umd = adapter
                            .CheckInterfaceSupport(&IDXGIDevice::IID)
                            .ok()
                            .filter(|v| *v > 0)
                            .map(|v| v as u64);
                        Some((
                            desc.AdapterLuid,
                            String::from_utf16_lossy(&desc.Description)
                                .trim_end_matches('\0')
                                .to_owned(),
                            desc.VendorId,
                            desc.DedicatedVideoMemory,
                            umd,
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let os = if unsafe { RtlGetVersion(&mut version) }.is_ok() {
        let name = if version.dwBuildNumber >= 22000 {
            "Windows 11"
        } else {
            "Windows"
        };
        format!(
            "{name} · {}.{}.{}",
            version.dwMajorVersion, version.dwMinorVersion, version.dwBuildNumber
        )
    } else {
        "Windows".into()
    };
    let cpu = cpu();
    let mut cards = cards.into_iter();
    let primary = cards.next();
    let (driver, driver_version) = primary.as_ref().map(driver_versions).unwrap_or_default();
    let additional_adapters = cards
        .map(|(_, gpu, vendor, vram, umd)| {
            let (_, version) = driver_versions_inner(&gpu, vendor, umd);
            AdditionalAdapter {
                gpu,
                vram_bytes: vram,
                driver_version: version,
            }
        })
        .collect();
    Hardware {
        arch: architecture(primary.as_ref().map(|c| c.1.as_str())),
        gpu: primary.as_ref().map(|c| c.1.clone()),
        vendor_id: primary.as_ref().map(|c| c.2),
        vram_bytes: primary.as_ref().map(|c| c.3),
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        cpu_brand: cpu.as_ref().map(|c| c.brand.clone()),
        hybrid: cpu.as_ref().and_then(|c| c.hybrid.clone()),
        avx2: cpu.as_ref().is_some_and(|c| c.avx2),
        os,
        driver,
        driver_version,
        additional_adapters,
    }
}

/// The legacy driver label alongside the full version, for triage
/// (vodka a635166): the user-mode driver version `a.b.c.d` from
/// `IDXGIAdapter1::CheckInterfaceSupport`, NVIDIA's `c.d` tail mapped
/// as `pcsetup`'s `nvidia_version` does.
#[cfg(windows)]
fn driver_versions(
    card: &(
        windows::Win32::Foundation::LUID,
        String,
        u32,
        usize,
        Option<u64>,
    ),
) -> (Option<String>, Option<String>) {
    driver_versions_inner(&card.1, card.2, card.4)
}

#[cfg(windows)]
fn driver_versions_inner(
    gpu: &str,
    vendor: u32,
    umd: Option<u64>,
) -> (Option<String>, Option<String>) {
    let Some(version) = umd.filter(|v| *v != 0) else {
        return (None, None);
    };
    let [a, b, c, d] = [48, 32, 16, 0].map(|shift| (version >> shift) & 0xffffu64);
    let raw = format!("{a}.{b}.{c}.{d}");
    // Only decode the marketing tail when the UMD version is complete and
    // its five-digit scheme fits (as pcsetup's nvidia_version validates).
    if vendor == 0x10de && version >> 48 != 0 && c % 10 != 0 && d <= 9999 {
        let tail = (c % 10) * 10000 + d;
        let label = format!("{}.{:02}", tail / 100, tail % 100);
        return (Some(label.clone()), Some(format!("{raw} (NVIDIA {label})")));
    }
    let _ = gpu;
    (Some(format!("UMD {raw}")), Some(raw))
}

/// The startup GPU lines (vodka a635166): the preferred adapter and every
/// additional one, each with its own driver version, for the launch notes.
pub(crate) fn startup_gpu_lines(hw: &Hardware) -> Vec<String> {
    const UNKNOWN: &str = "unknown";
    let stamp =
        |label: &str, name: &str, arch: &str, vram: Option<usize>, version: Option<&str>| {
            let name = name.replace(['\r', '\n'], " ");
            let memory = vram.map_or_else(|| UNKNOWN.to_owned(), |v| (v >> 20).to_string());
            let driver = version.unwrap_or(UNKNOWN);
            format!("{label}: {name} | Arch: {arch} | VRAM (MiB): {memory} | Driver: {driver}")
        };
    let mut lines = vec![stamp(
        "GPU",
        hw.gpu.as_deref().unwrap_or(UNKNOWN),
        &hw.arch,
        hw.vram_bytes,
        hw.driver_version.as_deref().or(hw.driver.as_deref()),
    )];
    for card in &hw.additional_adapters {
        lines.push(stamp(
            "Additional GPU",
            &card.gpu,
            &architecture(Some(&card.gpu)),
            Some(card.vram_bytes),
            card.driver_version.as_deref(),
        ));
    }
    lines
}

#[cfg(not(windows))]
pub fn detect() -> Hardware {
    let cpu = cpu();
    Hardware {
        arch: "unknown".into(),
        gpu: None,
        vendor_id: None,
        vram_bytes: None,
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        cpu_brand: cpu.as_ref().map(|c| c.brand.clone()),
        hybrid: cpu.as_ref().and_then(|c| c.hybrid.clone()),
        avx2: cpu.as_ref().is_some_and(|c| c.avx2),
        os: std::env::consts::OS.to_owned(),
        driver: None,
        driver_version: None,
        additional_adapters: vec![],
    }
}

/// The CPU's brand, hybrid topology and AVX2, read from CPUID. The
/// launcher's own copy of the runtime's reader (`larp-core` `cpu.rs`):
/// the leaves and their semantics are documented there; what is kept
/// here is what the hardware line and the requirement checks ask for.
#[derive(Clone, Debug)]
struct Cpu {
    brand: String,
    avx2: bool,
    hybrid: Option<Hybrid>,
}

#[cfg(target_arch = "x86_64")]
fn cpu() -> Option<Cpu> {
    use std::arch::x86_64::{__cpuid, __cpuid_count, _xgetbv};
    // CPUID and XGETBV are register-only instructions (safe since Rust
    // 1.86); a VM may answer zeroes, which reads as "nothing known".
    let max_basic = __cpuid(0).eax;
    if max_basic < 1 {
        return None;
    }
    let max_ext = __cpuid(0x8000_0000).eax;
    let brand = {
        let mut bytes = Vec::with_capacity(48);
        if max_ext >= 0x8000_0004 {
            for leaf in 0x8000_0002..=0x8000_0004 {
                let raw = __cpuid(leaf);
                bytes.extend(
                    [raw.eax, raw.ebx, raw.ecx, raw.edx]
                        .map(|d| d.to_le_bytes())
                        .concat(),
                );
            }
        }
        String::from_utf8_lossy(&bytes)
            .trim_matches(['\0', ' '])
            .trim()
            .to_owned()
    };
    let leaf1 = __cpuid(1);
    let leaf7_0 = if max_basic >= 7 {
        __cpuid_count(7, 0)
    } else {
        return None;
    };
    // The Hybrid bit (leaf 7.0's EDX[15]) and the leaf 0x1F/0x1A walk are
    // the runtime reader's; see `larp-core` `cpu.rs`.
    let hybrid = if leaf7_0.edx & (1 << 15) != 0 {
        hybrid_topology(max_basic)
    } else {
        None
    };
    let osxsave = leaf1.ecx & (1 << 27) != 0;
    let xcr0: u64 = if osxsave {
        // SAFETY: OSXSAVE says the OS enables XGETBV; index 0 is XCR0.
        unsafe { _xgetbv(0) }
    } else {
        0
    };
    let avx2 = xcr0 & 0b110 == 0b110 && leaf1.ecx & (1 << 28) != 0 && leaf7_0.ebx & (1 << 5) != 0;
    Some(Cpu {
        brand,
        avx2,
        hybrid,
    })
}

#[cfg(not(target_arch = "x86_64"))]
fn cpu() -> Option<Cpu> {
    None
}

/// The hybrid P/E topology, from CPUID leaf 0x1F's x2APIC IDs and leaf
/// 0x1A's core kinds; the walk (pinning one logical processor of the
/// affinity mask at a time) is `larp-core` `cpu.rs`'s, and the leaves'
/// authority (the SDM's CPUID chapter) is documented there.
#[cfg(target_arch = "x86_64")]
fn hybrid_topology(max_basic: u32) -> Option<Hybrid> {
    use std::arch::x86_64::__cpuid_count;
    if max_basic < 0x1F {
        return None;
    }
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
    let original = process_affinity();
    let mut cores: std::collections::HashMap<u32, bool> = Default::default();
    let mut p_threads: std::collections::HashSet<u32> = Default::default();
    let mut e_threads: std::collections::HashSet<u32> = Default::default();
    let mut mask = original;
    while mask != 0 {
        let bit = mask.trailing_zeros();
        mask &= mask - 1;
        if !pin_processor(bit) {
            continue;
        }
        let x2apic = __cpuid_count(0x1F, 0).edx;
        let kind = __cpuid_count(0x1A, 0).eax >> 24;
        if kind == 0x40 {
            cores.insert(x2apic >> thread_shift, true);
            p_threads.insert(x2apic);
        } else if kind == 0x20 {
            cores.insert(x2apic >> thread_shift, false);
            e_threads.insert(x2apic);
        }
    }
    restore_affinity(original);
    let p_cores = cores.values().filter(|p| **p).count() as u32;
    let e_cores = cores.len() as u32 - p_cores;
    (p_cores > 0 || e_cores > 0).then_some(Hybrid {
        p_cores,
        p_threads: p_threads.len() as u32,
        e_cores,
        e_threads: e_threads.len() as u32,
    })
}

/// The process's affinity mask: kernel32's `GetProcessAffinityMask`, one
/// processor group (the hybrid client parts' scope).
#[cfg(all(windows, target_arch = "x86_64"))]
fn process_affinity() -> u64 {
    // SAFETY: kernel32's plain handles and out-parameters.
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessAffinityMask(
            process: isize,
            process_mask: *mut usize,
            system_mask: *mut usize,
        ) -> i32;
    }
    let mut process_mask = 0usize;
    let mut system_mask = 0usize;
    // SAFETY: both point at sized locals; the handle is the process's own.
    let ok =
        unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut process_mask, &mut system_mask) };
    if ok != 0 { process_mask as u64 } else { 0 }
}

/// glibc's `sched_getaffinity` on the development platforms.
#[cfg(all(not(windows), target_arch = "x86_64"))]
fn process_affinity() -> u64 {
    // SAFETY: the mask buffer is the kernel's cpu_set_t size (128 bytes)
    // and the pid is the calling thread's.
    unsafe extern "C" {
        fn sched_getaffinity(pid: i32, size: usize, mask: *mut u8) -> i32;
    }
    let mut mask = [0u8; 128];
    // SAFETY: see above.
    let ok = unsafe { sched_getaffinity(0, mask.len(), mask.as_mut_ptr()) };
    if ok == 0 {
        u64::from_le_bytes(mask[..8].try_into().unwrap())
    } else {
        0
    }
}

/// Pins the calling thread to one logical processor of the mask
/// (kernel32's `SetThreadAffinityMask`); `false` where the OS refuses.
#[cfg(all(windows, target_arch = "x86_64"))]
fn pin_processor(bit: u32) -> bool {
    let one = 1u64.checked_shl(bit).unwrap_or(0);
    if one == 0 {
        return false;
    }
    // SAFETY: kernel32's plain handle and mask.
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadAffinityMask(thread: isize, mask: usize) -> usize;
    }
    // SAFETY: the handle is the calling thread's own; the mask names one
    // processor the caller read from the process's mask.
    let was = unsafe { SetThreadAffinityMask(GetCurrentThread(), one as usize) };
    was != 0
}

#[cfg(all(not(windows), target_arch = "x86_64"))]
fn pin_processor(bit: u32) -> bool {
    let one = 1u64.checked_shl(bit).unwrap_or(0);
    if one == 0 {
        return false;
    }
    // SAFETY: as [`process_affinity`], for the setting side.
    unsafe extern "C" {
        fn sched_setaffinity(pid: i32, size: usize, mask: *const u8) -> i32;
    }
    let mut mask = [0u8; 128];
    mask[..8].copy_from_slice(&one.to_le_bytes());
    // SAFETY: see above.
    let ok = unsafe { sched_setaffinity(0, mask.len(), mask.as_ptr()) };
    ok == 0
}

/// Restores the calling thread's mask after the walk.
#[cfg(all(windows, target_arch = "x86_64"))]
fn restore_affinity(mask: u64) {
    // SAFETY: kernel32's plain handle and mask.
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadAffinityMask(thread: isize, mask: usize) -> usize;
    }
    // SAFETY: the handle is the calling thread's own.
    unsafe { SetThreadAffinityMask(GetCurrentThread(), mask as usize) };
}

#[cfg(all(not(windows), target_arch = "x86_64"))]
fn restore_affinity(mask: u64) {
    // SAFETY: as [`pin_processor`], for the whole original mask.
    unsafe extern "C" {
        fn sched_setaffinity(pid: i32, size: usize, mask: *const u8) -> i32;
    }
    let mut bytes = [0u8; 128];
    bytes[..8].copy_from_slice(&mask.to_le_bytes());
    // SAFETY: see above.
    unsafe { sched_setaffinity(0, bytes.len(), bytes.as_ptr()) };
}

pub(crate) fn architecture(name: Option<&str>) -> String {
    adapter_family(name.unwrap_or_default()).into()
}

// Keep this classifier in sync with larp-gpu's overlay/advisor.rs.
fn adapter_family(adapter: &str) -> &'static str {
    let lower = adapter.trim_end_matches('\0').to_ascii_lowercase();
    // Workstation model numbers overlap multiple GeForce generations.
    if lower.contains("rtx") {
        for word in lower.split_ascii_whitespace() {
            match word {
                "blackwell" => return "blackwell",
                "ada" => return "ada",
                "quadro" => return "turing",
                _ => {}
            }
        }
    }
    if let Some((_, suffix)) = lower.split_once("rx") {
        let model = suffix.trim_start().as_bytes();
        if model.iter().take_while(|b| b.is_ascii_digit()).count() == 4 {
            return match model[0] {
                b'6' => "rdna2",
                b'7' => "rdna3",
                b'9' => "rdna4",
                _ => "unknown",
            };
        }
    }
    let name = lower.replace(' ', "");
    for (model, arch) in [
        ("titanrtx", "turing"),
        ("rtxa", "ampere"),
        ("rtx2050", "ampere"),
        ("rtx20", "turing"),
        ("gtx16", "turing"),
        ("rtx30", "ampere"),
        ("rtx40", "ada"),
        ("rtx50", "blackwell"),
        ("intel(r)arc", "arc"),
        ("intelarc", "arc"),
    ] {
        if name.contains(model) {
            return arch;
        }
    }
    "unknown"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_json_round_trips_with_and_without_driver_version() {
        let mut json = serde_json::json!({
            "gpu": "RTX 3070", "arch": "ampere", "vendorId": 0x10de,
            "vramBytes": 8589934592u64, "logicalCores": 8, "os": "Windows",
            "driver": "572.42",
        });
        let old: Hardware = serde_json::from_value(json.clone()).unwrap();
        assert!(old.driver_version.is_none());
        assert_eq!(serde_json::to_value(old).unwrap(), json);

        json["driverVersion"] = "32.0.15.7242 (NVIDIA 572.42)".into();
        json["additionalAdapters"] = serde_json::json!([
            {"gpu": "Intel Arc", "vramBytes": 0, "driverVersion": "32.0.101.6559"},
            {"gpu": "Other", "vramBytes": 1024},
        ]);
        let current: Hardware = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(current).unwrap(), json);
    }

    #[test]
    fn adapter_names_identify_only_known_families() {
        for (name, arch) in [
            ("GeForce RTX 2080 Ti", "turing"),
            ("card0 NVIDIA GeForce RTX 3070 Laptop GPU", "ampere"),
            ("rtx4060ti", "ada"),
            ("NVIDIA GeForce RTX 5090 D", "blackwell"),
            ("AMD Radeon RX 6700 XT", "rdna2"),
            ("Radeon RX 7900XTX", "rdna3"),
            ("RX 9070 XT", "rdna4"),
            ("Intel(R) Arc(TM) A770 Graphics", "arc"),
            ("Intel Arc B580", "arc"),
            ("Intel UHD Graphics", "unknown"),
            ("GeForce GTX 1660 SUPER", "turing"),
            ("NVIDIA TITAN RTX", "turing"),
            ("Quadro RTX 5000", "turing"),
            ("RTX 2050", "ampere"),
            ("RTX A4000", "ampere"),
            ("RTX A5000", "ampere"),
            ("RTX A6000", "ampere"),
            ("RTX 2000 Ada", "ada"),
            ("NVIDIA RTX 5000 Ada Generation", "ada"),
            (
                "NVIDIA RTX PRO 6000 Blackwell Workstation Edition",
                "blackwell",
            ),
            ("AMD Radeon RX 640", "unknown"),
            ("Radeon RX 640 4GB", "unknown"),
            ("Radeon RX 790", "unknown"),
            ("Radeon RX7900XTX", "rdna3"),
            ("AMD Radeon RX 67000", "unknown"),
            ("AMD Radeon RX 580", "unknown"),
            ("Microsoft Basic Display Adapter", "unknown"),
        ] {
            assert_eq!(architecture(Some(name)), arch, "{name}");
        }
        assert_eq!(architecture(None), "unknown");
    }

    #[test]
    fn neural_rendering_receives_the_adapter_name_and_pci_vendor_even_without_a_driver_version() {
        for (name, vendor) in [
            (Some("NVIDIA GeForce RTX 2060"), Some(0x10de)),
            (Some("NVIDIA GeForce RTX 3070 Laptop GPU"), Some(0x10de)),
            (Some("NVIDIA GeForce RTX 4090 D"), Some(0x10de)),
            (Some("NVIDIA GeForce RTX 5070 Ti"), Some(0x10de)),
            (Some("NVIDIA GeForce GTX 1660"), Some(0x10de)),
            (Some("AMD Radeon RX 7900 XTX"), Some(0x1002)),
            (None, None),
        ] {
            let hardware = Hardware {
                arch: architecture(name),
                gpu: name.map(str::to_owned),
                vendor_id: vendor,
                vram_bytes: None,
                logical_cores: 8,
                cpu_brand: None,
                hybrid: None,
                avx2: true,
                os: "Windows".into(),
                driver: None,
                driver_version: None,
                additional_adapters: vec![],
            };
            let json = serde_json::to_value(hardware).unwrap();
            assert_eq!(json["gpu"].as_str(), name);
            assert_eq!(json["arch"], architecture(name));
            assert_eq!(json["vendorId"].as_u64(), vendor.map(u64::from));
        }
    }
}
