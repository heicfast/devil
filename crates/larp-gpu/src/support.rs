//! The GPU the runtime would run on, and the NVIDIA runtimes beside the
//! program: `vodka gpu`'s support report. Everything here is read without
//! creating a D3D12 device and without loading a single NVIDIA DLL, so
//! the command is safe to run on any machine and in any state.
//!
//! What it answers:
//!
//! * the hardware adapters DXGI offers, in the runtime's own order
//!   ([`crate::host`]'s `select_device` rule: the high-performance
//!   order where IDXGIFactory6 answers, else display order sorted by
//!   dedicated memory) with each one's name, vendor and device ids,
//!   memory, and the user-mode driver build DXGI reports for it
//!   (`IDXGIAdapter::CheckInterfaceSupport`, the same answer the
//!   Blackwell tiled-shadow sidecar gates on, decoded the way
//!   `shader_replace::needs_shadow_od` reads it);
//! * whether the first adapter is one this fork supports: NVIDIA. The
//!   line mirrors the runtime's own policy — a non-NVIDIA adapter that
//!   passes the capability checks runs, with a warning that it is
//!   outside this fork's scope (`host.rs` says the same at start);
//! * the NVIDIA runtime files the run would use: the DLSS models in
//!   `LARP_DLSS_PATH` (else `dlss/` beside the program), the Streamline
//!   DLLs in `LARP_STREAMLINE_DIR` (else `streamline/`), and
//!   `LARP_MFG_UNLOCKER`'s DLL — each with the version its own file
//!   resource says, or `missing` where it is not there. The versions are
//!   read from the files' `VS_FIXEDFILEINFO` (version.dll's
//!   `GetFileVersionInfo`/`VerQueryValue`), never guessed: a file
//!   without a readable resource says so.
//!
//! What it does not answer: whether the adapter can create the host
//! device (the shader model, barrier and descriptor-indexing checks run
//! when the title starts, and the run log says their verdict), and what
//! NGX itself reports (the NGX core and its features log their own
//! versions at startup). Those answers need the game's own path; this
//! report is the one a support request pastes first.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use windows::core::{Interface, w};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, IDXGIAdapter1, IDXGIDevice, IDXGIFactory4, IDXGIFactory6,
    DXGI_ADAPTER_DESC1, DXGI_CREATE_FACTORY_FLAGS, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};

/// The report `vodka gpu` prints: one `String` so the CLI owns every
/// byte it shows, and tests can check the pieces (below) without a GPU.
pub fn report() -> String {
    let mut out = String::new();
    match adapters() {
        Ok(list) if list.is_empty() => {
            let _ = writeln!(out, "adapter       : none (DXGI lists no hardware adapter)");
        }
        Ok(list) => {
            let _ = writeln!(out, "adapters      : {} hardware, in the runtime's order", list.len());
            for (index, adapter) in list.iter().enumerate() {
                let _ = write!(out, "  [{}] {}", index + 1, adapter.name);
                if index == 0 {
                    let _ = out.push_str("  (first: the one the runtime tries)");
                }
                let _ = writeln!(out);
                let _ = writeln!(
                    out,
                    "      {:#06x}:{:#06x}, {} MiB dedicated, {} MiB shared",
                    adapter.vendor, adapter.device, adapter.dedicated_mib, adapter.shared_mib
                );
                match adapter.umd_build {
                    Some((major, minor, build)) => {
                        let _ = writeln!(out, "      user-mode driver {major}.{minor}.{build}");
                    }
                    None => {
                        let _ = writeln!(out, "      user-mode driver version: not answered");
                    }
                }
            }
            let nvidia = list[0].vendor == 0x10de;
            let _ = writeln!(
                out,
                "scope         : {}",
                if nvidia {
                    "NVIDIA — in this fork's scope"
                } else {
                    "not NVIDIA — outside this fork's scope (the fork runs NVIDIA RTX only)"
                }
            );
        }
        Err(why) => {
            let _ = writeln!(out, "adapter       : DXGI would not answer ({why})");
        }
    }
    for line in runtime_files() {
        let _ = writeln!(out, "{line}");
    }
    out
}

/// One hardware adapter DXGI answered, in the form the report prints.
struct Adapter {
    name: String,
    vendor: u32,
    device: u32,
    dedicated_mib: u64,
    shared_mib: u64,
    /// The user-mode driver build, `CheckInterfaceSupport`'s version
    /// decoded the way `shader_replace::needs_shadow_od` reads it.
    umd_build: Option<(u32, u32, u32)>,
}

/// The hardware adapters, in the runtime's own order (`host.rs`
/// `select_device`): the factory's high-performance order where it
/// answers one, else display order sorted by dedicated memory. The same
/// `hardware_adapter` filter skips the software rasterizer.
fn adapters() -> windows::core::Result<Vec<Adapter>> {
    // SAFETY: a factory the system made; each adapter and descriptor is
    // returned by it and released with the COM wrapper.
    let factory = unsafe { CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))? };
    let preferred = factory.cast::<IDXGIFactory6>().ok();
    let mut adapters = Vec::new();
    for index in 0.. {
        // SAFETY: indices run from zero until the enumeration says there
        // are no more (an error ends the iteration at the `let else`).
        let adapter = match preferred.as_ref() {
            Some(f) => unsafe {
                f.EnumAdapterByGpuPreference::<IDXGIAdapter1>(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).ok()
            },
            None => unsafe { factory.EnumAdapters1(index).ok() },
        };
        let Some(adapter) = adapter else { break };
        // SAFETY: a live adapter from the enumeration above.
        let desc = match unsafe { adapter.GetDesc1() } {
            Ok(desc) => desc,
            Err(_) => continue,
        };
        if !crate::host::hardware_adapter(&desc) {
            continue;
        }
        adapters.push(describe(&adapter, desc));
    }
    if preferred.is_none() {
        adapters.sort_by_key(|a| std::cmp::Reverse(a.dedicated_mib));
    }
    Ok(adapters)
}

/// The adapter's report line: name, ids, memory, and the user-mode driver
/// version (`CheckInterfaceSupport`, the adapter's own method — the same
/// call `host.rs` makes for the shadow sidecar's gate).
fn describe(adapter: &IDXGIAdapter1, desc: DXGI_ADAPTER_DESC1) -> Adapter {
    // SAFETY: a live adapter; the version comes back by value on success.
    let umd_build = unsafe {
        adapter
            .CheckInterfaceSupport(&IDXGIDevice::IID)
            .ok()
            .map(|version| decode_umd(version as u64))
    };
    Adapter {
        name: String::from_utf16_lossy(&desc.Description).trim_end_matches('\0').to_owned(),
        vendor: desc.VendorId,
        device: desc.DeviceId,
        dedicated_mib: (desc.DedicatedVideoMemory >> 20) as u64,
        shared_mib: (desc.SharedSystemMemory >> 20) as u64,
        umd_build,
    }
}

/// `CheckInterfaceSupport`'s version, in the triple `needs_shadow_od`
/// reads it as (its `32`.`16`.`1692` answers the driver build `616.92`).
fn decode_umd(version: u64) -> (u32, u32, u32) {
    ((version >> 48) as u32, ((version >> 16) & 0xffff) as u32, (version & 0xffff) as u32)
}

/// The runtime-file lines: each NVIDIA file the run would use, with the
/// version its own resource says, `missing` where it is not there.
fn runtime_files() -> Vec<String> {
    let program = program_dir();
    let dlss = std::env::var_os("LARP_DLSS_PATH")
        .filter(|p| !p.to_string_lossy().trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| program.join("dlss"));
    let streamline = std::env::var_os("LARP_STREAMLINE_DIR")
        .filter(|p| !p.to_string_lossy().trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| program.join("streamline"));
    let mut lines = Vec::new();
    lines.push(file_line("dlss sr     ", &dlss.join("nvngx_dlss.dll")));
    lines.push(file_line("dlss fg     ", &dlss.join("nvngx_dlssg.dll")));
    lines.push(file_line("dlss rr     ", &dlss.join("nvngx_dlssd.dll")));
    lines.push(file_line("dlss nr     ", &dlss.join("nvngx_dlssnr.dll")));
    lines.push(file_line("streamline  ", &streamline.join("sl.interposer.dll")));
    lines.push(file_line("streamline  ", &streamline.join("sl.common.dll")));
    lines.push(file_line("streamline  ", &streamline.join("sl.dlss_g.dll")));
    lines.push(file_line("streamline  ", &streamline.join("sl.reflex.dll")));
    lines.push(file_line("streamline  ", &streamline.join("sl.pcl.dll")));
    match std::env::var_os("LARP_MFG_UNLOCKER").filter(|p| !p.to_string_lossy().trim().is_empty()) {
        Some(path) => lines.push(file_line("mfg unlocker", Path::new(&path))),
        None => lines.push("mfg unlocker : not requested (LARP_MFG_UNLOCKER unset)".to_owned()),
    }
    lines
}

/// One runtime file's line: the version its resource says, or why there
/// is none. Never a guess: only what the file itself answers.
fn file_line(what: &str, path: &Path) -> String {
    let Some(file) = file_version(path) else {
        return if path.is_file() {
            format!("{what} : {} (no version resource)", path.display())
        } else {
            format!("{what} : missing ({})", path.display())
        };
    };
    format!("{what} : {} {file}", path.display())
}

/// The file's own version, from its `VS_FIXEDFILEINFO`: the four numbers
/// the resource carries, a trailing zero dropped (`310.9.16`, not
/// `310.9.16.0`). `None` where the file is missing or carries no
/// readable resource.
fn file_version(path: &Path) -> Option<String> {
    let mut wide: Vec<u16> = path.as_os_str().to_string_lossy().encode_utf16().collect();
    wide.push(0);
    let path = windows::core::PCWSTR(wide.as_ptr());
    // SAFETY: the path is a NUL-terminated UTF-16 string; the size and
    // buffer are the ones the first call asked for; the out pointer names
    // the block version.dll itself points to.
    let size = unsafe { GetFileVersionInfoSizeW(path, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    if unsafe { GetFileVersionInfoW(path, Some(0), size, data.as_mut_ptr().cast()) }.is_err() {
        return None;
    }
    let mut block = std::ptr::null_mut();
    let mut length = 0u32;
    if !unsafe { VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut block, &mut length) }.as_bool() {
        return None;
    }
    // SAFETY: on success `block` points at the fixed file info the data
    // holds, `length` of bytes, and `VS_FIXEDFILEINFO` is its layout.
    let fixed = unsafe { *(block.cast::<windows::Win32::Storage::FileSystem::VS_FIXEDFILEINFO>()) };
    let (major, minor) = (fixed.dwFileVersionMS >> 16, fixed.dwFileVersionMS & 0xffff);
    let (build, patch) = (fixed.dwFileVersionLS >> 16, fixed.dwFileVersionLS & 0xffff);
    let mut text = format!("{major}.{minor}.{build}");
    if patch != 0 {
        let _ = write!(text, ".{patch}");
    }
    Some(text)
}

/// The directory the program runs from: the module's own path, the same
/// place the runtime's beside-the-program search (`streamline.rs`)
/// starts from.
fn program_dir() -> PathBuf {
    // SAFETY: a buffer sized for a module name, filled by the system;
    // a null handle names this very module.
    let mut wide = [0u16; 1024];
    let len = unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        GetModuleFileNameW(module, wide.as_mut_ptr(), wide.len() as u32)
    } as usize;
    let path = String::from_utf16_lossy(&wide[..len.min(wide.len())]);
    Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umd_version_decodes_as_the_shadow_gate_reads_it() {
        // The `needs_shadow_od` test's form: 32.16.1692 answers 616.92.
        let umd = (32u64 << 48) | (16u64 << 16) | 1692;
        assert_eq!(decode_umd(umd), (32, 16, 1692));
        assert_eq!(decode_umd(0), (0, 0, 0));
    }

    #[test]
    fn missing_files_say_missing_not_a_version() {
        let line = file_line("dlss sr     ", Path::new("Z:/no/such/nvngx_dlss.dll"));
        assert!(line.contains("missing"), "{line}");
    }

    #[test]
    fn a_file_without_a_resource_says_so() {
        // The test's own binary is a real file without a version
        // resource: an honest line, not a guessed version.
        let self_exe = std::env::current_exe().unwrap();
        let line = file_line("test        ", &self_exe);
        assert!(line.contains("no version resource") || line.contains("missing"), "{line}");
    }

    #[test]
    fn runtime_lines_cover_every_model_the_run_uses() {
        let lines = runtime_files();
        assert_eq!(lines.len(), 10);
        assert!(lines.iter().any(|l| l.contains("nvngx_dlss.dll")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("nvngx_dlssg.dll")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("nvngx_dlssd.dll")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("nvngx_dlssnr.dll")), "{lines:?}");
        assert_eq!(lines.iter().filter(|l| l.contains("sl.")).count(), 5, "{lines:?}");
    }
}
