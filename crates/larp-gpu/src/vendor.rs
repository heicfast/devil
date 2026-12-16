//! Host adapter policy. Only the selected adapter publishes translator settings.
//! Candidate selection, the guest DXGI shim and offline translation are distinct.
//! (vodka bf5d8e6's HostPolicy, ported for this NVIDIA/Intel-CPU-only fork: the
//! AMD feature fields — glass-prepass skip, Radeon descriptor holds, CBV stride,
//! the eight-worker compiler cap, BLAS-compaction keep, RDNA families — are out
//! of the fork's platform scope and stay out. Vendor classification itself is
//! kept: the console DXGI shim reports AMD, and unsupported adapters must be
//! categorised and named cleanly, not guessed at.)
use std::env::VarError;
use std::sync::{LazyLock, OnceLock};

use larp_shader::emit;

pub(crate) const AMD: u32 = 0x1002;
pub(crate) const NVIDIA: u32 = 0x10de;
const INTEL: u32 = 0x8086;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Other(u32),
}

impl From<u32> for Vendor {
    fn from(id: u32) -> Self {
        match id {
            NVIDIA => Self::Nvidia,
            AMD => Self::Amd,
            INTEL => Self::Intel,
            other => Self::Other(other),
        }
    }
}

impl Vendor {
    fn id(self) -> u32 {
        match self {
            Self::Nvidia => NVIDIA,
            Self::Amd => AMD,
            Self::Intel => INTEL,
            Self::Other(id) => id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GpuFamily {
    NvidiaBlackwell,
    Other,
}

impl GpuFamily {
    fn detect(vendor: Vendor, name: &str) -> Self {
        match vendor {
            Vendor::Nvidia if blackwell(name) => Self::NvidiaBlackwell,
            _ => Self::Other,
        }
    }
}

pub(crate) struct HostPolicy {
    pub vendor: Vendor,
    pub device_id: u32,
    pub family: GpuFamily,
    // Queried only for the native Blackwell shadow workaround.
    pub driver_version: Option<u64>,
    pub shadow_od: bool,
    pub journal_startup_psos: bool,
    pub static_sampler_order_nvidia: bool,
    pub adaptive_driver_cache: bool,
    pub probe_large_heap: bool,
    pub tiles_after_copies: bool,
    pub tiled_alias_allowed: bool,
    pub whole_buffers: bool,
    pub limit_pager_budget: bool,
    pub drop_unbuilt_rt: bool,
    pub compact_prebuilt_rt: bool,
    pub keep_updatable_rt_whole: bool,
    pub order_rt_position_copies: bool,
}

impl HostPolicy {
    fn detect(
        vendor: Vendor,
        device_id: u32,
        name: &str,
        wine: bool,
        umd: impl FnOnce() -> Option<u64>,
        read: impl Fn(&str) -> Result<String, VarError>,
    ) -> Self {
        let family = GpuFamily::detect(vendor, name);
        let native_nvidia = vendor == Vendor::Nvidia && !wine;
        let nvidia_wine = vendor == Vendor::Nvidia && wine;
        let driver_version = if !wine && family == GpuFamily::NvidiaBlackwell {
            umd()
        } else {
            None
        };
        let setting = |key: &str| read(key).ok();
        Self {
            vendor,
            device_id,
            family,
            driver_version,
            shadow_od: affected_shadow_driver(driver_version),
            // Vodka's startup-PSO crash journal targets an AMD-under-Wine
            // driver-compiler crash class; this fork's hosts keep it off.
            journal_startup_psos: false,
            static_sampler_order_nvidia: native_nvidia,
            adaptive_driver_cache: native_nvidia,
            // vkd3d can accept a larger heap even though replacement shaders
            // still require the portable layout (PR #204): native keeps it.
            probe_large_heap: probe_large_heap(wine, setting("LARP_UNCAPPED_VIEWS").as_deref()),
            tiles_after_copies: tiles_after_copies(setting("LARP_TILES_AFTER_COPIES").as_deref()),
            // Measured only on native NVIDIA; keep the fork's one platform's rule.
            tiled_alias_allowed: !wine,
            whole_buffers: setting("LARP_WINE_NO_SPARSE").map_or(nvidia_wine, |v| v.trim() != "0"),
            limit_pager_budget: nvidia_wine,
            // The fork's RT walkers answer unbuilt structures with the empty
            // structure (#3262/#2845); dropping them wholesale is opt-in only.
            drop_unbuilt_rt: drop_unbuilt_for(setting("LARP_DROP_UNBUILT_RT").as_deref()),
            // (vodka a88725f8) Restrict the prebuilt-copy compaction default
            // to native NVIDIA — Clancy reported device loss on the RX 9000
            // series during prebuilt copies. Upstream's keep_blas_compaction
            // (AMD keeps the compaction flag) is out of scope here: this
            // fork carries no AMD hosts, and the update-path strip stays
            // unconditional, as before.
            compact_prebuilt_rt: match setting("LARP_RT_COMPACT_PREBUILT").as_deref().map(str::trim) {
                Some("0") => false,
                Some("1") => true,
                _ => native_nvidia,
            },
            keep_updatable_rt_whole: nvidia_wine,
            order_rt_position_copies: nvidia_wine,
        }
    }

    pub(crate) fn defaults(
        vendor: Vendor,
        device: u32,
        name: &str,
        wine: bool,
        umd: impl FnOnce() -> Option<u64>,
    ) -> Self {
        Self::detect(vendor, device, name, wine, umd, |_| Err(VarError::NotPresent))
    }

    /// Adapted from @lysergia25's larpcity/larp #6204 and @dekrom's #4021.
    /// On NVIDIA under vkd3d-proton, refitting a compacted structure can fault
    /// the GPU (Xid 13/109). The size answer and the copy must agree.
    pub(crate) fn keep_whole(&self, updatable: bool) -> bool {
        self.keep_updatable_rt_whole && updatable
    }

    pub(crate) fn order_position_copies(&self, copied: bool) -> bool {
        self.order_rt_position_copies && copied
    }

    fn log(&self) {
        let quirks = [
            (self.shadow_od, "shadow-od"),
            (self.journal_startup_psos, "journal-startup-psos"),
            (self.static_sampler_order_nvidia, "sampler-order"),
            (self.adaptive_driver_cache, "adaptive-cache"),
            (!self.probe_large_heap, "portable-heap"),
            (self.tiles_after_copies, "tiles-after-copies"),
            (self.tiled_alias_allowed, "tiled-alias-allowed"),
            (self.whole_buffers, "whole-buffers"),
            (self.limit_pager_budget, "pager-cap"),
            (self.drop_unbuilt_rt, "drop-unbuilt-rt"),
            (self.compact_prebuilt_rt, "compact-prebuilt-rt"),
            (self.keep_updatable_rt_whole, "whole-updatable-rt"),
            (self.order_rt_position_copies, "order-position-copies"),
            (emit::no_live_quads(), "no-live-quads"),
            (emit::classifier_uint(), "classifier-uint"),
        ];
        let driver = self.driver_version.map(|v| {
            format!(
                "{}.{}.{}.{}",
                v >> 48,
                (v >> 32) & 0xffff,
                (v >> 16) & 0xffff,
                v & 0xffff
            )
        });
        let active: Vec<_> = quirks.into_iter().filter_map(|(on, name)| on.then_some(name)).collect();
        tracing::info!(
            vendor = ?self.vendor, family = ?self.family,
            vendor_id = format_args!("{:#06x}", self.vendor.id()),
            device = format_args!("{:#06x}", self.device_id),
            driver = driver.as_deref(), quirks = %active.join(","),
            kills_go_on = emit::kills_go_on_key().as_deref().unwrap_or("off"),
            shader_opt = emit::shader_opt(), float_bits = emit::host_float_bits(),
            "host device: vendor policy"
        );
    }
}

static HOST: OnceLock<HostPolicy> = OnceLock::new();

/// Pre-device probes and offline WARP must not initialize or lock in a real host.
pub(crate) fn policy() -> &'static HostPolicy {
    /// Offline/pre-init fallback only. Assume native execution (wine = false)
    /// and ignore environment overrides until the host is initialized.
    static UNSELECTED: LazyLock<HostPolicy> =
        LazyLock::new(|| HostPolicy::defaults(Vendor::Other(0), 0, "", false, || None));
    HOST.get().unwrap_or_else(|| &UNSELECTED)
}

/// Before any worker, heap probe or cache key (vodka-rdna 830c64b, 48f5910).
pub(crate) fn init(
    vendor_id: u32,
    device_id: u32,
    name: &str,
    wave: Option<u32>,
    umd: impl FnOnce() -> Option<u64>,
) -> &'static HostPolicy {
    HOST.get_or_init(|| {
        let vendor = Vendor::from(vendor_id);
        let policy = HostPolicy::detect(vendor, device_id, name, crate::host::on_wine(), umd, |key| {
            std::env::var(key)
        });
        emit::set_host_nvidia(vendor == Vendor::Nvidia);
        if let Some(max) = wave {
            emit::set_host_max_wave(max);
        }
        policy.log();
        policy
    })
}

// The fork's default is the ordered layout; new mappings copy first only when
// asked for (vodka-rdna b6572d08's override surface, without its AMD default).
fn tiles_after_copies(setting: Option<&str>) -> bool {
    matches!(setting.map(str::trim), Some("1") | Some("on"))
}

// vkd3d can accept a larger heap even though replacement shaders still
// require the portable layout (PR #204). Native Windows keeps the probe.
fn probe_large_heap(wine: bool, uncapped: Option<&str>) -> bool {
    !wine || uncapped.is_some_and(|v| v.trim() == "1")
}

fn drop_unbuilt_for(asked: Option<&str>) -> bool {
    matches!(asked.map(str::trim).map(str::to_ascii_lowercase).as_deref(), Some("1" | "on" | "true"))
}

fn blackwell(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let mut words = name.split_ascii_whitespace();
    words.clone().any(|word| word == "BLACKWELL")
        || (!words.clone().any(|word| matches!(word, "ADA" | "QUADRO"))
            && words.any(|word| word == "RTX")
            && words.next().is_some_and(|model| {
                let digits = model
                    .strip_suffix("TI")
                    .or_else(|| model.strip_suffix('D'))
                    .unwrap_or(model);
                matches!(digits.as_bytes(), [b'5', b'0', b'1'..=b'9', b'0'..=b'9'])
            }))
}

fn affected_shadow_driver(umd: Option<u64>) -> bool {
    // DXGI 32.0.16.1692 corresponds to NVIDIA 616.92.
    umd.is_some_and(|version| {
        let build = ((version >> 16) & 0xffff) as u32;
        let revision = (version & 0xffff) as u32;
        revision < 10_000 && (61600..62100).contains(&((build % 10) * 10_000 + revision))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults(vendor: u32, id: u32, wine: bool) -> HostPolicy {
        HostPolicy::defaults(Vendor::from(vendor), id, "", wine, || None)
    }

    #[test]
    fn new_mappings_copy_first_only_when_asked() {
        for setting in [None, Some(""), Some("unknown"), Some(" 0 ")] {
            assert!(!tiles_after_copies(setting));
        }
        for setting in [Some(" 1 "), Some("on")] {
            assert!(tiles_after_copies(setting));
        }
    }

    #[test]
    fn unbuilt_rt_drops_only_when_asked() {
        assert!(!drop_unbuilt_for(None));
        assert!(!drop_unbuilt_for(Some("invalid")));
        assert!(!drop_unbuilt_for(Some(" OFF ")));
        assert!(drop_unbuilt_for(Some("1")));
        assert!(drop_unbuilt_for(Some(" ON ")));
    }

    #[test]
    fn wine_keeps_the_portable_layout_until_uncapped() {
        assert!(probe_large_heap(false, None));
        assert!(!probe_large_heap(true, None));
        assert!(probe_large_heap(true, Some("1")));
        assert!(!probe_large_heap(true, Some("0")));
    }

    #[test]
    fn shadow_guard_requires_native_blackwell_and_an_affected_driver() {
        fn needs_shadow_od(vendor: u32, wine: bool, name: &str, umd: impl FnOnce() -> Option<u64>) -> bool {
            HostPolicy::defaults(Vendor::from(vendor), 0, name, wine, umd).shadow_od
        }
        let name = "NVIDIA GeForce RTX 5070 Ti";
        let umd = |revision: u64| (32u64 << 48) | (16u64 << 16) | revision;
        for (revision, expected) in [(1599, false), (1600, true), (1692, true), (2099, true), (2100, false)] {
            assert_eq!(needs_shadow_od(0x10de, false, name, || Some(umd(revision))), expected);
        }
        assert!(!needs_shadow_od(0x10de, false, name, || None));
        assert!(!needs_shadow_od(0x10de, false, name, || Some((15 << 16) | 9144)));
        assert!(!needs_shadow_od(0x10de, true, name, || panic!("Wine")));
        assert!(!needs_shadow_od(0x1002, false, name, || panic!("AMD")));
        for other in [
            "RTX 4090",
            "Quadro RTX 5000",
            "RTX 5000 Ada Generation",
            "RTX 500",
            "RTX 50000",
        ] {
            assert!(!needs_shadow_od(0x10de, false, other, || panic!("{other}")));
        }
        for model in [
            "RTX 5060 Ti",
            "RTX 5070TI",
            "RTX 5090 Laptop GPU",
            "RTX PRO 6000 Blackwell",
        ] {
            assert!(needs_shadow_od(0x10de, false, model, || Some(umd(1692))));
        }
    }

    #[test]
    fn adapter_classification_is_vendor_scoped() {
        for (pci, device, name, vendor, family) in [
            (NVIDIA, 0x73df, "GeForce RTX 5080", Vendor::Nvidia, GpuFamily::NvidiaBlackwell),
            (NVIDIA, 0x7550, "RTX 4090", Vendor::Nvidia, GpuFamily::Other),
            (AMD, 0x73df, "RX 6700 XT", Vendor::Amd, GpuFamily::Other),
            (0x8086, 0x73f0, "Intel Arc", Vendor::Intel, GpuFamily::Other),
            (0x1414, 0x8c, "WARP", Vendor::Other(0x1414), GpuFamily::Other),
        ] {
            let p = HostPolicy::defaults(Vendor::from(pci), device, name, false, || None);
            assert_eq!((p.vendor, p.device_id, p.family), (vendor, device, family));
            assert_eq!(p.vendor.id(), pci);
        }
    }

    #[test]
    fn compaction_default_follows_the_vendor_policy_and_the_variable() {
        for (pci, id) in [
            (NVIDIA, 0x2684), (AMD, 0x73df), (AMD, 0x744c), (AMD, 0x7550),
            (AMD, 0xffff), (0x8086, 0x7550), (0x1234, 0),
        ] {
            for wine in [false, true] {
                let default = pci == NVIDIA && !wine;
                assert_eq!(defaults(pci, id, wine).compact_prebuilt_rt, default);
                for (value, expected) in [(" 1 ", true), ("0", false), ("unknown", default)] {
                    let p = HostPolicy::detect(Vendor::from(pci), id, "", wine, || None, |key| {
                        (key == "LARP_RT_COMPACT_PREBUILT").then(|| value.to_owned()).ok_or(VarError::NotPresent)
                    });
                    assert_eq!(p.compact_prebuilt_rt, expected);
                }
            }
        }
    }

    #[test]
    fn vendor_defaults_preserve_native_and_wine_paths() {
        let native = HostPolicy::defaults(Vendor::Nvidia, 0x2684, "RTX 5080", false, || None);
        assert!(native.static_sampler_order_nvidia && native.adaptive_driver_cache);
        assert!(native.probe_large_heap && native.tiled_alias_allowed);
        assert!(!native.drop_unbuilt_rt && !native.limit_pager_budget);
        let wine = HostPolicy::defaults(Vendor::Nvidia, 0x2684, "RTX 5080", true, || None);
        assert!(!wine.static_sampler_order_nvidia && !wine.probe_large_heap);
        assert!(!wine.tiled_alias_allowed && wine.whole_buffers && wine.limit_pager_budget);
        let other = HostPolicy::defaults(Vendor::Other(0x1414), 0x8c, "WARP", false, || None);
        assert!(!other.static_sampler_order_nvidia && !other.adaptive_driver_cache);
    }
}
