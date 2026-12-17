//! Which NVIDIA GPU generation the host runs on, from the adapter's own
//! name (DXGI). Adapted from larpcity/larp `eeac34170` (GPL-3.0-or-later,
//! same lineage): the DLSS preset `auto` asks the first transformer model
//! (K) on RTX 20/30, whose tensor cores have no FP8 math, where K runs
//! faster than the second transformer model.

use std::sync::OnceLock;

/// The generation of an NVIDIA adapter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Arch {
    Blackwell,
    Ada,
    AmpereTuring,
    Other,
}

impl Arch {
    const fn to_u8(self) -> u8 {
        match self {
            Arch::Blackwell => 0,
            Arch::Ada => 1,
            Arch::AmpereTuring => 2,
            Arch::Other => 3,
        }
    }

    const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Arch::Blackwell),
            1 => Some(Arch::Ada),
            2 => Some(Arch::AmpereTuring),
            3 => Some(Arch::Other),
            _ => None,
        }
    }
}

/// Classifies an adapter's `Description` (its marketing name). Words beat
/// substrings where the number alone would lie (`ADA`, `BLACKWELL`);
/// numbers carry the rest (`RTX 40`, `L40`, `RTX A`, `TITAN RTX`).
pub(crate) fn classify_adapter_description(description: &str) -> Arch {
    let upper = description.to_ascii_uppercase();
    let has_ada = upper
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w == "ADA");
    if has_ada || upper.contains("L40") || (upper.contains("RTX 40") && !upper.contains("QUADRO")) {
        Arch::Ada
    } else if (upper.contains("RTX 50") && !upper.contains("QUADRO")) || upper.contains("BLACKWELL") {
        Arch::Blackwell
    } else if upper.contains("RTX 30")
        || upper.contains("RTX 20")
        || upper.contains("RTX A")
        || upper.contains("QUADRO RTX")
        || upper.contains("TITAN RTX")
    {
        Arch::AmpereTuring
    } else {
        Arch::Other
    }
}

/// The generation of the high-performance NVIDIA adapter, looked at once
/// and kept. `Other` without one (a non-NVIDIA host, or enumeration
/// failing): the caller's defaults stay NVIDIA's.
pub(crate) fn arch() -> Arch {
    static ARCH: OnceLock<u8> = OnceLock::new();
    Arch::from_u8(*ARCH.get_or_init(|| detect().to_u8())).unwrap_or(Arch::Other)
}

fn detect() -> Arch {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory2, DXGI_ADAPTER_FLAG_REMOTE, DXGI_ADAPTER_FLAG_SOFTWARE,
        DXGI_CREATE_FACTORY_FLAGS, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIAdapter1,
        IDXGIFactory6,
    };
    let skip_flags = (DXGI_ADAPTER_FLAG_SOFTWARE.0 | DXGI_ADAPTER_FLAG_REMOTE.0) as u32;
    let mut fallback = None;
    // SAFETY: standard DXGI factory creation.
    if let Ok(factory6) = unsafe { CreateDXGIFactory2::<IDXGIFactory6>(DXGI_CREATE_FACTORY_FLAGS(0)) } {
        for index in 0..32 {
            // SAFETY: enumerating adapter indices sequentially on a live factory.
            let Ok(adapter) = (unsafe {
                factory6.EnumAdapterByGpuPreference::<IDXGIAdapter1>(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
            }) else {
                break;
            };
            // SAFETY: querying the adapter descriptor on a live adapter.
            let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
                continue;
            };
            if (desc.Flags & skip_flags) != 0 || desc.VendorId != 0x10DE {
                continue;
            }
            let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            let name = String::from_utf16_lossy(&desc.Description[..len]);
            let detected = classify_adapter_description(&name);
            if detected != Arch::Other {
                return detected;
            }
            fallback.get_or_insert(detected);
        }
    }
    fallback.unwrap_or(Arch::Other)
}

#[cfg(test)]
mod tests {
    use super::classify_adapter_description as classify;
    use super::Arch;

    #[test]
    fn the_generations_read_off_the_adapter_names() {
        assert_eq!(classify("NVIDIA GeForce RTX 5090"), Arch::Blackwell);
        assert_eq!(classify("NVIDIA GeForce RTX 4080"), Arch::Ada);
        assert_eq!(classify("NVIDIA L40"), Arch::Ada);
        assert_eq!(classify("NVIDIA GeForce RTX 3080"), Arch::AmpereTuring);
        assert_eq!(classify("NVIDIA GeForce RTX 2070"), Arch::AmpereTuring);
        assert_eq!(classify("NVIDIA RTX A6000"), Arch::AmpereTuring);
        assert_eq!(classify("NVIDIA TITAN RTX"), Arch::AmpereTuring);
        // Quadro number-side names are not consumer RTX generations.
        assert_eq!(classify("NVIDIA Quadro RTX 6000"), Arch::AmpereTuring);
        assert_eq!(classify("NVIDIA Quadro RTX 4000 Ada"), Arch::Ada);
        assert_eq!(classify("NVIDIA GeForce GTX 1080"), Arch::Other);
    }
}
