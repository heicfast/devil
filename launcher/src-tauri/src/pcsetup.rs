//! PC Setup: checks of the PC that the usual crashes and slowdowns come from
//! (pagefile, NVIDIA shader heap profile, GPU choice, hardware scheduling,
//! driver, game files, remappers and overlays, RAM and disk), each with its
//! fix where one can be applied from here, and the import of saves from a
//! LarpCity install.
//!
//! The graphics preset by VRAM is decided here ([`recommended_preset`]) but
//! applied by the frontend, which owns the launcher config and settings.ini.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::{config::Config, process::command};

include!(concat!(env!("OUT_DIR"), "/shipped_shaders.rs"));

pub(crate) const SHADOW_OD: &str = "nvidia-od/191ecaed66eea3b1.compute.dxil";

// The bundled-pack digest is generated at build time (build.rs): over the
// built pack's DXIL when it is complete (the release pipeline compiles it
// into target/shader-replace before the launcher), else the pin in
// launcher/src-tauri/shader-pack-pin, which bundled_shader_fingerprint
// (src/bin) regenerates over the built pack. The expected fingerprint can
// never drift from the pack the launcher ships with (vodka #3755/#3749:
// the hand-pinned digest went stale and clean installs read a false
// "Fix needed"; hashing the source tree's .hlsl directory alone hashes
// empty stand-ins — no .dxil exists there).

fn shader_fingerprint(dir: &Path, names: &[&str]) -> Result<String> {
    shader_fingerprint_with(dir, names, |_| None)
}

/// [`shader_fingerprint`], hashing `supplied(name)` for a member that does
/// not exist on disk (and no link stands in its place) instead of failing.
fn shader_fingerprint_with<'a>(
    dir: &Path,
    names: &[&str],
    supplied: impl Fn(&str) -> Option<&'a [u8]>,
) -> Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::{ErrorKind, Read};

    let mut pack = Sha256::new();
    for &name in names {
        let path = dir.join(name);
        let mut digest = Sha256::new();
        match fs::File::open(&path) {
            Ok(mut file) => {
                let len = file.metadata()?.len();
                anyhow::ensure!(
                    (1..=16 * 1024 * 1024).contains(&len),
                    "Invalid size for {name}"
                );
                let read = std::io::copy(&mut file.by_ref().take(len + 1), &mut digest)?;
                anyhow::ensure!(read == len, "Incomplete read of {name}");
            }
            Err(error)
                if error.kind() == ErrorKind::NotFound
                    && fs::symlink_metadata(&path)
                        .is_err_and(|e| e.kind() == ErrorKind::NotFound)
                    && let Some(bytes) = supplied(name) =>
            {
                anyhow::ensure!(
                    (1..=16 * 1024 * 1024).contains(&bytes.len()),
                    "Invalid size for {name}"
                );
                digest.update(bytes);
            }
            Err(error) => return Err(error).with_context(|| format!("Missing {name}")),
        }
        pack.update(name.as_bytes());
        pack.update([0]);
        pack.update(digest.finalize());
    }
    Ok(format!("{:x}", pack.finalize()))
}

fn bundled_names() -> Vec<&'static str> {
    let mut names = RELEASE_SHADERS.to_vec();
    names.push(SHADOW_OD);
    names.sort_unstable();
    names
}

fn bundled_fingerprint(dir: &Path) -> Result<String> {
    shader_fingerprint(dir, &bundled_names())
}

// The v0.7.1 updater copied the new DXIL but skipped these declarations.
// Keep this migration limited to the files that updater could have missed.
macro_rules! promoted_sidecars {
    (@file $name:expr) => {
        ($name, include_bytes!(concat!("../../../shaders/replace/", $name)))
    };
    ($($stem:literal),+ $(,)?) => {
        &[$(
            promoted_sidecars!(@file concat!($stem, ".cbvs")),
            promoted_sidecars!(@file concat!($stem, ".srvs")),
            promoted_sidecars!(@file concat!($stem, ".tsrvs")),
            promoted_sidecars!(@file concat!($stem, ".tuavs")),
        )+]
    };
}

const PROMOTED_SIDECARS: &[(&str, &[u8])] = promoted_sidecars!(
    "2dc364df5d3278b8.compute",
    "34fb51b8a0312e82.compute",
    "940c2635dc1312f4.compute",
    "f0c91b4d2578f5bf.compute",
);

fn unlinked_metadata(path: &Path) -> Option<fs::Metadata> {
    let meta = fs::symlink_metadata(path).ok()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return None; // Includes directory junctions.
        }
    }
    (!meta.is_symlink()).then_some(meta)
}

/// Runtimes whose release is known, to name them when they are selected
/// with a newer launcher. v0.6.0 rejects the four newer declaration types.
const KNOWN_OLD_RUNTIMES: &[(&str, &str)] = &[("88d765f72692-20261211220843", "v0.6.0")];

/// Whether the selected runtime comes from the same build as this launcher,
/// which embeds the declarations it may restore (vodka 0f3cfc6, #2623).
#[derive(Debug, Clone, PartialEq, Eq)]
enum SelectedRuntime {
    Paired,
    /// Another build (`None`: no readable build stamp).
    Unpaired(Option<String>),
}

impl SelectedRuntime {
    fn of(runtime: Option<String>, launcher: &str) -> Self {
        match runtime {
            Some(id) if id == launcher => Self::Paired,
            other => Self::Unpaired(other),
        }
    }

    fn selected(config: &Config) -> Self {
        Self::of(
            crate::updater::installed_build_id(&config.paths.larp_exe),
            env!("VODKA_BUILD_ID"),
        )
    }

    fn describe(&self) -> String {
        match self {
            Self::Paired => format!("build {}", env!("VODKA_BUILD_ID")),
            Self::Unpaired(None) => "a runtime without a readable build ID".to_owned(),
            Self::Unpaired(Some(id)) => {
                match KNOWN_OLD_RUNTIMES.iter().find(|(known, _)| known == id) {
                    Some((_, version)) => format!("VODKA {version} (build {id})"),
                    None => format!("build {id}"),
                }
            }
        }
    }
}

/// What the missing-declaration migration did to a bundled pack.
#[derive(Debug, Clone, PartialEq, Eq)]
enum SidecarRepair {
    /// Nothing to restore (or not a plain folder).
    Nothing,
    /// Restored this many declarations.
    Restored(usize),
    /// Left untouched: the selected runtime is not this launcher's build.
    OtherRuntime(SelectedRuntime),
    /// Left untouched: even with the missing declarations the folder is not
    /// this release's pack (an older, partial, mixed or changed pack).
    OtherPack,
}

impl SidecarRepair {
    fn note(&self) -> Option<String> {
        match self {
            Self::Nothing | Self::Restored(_) => None,
            Self::OtherRuntime(runtime) => Some(format!(
                ". Missing declarations were not restored because the selected vodka.exe is {} and this launcher is build {}. \
                 Select vodka.exe and shader-replace from the same release as this launcher.",
                runtime.describe(),
                env!("VODKA_BUILD_ID"),
            )),
            Self::OtherPack => Some(
                ". Missing declarations were not restored because the shader-replace folder does not match this \
                 release's shader pack."
                    .to_owned(),
            ),
        }
    }
}

/// The declarations an earlier updater could have skipped that are missing
/// next to their shader, as plain files in a plain folder.
fn missing_promoted_sidecars(
    dir: &Path,
    sidecars: &[(&'static str, &'static [u8])],
) -> Vec<(&'static str, &'static [u8])> {
    use std::io::ErrorKind;

    if !unlinked_metadata(dir).is_some_and(|m| m.is_dir()) {
        return Vec::new();
    }
    sidecars
        .iter()
        .copied()
        .filter(|&(name, _)| {
            let dest = dir.join(name);
            RELEASE_SHADERS.binary_search(&name).is_ok()
                && fs::symlink_metadata(&dest).is_err_and(|e| e.kind() == ErrorKind::NotFound)
                && unlinked_metadata(&dest.with_extension("dxil")).is_some_and(|m| m.is_file())
        })
        .collect()
}

/// The digest covers required members only. Refuse extra files (including
/// retired shaders and foreign pack markers) and linked files or folders
/// before supplying any missing declarations.
fn only_bundled_members(dir: &Path) -> bool {
    let Ok(mut entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.all(|entry| {
        let Ok(entry) = entry else { return false };
        let path = entry.path();
        let Some(meta) = unlinked_metadata(&path) else {
            return false;
        };
        if meta.is_dir() && entry.file_name() == "nvidia-od" {
            let Ok(mut variants) = fs::read_dir(path) else {
                return false;
            };
            return variants.all(|file| {
                file.is_ok_and(|file| {
                    file.path() == dir.join(SHADOW_OD)
                        && unlinked_metadata(&file.path()).is_some_and(|m| m.is_file())
                })
            });
        }
        meta.is_file()
            && entry
                .file_name()
                .to_str()
                .is_some_and(|name| RELEASE_SHADERS.binary_search(&name).is_ok())
    })
}

/// Restore the missing declarations only for this launcher's own runtime
/// and only into this release's pack: the folder must match `expected`
/// with the missing files taken from the launcher. Older, partial, mixed or
/// custom packs, and other runtimes, are left as they are.
fn restore_promoted_sidecars_checked(
    dir: &Path,
    sidecars: &[(&'static str, &'static [u8])],
    expected: &str,
    runtime: impl FnOnce() -> SelectedRuntime,
) -> SidecarRepair {
    use std::io::Write;

    let missing = missing_promoted_sidecars(dir, sidecars);
    if missing.is_empty() {
        return SidecarRepair::Nothing;
    }
    let runtime = runtime();
    if runtime != SelectedRuntime::Paired {
        return SidecarRepair::OtherRuntime(runtime);
    }
    if !only_bundled_members(dir) {
        return SidecarRepair::OtherPack;
    }
    let supplied = |name: &str| {
        missing
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, bytes)| bytes)
    };
    match shader_fingerprint_with(dir, &bundled_names(), supplied) {
        Ok(hash) if hash == expected => {}
        _ => return SidecarRepair::OtherPack,
    }
    let mut restored = 0;
    for (name, bytes) in missing {
        // Publish complete bytes only, without replacing a concurrently created
        // file or link. The normal audit reports any remaining omissions.
        if let Ok(mut file) = tempfile::NamedTempFile::new_in(dir)
            && file.write_all(bytes).is_ok()
            && file.persist_noclobber(dir.join(name)).is_ok()
        {
            restored += 1;
        }
    }
    SidecarRepair::Restored(restored)
}

fn restore_promoted_sidecars(config: &Config, dir: &Path) -> SidecarRepair {
    restore_promoted_sidecars_checked(dir, PROMOTED_SIDECARS, SHADER_PACK_SHA256, || {
        SelectedRuntime::selected(config)
    })
}

pub(crate) fn repair_bundled_promoted_sidecars(config: &Config, root: &Path) {
    if let Some(dir) = resolve_shader_replace_dir(config, root) {
        restore_promoted_sidecars(config, &dir);
    }
}

// Keep the existing foreign-file cleanup separate. Damaged shipped files
// need to be restored, never offered to the user as safe to delete.
pub(crate) fn check_shader_replace(config: &Config, root: &Path) -> Check {
    // The v0.7.3 hardening keeps the existing foreign-file audit separate
    // from the bundled-pack fingerprint: damaged shipped files are restored,
    // never offered to the user as safe to delete.
    let title = "Shader replacements";
    let Some(dir) = resolve_shader_replace_dir(config, root) else {
        return Check::new(
            "shaders",
            title,
            Status::Bad,
            "Missing shader-replace folder next to vodka.exe. Extract the full vodka-win64.zip archive (including shader-replace) into one folder.",
        );
    };
    if config.paths.shader_replace.as_os_str().is_empty() {
        // Restore sidecars the v0.7.1 updater may have skipped, but only in
        // the default bundled location (and only this launcher's own runtime
        // and release pack — #2623).
        let repair = restore_promoted_sidecars(config, &dir);
        if let Some(note) = repair.note() {
            let mut check = Check::new(
                "shaders",
                title,
                Status::Warn,
                "Incomplete bundled shader pack.".to_owned(),
            );
            check.detail.push_str(&note);
            return check;
        }
    }
    let audit = audit_shader_replace(&dir);
    if !audit.foreign_files.is_empty() {
        let n = audit.foreign_files.len();
        let detail = if audit.has_victory_marker {
            format!(
                "Found {n} foreign file(s) in shader-replace (Victory / ReVictory shader pack detected via .shader-pack-version). Foreign shader packs use a different layout and cause missing pipelines / a black 3D world."
            )
        } else if audit.foreign_dxil > 0 {
            format!(
                "Found {n} unrecognized file(s) in shader-replace ({} foreign .dxil). Mixing shader packs from other forks (Victory, LarpCity, etc.) causes missing pipelines and a black 3D world.",
                audit.foreign_dxil
            )
        } else {
            format!(
                "Found {n} unrecognized extra file(s) in shader-replace. Clean them so only VODKA's shipped shaders remain."
            )
        };
        let status = if audit.has_victory_marker || audit.foreign_dxil > 0 {
            Status::Bad
        } else {
            Status::Warn
        };
        return Check::new("shaders", title, status, detail).fix(
            "Remove foreign shaders",
            false,
            false,
        );
    }
    if audit.vodka_files == 0 && !audit.is_source_tree {
        return Check::new(
            "shaders",
            title,
            Status::Bad,
            "The shader-replace folder has no VODKA shader files. Re-extract shader-replace from vodka-win64.zip.",
        );
    }
    if config.paths.shader_replace.as_os_str().is_empty()
        && !audit.is_source_tree
        && audit.release_files < RELEASE_SHADERS.len()
    {
        let missing = RELEASE_SHADERS.len() - audit.release_files;
        let mut check = Check::new(
            "shaders",
            title,
            Status::Warn,
            format!(
                "Incomplete bundled shader pack ({missing} missing). Restore shader-replace from the matching VODKA release."
            ),
        );
        // Distinguish a missing pair from an orphaned declaration.
        if let Some(name) = RELEASE_SHADERS.iter().find(|name| {
            !name.ends_with(".dxil")
                && dir.join(name).is_file()
                && !dir.join(name).with_extension("dxil").is_file()
        }) {
            check.detail.push_str(&format!(" Orphaned sidecar {name}."));
        }
        // The repair already ran above; if it declined (another runtime's
        // pack or a changed folder) its note is on the early return.
        return check;
    }
    let mut check = Check::new(
        "shaders",
        title,
        Status::Ok,
        format!(
            "Clean ({} VODKA shader files, no foreign shader packs).",
            audit.vodka_files
        ),
    );
    // The bundled fingerprint runs only in the default location, outside the
    // source tree, once the audit is otherwise clean.
    let bundled = root.join("shader-replace");
    if config.paths.shader_replace.as_os_str().is_empty()
        && !audit.is_source_tree
        && dir == bundled
        && !dir.join(".vodka-build").is_dir()
    {
        let issue = match bundled_fingerprint(&dir) {
            Ok(hash) if hash == SHADER_PACK_SHA256 => {
                if let Some(retired) = SHIPPED_SHADERS.iter().find(|name| {
                    RELEASE_SHADERS.binary_search(name).is_err() && dir.join(name).is_file()
                }) {
                    check.status = Status::Warn;
                    check.detail = format!(
                        "Retired shader file {retired} found. Restore shader-replace from the matching release."
                    );
                }
                return check;
            }
            Ok(_) => "One or more files differ from the bundled shader pack.".to_owned(),
            Err(error) => format!("Cannot verify the bundled shader pack ({error})."),
        };
        check.status = Status::Bad;
        check.fix = None;
        check.detail =
            format!("{issue} Restore the entire shader-replace folder from the matching release.");
    }
    check
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Ok,
    Warn,
    Bad,
    Info,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub id: &'static str,
    pub title: &'static str,
    pub status: Status,
    pub detail: String,
    /// Label of the button that fixes it, when it can be fixed from here.
    pub fix: Option<&'static str>,
    /// The fix asks for administrator rights (one UAC prompt).
    pub admin: bool,
    /// The fix takes effect after a restart of Windows.
    pub reboot: bool,
    /// The id to pass to [`apply`] when it is not the check's own id (a
    /// check whose button does different things in different states).
    pub action: Option<&'static str>,
}

impl Check {
    fn new(
        id: &'static str,
        title: &'static str,
        status: Status,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            id,
            title,
            status,
            detail: detail.into(),
            fix: None,
            admin: false,
            reboot: false,
            action: None,
        }
    }
    fn fix(mut self, label: &'static str, admin: bool, reboot: bool) -> Self {
        if self.status != Status::Ok {
            self.fix = Some(label);
            self.admin = admin;
            self.reboot = reboot;
        }
        self
    }
}

/// Recommended console profile and texture detail for a card with
/// `vram_gb` GB: Series S up to 10 GB, textures two levels down up to 6 GB
/// (suggested, never forced: the Setup tab applies it on request).
pub fn recommended_preset(vram_gb: f64) -> Option<(&'static str, &'static str)> {
    if vram_gb <= 0.0 {
        None
    } else if vram_gb < 7.0 {
        Some(("series-s", "2 levels down"))
    } else if vram_gb < 11.0 {
        Some(("series-s", "default"))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Small Windows readers, through the tools every Windows has (reg, tasklist).
// ---------------------------------------------------------------------------

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = command(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The data of value `name` under `key` as `reg query` prints it.
fn reg_value(key: &str, name: &str) -> Option<String> {
    let text = run("reg.exe", &["query", key, "/v", name])?;
    parse_reg_value(&text, name)
}

fn parse_reg_value(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim();
        let rest = line.strip_prefix(name)?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let rest = rest.trim_start();
        // An empty value has nothing after its type.
        let (kind, data) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        kind.starts_with("REG_").then(|| data.trim().to_owned())
    })
}

/// Lower-case image names of the running processes.
fn processes() -> Vec<String> {
    run("tasklist.exe", &["/FO", "CSV", "/NH"])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix('"')?
                .split('"')
                .next()
                .map(str::to_ascii_lowercase)
        })
        .collect()
}

/// Standard base64 of `bytes`.
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | (u32::from(b) << (16 - 8 * i)));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ABC[((n >> (18 - 6 * i)) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

/// A PowerShell expression for the string `text`, carried as base64 data so
/// no character of it (quotes, typographic quotes, `$`) is read as script.
fn ps_string(text: &str) -> String {
    format!(
        "[System.Text.Encoding]::UTF8.GetString([System.Convert]::FromBase64String('{}'))",
        base64(text.as_bytes())
    )
}

/// Runs `script` in an elevated PowerShell (one UAC prompt) and waits for it.
/// A declined prompt (Start-Process fails, no process) exits 1223
/// (ERROR_CANCELLED), not `exit $null`, which is 0.
fn elevated_powershell(script: &str) -> Result<()> {
    // The script travels as `-EncodedCommand` (base64 of UTF-16LE), so nothing
    // in it can close the quoted argument list around it.
    let utf16: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let encoded = base64(&utf16);
    let outer = format!(
        "try {{ $p = Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop -ArgumentList '-NoProfile','-NonInteractive','-EncodedCommand','{encoded}' }} catch {{ exit 1223 }}; if (-not $p) {{ exit 1223 }}; exit $p.ExitCode"
    );
    let status = command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &outer,
        ])
        .status()
        .context("Starting PowerShell")?;
    if !status.success() {
        bail!("The change was not made (administrator approval canceled or failed).");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Hardware facts
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Facts {
    gpu: String,
    vendor: u32,
    vram_gb: f64,
    /// NVIDIA's driver version (e.g. 572.16), from the user-mode driver version.
    nvidia_driver: Option<(u32, u32)>,
    /// Hardware (non-software) adapters.
    adapters: usize,
    /// Live scheduling state of the card PC Setup shows (#3192: the
    /// registry names the setting, WDDM 2.7 caps name the card's actual
    /// state — Windows can hold one enabled while the card sits on the
    /// other until the next reboot).
    #[cfg(windows)]
    hags: Hags,
    /// The high-performance GPU's `D3D12_RAYTRACING_TIER` (0 none, 10 tier
    /// 1.0, 11 tier 1.1), when a D3D12 device could be made on it.
    raytracing_tier: Option<i32>,
    ram_gb: f64,
}

#[cfg(windows)]
fn facts() -> Facts {
    use windows::Win32::{
        Graphics::Dxgi::{
            CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
            IDXGIAdapter1, IDXGIDevice, IDXGIFactory1, IDXGIFactory6,
        },
        System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    };
    use windows::core::Interface;
    let mut facts = Facts::default();
    // SAFETY: plain DXGI queries; the descriptors are filled by DXGI.
    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let mut adapters: Vec<IDXGIAdapter1> = Vec::new();
            if let Ok(f6) = factory.cast::<IDXGIFactory6>() {
                let mut i = 0;
                while let Ok(a) = f6.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                    i,
                    DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                ) {
                    adapters.push(a);
                    i += 1;
                }
            } else {
                let mut i = 0;
                while let Ok(a) = factory.EnumAdapters1(i) {
                    adapters.push(a);
                    i += 1;
                }
            }
            let hardware: Vec<_> = adapters
                .into_iter()
                .filter_map(|a| a.GetDesc1().ok().map(|d| (a, d)))
                .filter(|(_, d)| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
                // Real GPUs only: virtual display adapters (Parsec, remote
                // desktop) have no video memory and are no choice for a game.
                .filter(|(_, d)| {
                    d.DedicatedVideoMemory > 0 || matches!(d.VendorId, 0x10de | 0x1002 | 0x8086)
                })
                .collect();
            facts.adapters = hardware.len();
            if let Some((adapter, desc)) = hardware.first() {
                facts.gpu = String::from_utf16_lossy(&desc.Description)
                    .trim_end_matches('\0')
                    .to_owned();
                facts.vendor = desc.VendorId;
                facts.vram_gb = desc.DedicatedVideoMemory as f64 / (1u64 << 30) as f64;
                facts.raytracing_tier = raytracing_tier(adapter);
                if desc.VendorId == 0x10de
                    && let Ok(umd) = adapter.CheckInterfaceSupport(&IDXGIDevice::IID)
                {
                    facts.nvidia_driver = Some(nvidia_version(umd as u64));
                }
                if desc.VendorId == 0x10de {
                    facts.hags = live_hags(desc.AdapterLuid);
                }
            }
        }
        let mut memory = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut memory).is_ok() {
            facts.ram_gb = memory.ullTotalPhys as f64 / (1u64 << 30) as f64;
        }
    }
    facts
}

/// The ray-tracing tier of `adapter`, asked as the engine asks it
/// (`larp_gpu::rt`): `CheckFeatureSupport(D3D12_OPTIONS5)` on a device made
/// at feature level 12.0 for the query alone and dropped after it.
#[cfg(windows)]
fn raytracing_tier(adapter: &windows::Win32::Graphics::Dxgi::IDXGIAdapter1) -> Option<i32> {
    use windows::Win32::Graphics::{
        Direct3D::D3D_FEATURE_LEVEL_12_0,
        Direct3D12::{
            D3D12_FEATURE_D3D12_OPTIONS5, D3D12_FEATURE_DATA_D3D12_OPTIONS5, D3D12CreateDevice,
            ID3D12Device,
        },
    };
    let mut device: Option<ID3D12Device> = None;
    let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS5::default();
    // SAFETY: a device made on a live adapter, and a plain query into a
    // struct of its size.
    unsafe {
        D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_12_0, &mut device).ok()?;
        device?
            .CheckFeatureSupport(
                D3D12_FEATURE_D3D12_OPTIONS5,
                (&raw mut options).cast(),
                size_of_val(&options) as u32,
            )
            .ok()?;
    }
    Some(options.RaytracingTier.0)
}

#[cfg(not(windows))]
fn facts() -> Facts {
    Facts::default()
}

/// NVIDIA's version from the user-mode driver version `a.b.c.d` (e.g.
/// 32.0.15.7216 → 572.16): the last digit of `c` and the four of `d`.
fn nvidia_version(umd: u64) -> (u32, u32) {
    let c = ((umd >> 16) & 0xffff) as u32;
    let d = (umd & 0xffff) as u32;
    let joined = (c % 10) * 10000 + d;
    (joined / 100, joined % 100)
}

/// The oldest NVIDIA driver the Setup tab is happy with.
const MIN_NVIDIA_DRIVER: (u32, u32) = (572, 16);

/// `D3D12_RAYTRACING_TIER_1_1`, the tier host ray tracing needs (inline ray
/// queries): below it the engine makes no ray-tracing structures
/// (`larp_gpu::rt`), and what the title's rays light stays dark.
const RAYTRACING_TIER_1_1: i32 = 11;
/// `D3D12_RAYTRACING_TIER_1_0`: DXR without inline ray queries.
const RAYTRACING_TIER_1_0: i32 = 10;

// ---------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------

const MEMORY_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
#[cfg(windows)]
const GPU_PREFS_SUBKEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

/// How the pagefile is set, from the `PagingFiles` value.
#[derive(Debug, PartialEq)]
enum Pagefile {
    None,
    /// System managed (on some drive, or on all of them).
    Managed,
    /// Combined configured maximum of distinct fixed pagefiles in MB.
    Custom(u64),
}

// Parse sizes from the right so spaces in the path do not affect its identity.
fn fixed_pagefile(entry: &str) -> Option<(&str, u64)> {
    let entry = entry.trim_start_matches(r"\??\");
    if entry.starts_with('?') {
        return None;
    }
    let (prefix, maximum) = entry.rsplit_once(char::is_whitespace)?;
    let maximum = maximum.parse::<u64>().ok()?;
    let prefix = prefix.trim_end();
    let (path, initial) = prefix
        .rsplit_once(char::is_whitespace)
        .and_then(|(path, size)| size.parse::<u64>().ok().map(|n| (path.trim_end(), n)))
        .unwrap_or((prefix, 0));
    (initial != 0 || maximum != 0).then_some((path, maximum))
}

fn parse_pagefile(data: &str) -> Pagefile {
    let mut limits = std::collections::BTreeMap::new();
    for entry in data.split("\\0").map(str::trim).filter(|e| !e.is_empty()) {
        let Some((path, maximum)) = fixed_pagefile(entry) else {
            return Pagefile::Managed;
        };
        let limit = limits.entry(path.to_ascii_lowercase()).or_insert(0);
        *limit = maximum.max(*limit);
    }
    if limits.is_empty() {
        Pagefile::None
    } else {
        Pagefile::Custom(limits.into_values().fold(0, u64::saturating_add))
    }
}

fn extract_drive(entry: &str) -> Option<String> {
    let trimmed = entry.trim().trim_start_matches(r"\??\");
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        Some(format!("{}:", (bytes[0] as char).to_ascii_uppercase()))
    } else {
        None
    }
}

/// Drives that have a system-managed pagefile according to `PagingFiles` (and
/// `ExistingPageFiles` when `PagingFiles` uses `?:\pagefile.sys`), falling back
/// to `sys_drive` when no explicit drive letter is present (#236).
fn managed_pagefile_drives(
    paging_files: &str,
    existing: Option<&str>,
    sys_drive: &str,
) -> Vec<String> {
    let mut drives = Vec::new();
    let mut saw_auto = false;
    for entry in paging_files
        .split("\\0")
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        if fixed_pagefile(entry).is_some() {
            continue;
        }
        if entry.trim_start_matches(r"\??\").starts_with('?') {
            saw_auto = true;
        } else if let Some(d) = extract_drive(entry)
            && !drives.contains(&d)
        {
            drives.push(d);
        }
    }
    if saw_auto && let Some(existing) = existing {
        for entry in existing
            .split("\\0")
            .map(str::trim)
            .filter(|e| !e.is_empty())
        {
            if let Some(d) = extract_drive(entry)
                && !drives.contains(&d)
            {
                drives.push(d);
            }
        }
    }
    if drives.is_empty() {
        drives.push(extract_drive(sys_drive).unwrap_or_else(|| "C:".to_owned()));
    }
    drives
}

fn check_pagefile(facts: &Facts) -> Check {
    let title = "Windows pagefile";
    let raw = reg_value(MEMORY_KEY, "PagingFiles");
    let state = raw.as_deref().map(parse_pagefile);
    let ram_mb = (facts.ram_gb.max(0.0) * 1024.0) as u64;
    let min_commit_mb: u64 = 36 * 1024;
    let wanted_mb = min_commit_mb.saturating_sub(ram_mb).max(16 * 1024);
    let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    match state {
        Some(Pagefile::Managed) => {
            let existing = reg_value(MEMORY_KEY, "ExistingPageFiles");
            let drives = managed_pagefile_drives(raw.as_deref().unwrap_or(""), existing.as_deref(), &sys_drive);
            let best = drives
                .iter()
                .filter_map(|d| free_gb(Path::new(&format!("{d}\\"))).map(|free| (d.as_str(), free)))
                .max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((drive, free)) = best
                && free < 20.0
            {
                Check::new(
                    "pagefile",
                    title,
                    Status::Warn,
                    format!(
                        "System managed, but only {free:.1} GB free on {drive} — Windows needs ~20 GB free to grow the pagefile or the game can crash with os error 1455."
                    ),
                )
            } else {
                Check::new("pagefile", title, Status::Ok, "System managed: Windows grows it when the game needs more memory.")
            }
        }
        Some(Pagefile::Custom(mb)) if mb >= wanted_mb => {
            Check::new("pagefile", title, Status::Ok, format!("Custom, up to {} GB.", mb / 1024))
        }
        Some(Pagefile::Custom(mb)) => Check::new(
            "pagefile",
            title,
            Status::Bad,
            format!(
                "Custom and small (up to {} GB; commit limit ~{} GB). The game and shader compiler can crash with os error 1455 / 0xC0000409 when commit runs out.",
                mb / 1024,
                (ram_mb + mb) / 1024
            ),
        )
        .fix("Set to System Managed", true, true),
        Some(Pagefile::None) => Check::new("pagefile", title, Status::Bad, "Turned off. The game needs one: crashes with os error 1455 are likely.")
            .fix("Set to System Managed", true, true),
        None => Check::new("pagefile", title, Status::Info, "Could not be read."),
    }
}

fn check_gpu(facts: &Facts) -> Check {
    let title = "Graphics card";
    if facts.gpu.is_empty() {
        return Check::new("gpu", title, Status::Info, "Could not be read.");
    }
    let vram = format!("{} · {:.0} GB VRAM", facts.gpu, facts.vram_gb);
    match facts.vendor {
        0x10de => Check::new("gpu", title, Status::Ok, vram),
        0x1002 => Check::new(
            "gpu",
            title,
            Status::Info,
            format!("{vram} · AMD Radeon (Experimental)"),
        ),
        _ => Check::new("gpu", title, Status::Warn, vram),
    }
}

fn check_driver(facts: &Facts) -> Option<Check> {
    let (major, minor) = facts.nvidia_driver?;
    let title = "NVIDIA driver";
    let detail = format!("Version {major}.{minor:02}.");
    Some(if (major, minor) >= MIN_NVIDIA_DRIVER {
        Check::new("driver", title, Status::Ok, detail)
    } else {
        Check::new(
            "driver",
            title,
            Status::Warn,
            format!("{detail} Older than {}.{:02}: update for DLSS 4 / Frame Generation and fewer driver resets.", MIN_NVIDIA_DRIVER.0, MIN_NVIDIA_DRIVER.1),
        )
        .fix("Get the latest driver", false, false)
    })
}

fn check_raytracing(facts: &Facts) -> Option<Check> {
    if facts.gpu.is_empty() {
        return None;
    }
    let title = "Ray tracing (DXR)";
    // Whole sentences, so the launcher can translate them (`backend-text.ts`).
    Some(match facts.raytracing_tier {
        Some(tier) if tier >= RAYTRACING_TIER_1_1 => Check::new(
            "raytracing",
            title,
            Status::Ok,
            format!(
                "DirectX Raytracing tier {}.{}: supported.",
                tier / 10,
                tier % 10
            ),
        ),
        Some(tier) => Check::new(
            "raytracing",
            title,
            Status::Warn,
            if tier < RAYTRACING_TIER_1_0 {
                "No DirectX Raytracing support. VODKA's ray tracing needs tier 1.1, so this GPU is not supported: shadowed sides of objects and interiors render very dark or black. No setting fixes this; it needs a GPU with DXR 1.1 (a GeForce RTX)."
            } else {
                "DirectX Raytracing tier 1.0 only. VODKA's ray tracing needs tier 1.1, so this GPU is not supported: shadowed sides of objects and interiors render very dark or black. No setting fixes this; it needs a GPU with DXR 1.1 (a GeForce RTX)."
            },
        ),
        None => Check::new("raytracing", title, Status::Info, "Could not be checked."),
    })
}

fn check_preset(facts: &Facts, console: &str, texture: &str) -> Option<Check> {
    let (want_console, want_texture) = recommended_preset(facts.vram_gb)?;
    let title = "Settings for your VRAM";
    let ok = console == want_console && (want_texture == "default" || texture == want_texture);
    let wanted = if want_texture == "default" {
        "Series S".to_owned()
    } else {
        "Series S and Texture Detail −2 levels (fixes textures staying black or blurry on 6 GB cards)".to_owned()
    };
    Some(if ok {
        Check::new(
            "preset",
            title,
            Status::Ok,
            format!(
                "Matches the recommendation for {:.0} GB: {wanted}.",
                facts.vram_gb
            ),
        )
    } else {
        Check::new(
            "preset",
            title,
            Status::Warn,
            format!("Recommended for {:.0} GB: {wanted}.", facts.vram_gb),
        )
        .fix("Apply recommended", false, false)
    })
}

fn check_nvprofile(facts: &Facts, exe: &Path, root: &Path) -> Option<Check> {
    if facts.vendor != 0x10de {
        return None;
    }
    let title = "NVIDIA shader cache profile";
    let code = command(exe)
        .current_dir(root)
        .arg("nvprofile")
        .status()
        .ok()?
        .code();
    Some(match code {
        Some(0) => Check::new("nvprofile", title, Status::Ok, "The driver's shader heap is raised for vodka.exe (fewer 0x887A0005 device resets)."),
        Some(2) => Check::new("nvprofile", title, Status::Warn, "The driver's shader heap is at its default 512 MB: 8 GB cards can hit 0x887A0005 device resets.")
            .fix("Apply NVIDIA profile", true, false),
        _ => Check::new("nvprofile", title, Status::Info, "Could not be checked."),
    })
}

// Registry value names are full executable paths. Let Windows match them
// case-insensitively without a round trip through the console code page.
#[cfg(windows)]
fn gpu_pref_value(exe: &Path) -> Result<String> {
    use windows::Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW},
    };
    use windows::core::HSTRING;

    let key = HSTRING::from(GPU_PREFS_SUBKEY);
    let name = HSTRING::from(exe.as_os_str());
    let mut size = 0u32;
    // SAFETY: both names are NUL-terminated. No data buffer on the size query.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(String::new());
    }
    status.ok()?;
    // Allow room for Windows to terminate a stored string missing its final NUL.
    let mut data = vec![0u16; (size as usize).div_ceil(2) + 1];
    size = u32::try_from(std::mem::size_of_val(data.as_slice()))?;
    // SAFETY: size is the writable byte capacity of the UTF-16 buffer.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .ok()?;
    }
    data.truncate(size as usize / 2);
    Ok(String::from_utf16(&data)?.trim_end_matches('\0').to_owned())
}

#[cfg(not(windows))]
fn gpu_pref_value(_exe: &Path) -> Result<String> {
    bail!("GPU preferences are a Windows setting.")
}

fn gpu_preference(field: &str) -> Option<&str> {
    let (key, value) = field.split_once('=')?;
    key.trim()
        .eq_ignore_ascii_case("GpuPreference")
        .then(|| value.trim())
}

// The same REG_SZ can contain other graphics settings for this executable.
#[cfg(any(windows, test))]
fn high_performance_value(current: &str) -> String {
    let mut value = String::from("GpuPreference=2;");
    for field in current.split(';') {
        if !field.trim().is_empty() && gpu_preference(field).is_none() {
            value.push_str(field);
            value.push(';');
        }
    }
    value
}

#[cfg(windows)]
fn set_gpu_pref_high(exe: &Path) -> Result<()> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
    use windows::core::HSTRING;

    let value = high_performance_value(&gpu_pref_value(exe)?);
    let data: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let size = u32::try_from(std::mem::size_of_val(data.as_slice()))?;
    // SAFETY: names and REG_SZ are NUL-terminated, and size includes the terminator.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(GPU_PREFS_SUBKEY),
            &HSTRING::from(exe.as_os_str()),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            size,
        )
        .ok()?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn set_gpu_pref_high(_exe: &Path) -> Result<()> {
    bail!("GPU preferences are a Windows setting.")
}

fn check_gpu_preference(facts: &Facts, exe: &Path) -> Option<Check> {
    if facts.adapters < 2 {
        return None;
    }
    Some(gpu_pref_check(gpu_pref_value(exe).as_deref().ok()))
}

fn gpu_pref_check(value: Option<&str>) -> Check {
    let title = "GPU used by vodka.exe";
    let Some(value) = value else {
        return Check::new("gpupref", title, Status::Info, "Could not be checked.");
    };
    if value.split(';').find_map(gpu_preference) == Some("2") {
        Check::new("gpupref", title, Status::Ok, "Set to High performance.")
    } else {
        Check::new(
            "gpupref",
            title,
            Status::Warn,
            "This PC has more than one GPU. Windows may run the game on the integrated one (very slow, or 0xC0000409 crashes).",
        )
        .fix("Use High performance GPU", false, false)
    }
}

#[cfg(windows)]
fn hw_sch_mode() -> Option<u32> {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;

    let mut data = 0u32;
    let mut size = std::mem::size_of_val(&data) as u32;
    // SAFETY: the requested type and the buffer are both one DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers"),
            w!("HwSchMode"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut data).cast()),
            Some(&mut size),
        )
    };
    (status.is_ok() && size == 4).then_some(data)
}

#[cfg(not(windows))]
fn hw_sch_mode() -> Option<u32> {
    None
}

/// The card's own hardware-scheduling state, asked of the driver's WDDM
/// 2.7 caps rather than the registry's intent (#3192).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Hags {
    #[default]
    Unavailable,
    Unsupported,
    Disabled,
    Enabled,
}

#[cfg(windows)]
fn live_hags(luid: windows::Win32::Foundation::LUID) -> Hags {
    use windows::Wdk::Graphics::Direct3D::{
        D3DKMTCloseAdapter, D3DKMTOpenAdapterFromLuid, D3DKMTQueryAdapterInfo,
    };
    // SAFETY: each synchronous call borrows a correctly sized structure. The
    // caps buffer stays alive until the query returns and the handle belongs
    // to this call.
    query_hags(
        luid,
        |open| unsafe { D3DKMTOpenAdapterFromLuid(open) },
        |query| unsafe { D3DKMTQueryAdapterInfo(query) },
        |close| unsafe { D3DKMTCloseAdapter(close) },
    )
}

fn query_hags(
    luid: windows::Win32::Foundation::LUID,
    open: impl FnOnce(
        &mut windows::Wdk::Graphics::Direct3D::D3DKMT_OPENADAPTERFROMLUID,
    ) -> windows::Win32::Foundation::NTSTATUS,
    query: impl FnOnce(
        &mut windows::Wdk::Graphics::Direct3D::D3DKMT_QUERYADAPTERINFO,
    ) -> windows::Win32::Foundation::NTSTATUS,
    close: impl FnOnce(
        &windows::Wdk::Graphics::Direct3D::D3DKMT_CLOSEADAPTER,
    ) -> windows::Win32::Foundation::NTSTATUS,
) -> Hags {
    let mut adapter = windows::Wdk::Graphics::Direct3D::D3DKMT_OPENADAPTERFROMLUID {
        AdapterLuid: luid,
        hAdapter: 0,
    };
    if open(&mut adapter).is_err() {
        return Hags::Unavailable;
    }
    let mut caps = windows::Wdk::Graphics::Direct3D::D3DKMT_WDDM_2_7_CAPS::default();
    let status = query(
        &mut windows::Wdk::Graphics::Direct3D::D3DKMT_QUERYADAPTERINFO {
            hAdapter: adapter.hAdapter,
            Type: windows::Wdk::Graphics::Direct3D::KMTQAITYPE_WDDM_2_7_CAPS,
            pPrivateDriverData: (&raw mut caps).cast(),
            PrivateDriverDataSize: std::mem::size_of_val(&caps) as u32,
        },
    );
    let _ = close(&windows::Wdk::Graphics::Direct3D::D3DKMT_CLOSEADAPTER {
        hAdapter: adapter.hAdapter,
    });
    if status.is_err() {
        return Hags::Unavailable;
    }
    // SAFETY: Value views the initialized WDDM 2.7 bitfield as a DWORD.
    let value = unsafe { caps.Anonymous.Value };
    match value & 0b11 {
        0b11 => Hags::Enabled,  // HwSchSupported and HwSchEnabled
        0b01 => Hags::Disabled, // HwSchSupported only
        _ => Hags::Unsupported,
    }
}

fn check_hags(facts: &Facts) -> Option<Check> {
    #[cfg(windows)]
    {
        (facts.vendor == 0x10de).then(|| hags_status(facts.hags, hw_sch_mode()))
    }
    #[cfg(not(windows))]
    {
        (facts.vendor == 0x10de).then(|| hags_check(hw_sch_mode()))
    }
}

const HAGS_TITLE: &str = "Hardware-accelerated GPU scheduling";

pub(crate) fn hags_status(live: Hags, mode: Option<u32>) -> Check {
    let title = HAGS_TITLE;
    match (live, mode) {
        (Hags::Enabled, _) => Check::new(
            "hags",
            title,
            Status::Ok,
            "On (needed for DLSS Frame Generation).",
        ),
        (Hags::Unsupported, _) => Check::new(
            "hags",
            title,
            Status::Info,
            "The graphics card shown here does not support hardware scheduling.",
        ),
        (Hags::Disabled, Some(2)) => Check::new(
            "hags",
            title,
            Status::Warn,
            "Enabled in Windows settings but still inactive on this card. You may need to restart Windows.",
        ),
        (Hags::Disabled, _) => Check::new(
            "hags",
            title,
            Status::Warn,
            "Off: DLSS Frame Generation cannot run without it.",
        )
        .fix("Turn on", true, true),
        (Hags::Unavailable, mode) => hags_check(mode),
    }
}

fn hags_check(mode: Option<u32>) -> Check {
    let title = HAGS_TITLE;
    match mode {
        Some(2) => Check::new(
            "hags",
            title,
            Status::Ok,
            "Enabled in Windows settings. The current state could not be checked.",
        ),
        Some(1) => Check::new(
            "hags",
            title,
            Status::Warn,
            "Disabled in Windows settings. The current state could not be checked.",
        )
        .fix("Turn on", true, true),
        // A missing override, an unknown mode or a failed read cannot establish Off (#269).
        _ => Check::new("hags", title, Status::Info, "Could not be checked."),
    }
}

/// Files of the game dump whose absence the title asserts on.
const GAME_FILES: &[(&str, &str)] = &[
    (
        "appdata0.rpf",
        "appdata0.rpf next to game_scarlett_master.exe",
    ),
    (
        r"data\ttdb\graphics\ttdb_graphics.ttpf",
        r"data\ttdb\graphics\ttdb_graphics.ttpf",
    ),
];

fn check_game_files(game_dir: &Path) -> Check {
    use crate::config::GAME_EXE;
    use std::io::Read;

    let title = "Game files";
    if game_dir.as_os_str().is_empty() {
        return Check::new(
            "gamefiles",
            title,
            Status::Info,
            "Choose the game folder in Settings → Game & Paths first.",
        );
    }
    // Basic DOS header sanity check only. It does not identify supported builds.
    let mut header = [0; 64];
    if fs::File::open(game_dir.join(GAME_EXE))
        .and_then(|mut f| f.read_exact(&mut header))
        .is_err()
        || !header.starts_with(b"MZ")
    {
        return Check::new(
            "gamefiles",
            title,
            Status::Bad,
            format!(
                "Could not read a valid header from {GAME_EXE}. Check the game folder and verify the executable."
            ),
        );
    }
    let missing: Vec<&str> = GAME_FILES
        .iter()
        .filter(|(p, _)| {
            !game_dir
                .join(p)
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() > 0)
        })
        .map(|(_, l)| *l)
        .collect();
    if missing.is_empty() {
        Check::new(
            "gamefiles",
            title,
            Status::Ok,
            "The files the game checks at start are there.",
        )
    } else {
        Check::new(
            "gamefiles",
            title,
            Status::Bad,
            format!(
                "Missing or empty: {}. Re-copy your game dump.",
                missing.join(", ")
            ),
        )
    }
}

/// Summary of files inside `shader-replace/` compared against VODKA's own shipped list.
#[derive(Debug, Default)]
pub struct ShaderPackAudit {
    pub vodka_files: usize,
    release_files: usize,
    /// Shader files and pack markers that are not VODKA's (see [`release_shader_name`]).
    pub foreign_files: Vec<PathBuf>,
    pub foreign_dxil: usize,
    pub has_victory_marker: bool,
    pub is_source_tree: bool,
}

/// Resolves the active `shader-replace` directory the same way `process.rs` does.
pub fn resolve_shader_replace_dir(config: &Config, root: &Path) -> Option<PathBuf> {
    if !config.paths.shader_replace.as_os_str().is_empty() {
        return config
            .paths
            .shader_replace
            .is_dir()
            .then(|| config.paths.shader_replace.clone());
    }
    let source_shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/replace");
    [root.join("shader-replace"), source_shaders]
        .into_iter()
        .find(|p| p.is_dir())
}

/// Match the shader filenames packaged by scripts/build-release.ps1.
/// Common filename grammar shared by the audit and the updater. Only the
/// updater accepts future sidecar types; the release audit stays closed.
pub(crate) fn shader_extension(name: &str) -> Option<&str> {
    let mut parts = name.split('.');
    let hash = parts.next()?;
    if hash.len() != 16
        || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        || !matches!(parts.next()?, "compute" | "pixel" | "vertex" | "mesh")
    {
        return None;
    }
    let ext = parts.next()?;
    parts.next().is_none().then_some(ext)
}

pub(crate) fn release_shader_name(name: &str) -> bool {
    matches!(
        shader_extension(name),
        Some("dxil" | "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs")
    )
}

/// Audits `dir` for foreign shader-pack files (e.g. Victory/ReVictory or LarpCity packs
/// mixed into VODKA's `shader-replace/`).
pub fn audit_shader_replace(dir: &Path) -> ShaderPackAudit {
    let mut audit = ShaderPackAudit::default();
    let Ok(entries) = fs::read_dir(dir) else {
        return audit;
    };
    let files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    // Dev checkouts pointing directly at `shaders/replace` contain `.hlsl` sources.
    if files.iter().any(|p| {
        p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("hlsl"))
    }) {
        audit.is_source_tree = true;
        audit.vodka_files = files.len();
        return audit;
    }
    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if SHIPPED_SHADERS.binary_search(&lower.as_str()).is_ok() {
            audit.vodka_files += 1;
            if RELEASE_SHADERS.binary_search(&name).is_ok() {
                audit.release_files += 1;
            }
        } else if lower == ".shader-pack-version" || release_shader_name(&lower) {
            if lower == ".shader-pack-version" {
                audit.has_victory_marker = true;
            }
            if lower.ends_with(".dxil") {
                audit.foreign_dxil += 1;
            }
            audit.foreign_files.push(path);
        }
    }
    audit.foreign_files.sort();
    audit
}

/// Programs that remap controllers (and can swap or double buttons) and
/// overlays that hook the game's presentation.
const REMAPPERS: &[(&str, &str)] = &[
    ("ds4windows.exe", "DS4Windows"),
    ("dsx.exe", "DSX"),
    ("rewasd.exe", "reWASD"),
    ("rewasdengine.exe", "reWASD"),
    ("x360ce.exe", "x360ce"),
    ("joytokey.exe", "JoyToKey"),
    ("antimicrox.exe", "AntiMicroX"),
];
const OVERLAYS: &[(&str, &str)] = &[
    ("rtss.exe", "RivaTuner Statistics Server"),
    ("msiafterburner.exe", "MSI Afterburner"),
];

fn running(list: &[(&str, &'static str)], procs: &[String]) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = list
        .iter()
        .filter(|(exe, _)| procs.iter().any(|p| p == exe))
        .map(|(_, n)| *n)
        .collect();
    found.dedup();
    found
}

fn check_controllers(procs: &[String]) -> Check {
    let title = "Controller remappers";
    let found = running(REMAPPERS, procs);
    if found.is_empty() {
        Check::new(
            "remappers",
            title,
            Status::Ok,
            "None running. If buttons still feel swapped, turn off Steam Input for VODKA (when added to Steam) and the controller's own remap app (e.g. SCUF).",
        )
    } else {
        Check::new(
            "remappers",
            title,
            Status::Warn,
            format!(
                "{} running: it can swap triggers and bumpers or send each button twice. Close it while playing (VODKA reads Xbox, PlayStation and most pads directly).",
                found.join(", ")
            ),
        )
    }
}

fn check_overlays(procs: &[String]) -> Option<Check> {
    let found = running(OVERLAYS, procs);
    (!found.is_empty()).then(|| {
        Check::new(
            "overlays",
            "Overlays",
            Status::Warn,
            format!("{} running: its overlay can crash Frame Generation or cost frames. Close it if you have problems.", found.join(", ")),
        )
    })
}

#[cfg(windows)]
fn free_gb(path: &Path) -> Option<f64> {
    let drive = path
        .components()
        .next()?
        .as_os_str()
        .to_string_lossy()
        .into_owned();
    let text = run(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("(Get-PSDrive '{}').Free", drive.trim_end_matches(':')),
        ],
    )?;
    text.trim()
        .parse::<f64>()
        .ok()
        .map(|b| b / (1u64 << 30) as f64)
}

#[cfg(not(windows))]
fn free_gb(_path: &Path) -> Option<f64> {
    None
}

fn check_memory(facts: &Facts, cache_dir: &Path) -> Check {
    let title = "Memory and disk";
    let mut notes = Vec::new();
    let mut status = Status::Ok;
    if facts.ram_gb > 0.0 {
        if facts.ram_gb < 15.0 {
            status = Status::Warn;
            notes.push(format!("{:.0} GB RAM: 16 GB or more is needed; keep the pagefile System Managed and close other apps.", facts.ram_gb));
        } else {
            notes.push(format!("{:.0} GB RAM.", facts.ram_gb));
        }
    }
    if let Some(free) = (!cache_dir.as_os_str().is_empty())
        .then(|| free_gb(cache_dir))
        .flatten()
    {
        if free < 20.0 {
            status = Status::Warn;
            notes.push(format!(
                "Only {free:.0} GB free on the shader cache drive: keep at least 20 GB free."
            ));
        } else {
            notes.push(format!("{free:.0} GB free on the shader cache drive."));
        }
    }
    Check::new("memory", title, status, notes.join(" "))
}

// Setup can fall back to the launcher directory for unrelated checks. Having
// a root directory therefore says nothing about whether the runner is valid.
fn setup_runner(exe: &Path) -> Result<&Path> {
    crate::config::validate_path("larpExe", exe)?;
    Ok(exe)
}

/// What Windows Defender says about the shader cache folder.
#[derive(Debug, PartialEq, Eq)]
enum Defender {
    /// Real-time protection is off, or another antivirus is in charge.
    Inactive,
    /// The cache folder is in Defender's exclusions.
    Excluded,
    /// Defender scans it.
    Scanned,
    /// Defender is on, but only administrators may list exclusions.
    Unknown,
}

/// Reads Defender's state with one unelevated PowerShell: `rtp=`/`mode=`
/// lines from `Get-MpComputerStatus`, then one `excl=` line per excluded path
/// (`excl=N/A: Must be an administrator…` when not elevated, `excl=N/A` when
/// the preferences cannot be read at all).
fn defender_state(cache_dir: &Path) -> Defender {
    // UTF-8 output: `run` decodes it as UTF-8, and the console code page would
    // garble paths with non-ASCII user names. No double quotes: they would
    // need escaping on the command line.
    let script = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
                  try { $s = Get-MpComputerStatus -ErrorAction Stop; 'rtp=' + $s.RealTimeProtectionEnabled; 'mode=' + $s.AMRunningMode } catch { 'rtp=none' }; \
                  try { (Get-MpPreference -ErrorAction Stop).ExclusionPath | ForEach-Object { 'excl=' + $_ } } catch { 'excl=N/A' }";
    let text = run(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
    .unwrap_or_default();
    parse_defender(&text, cache_dir)
}

/// `p` as one canonical Windows spelling, case kept: backslashes, no device
/// prefix (`\\?\`, `\\.\`), no empty or `.` components, no trailing dots or
/// spaces on a component (Windows ignores them) and no trailing slash, except
/// a drive root's (`D:\`). `None` when it is no full path (relative, `..`).
fn clean_dir(p: &str) -> Option<String> {
    let p = p.trim().replace('/', "\\");
    let upper = p.to_ascii_uppercase();
    let (unc, rest) = if upper.starts_with(r"\\?\UNC\") {
        (true, &p[8..])
    } else if upper.starts_with(r"\\?\") || upper.starts_with(r"\\.\") {
        (false, &p[4..])
    } else if let Some(rest) = p.strip_prefix(r"\\") {
        (true, rest)
    } else {
        (false, p.as_str())
    };
    let mut parts = Vec::new();
    for part in rest.split('\\').filter(|s| !s.is_empty()) {
        match part {
            "." => continue,
            ".." => return None,
            _ => {}
        }
        let part = part.trim_end_matches(['.', ' ']);
        if part.is_empty() {
            return None;
        }
        parts.push(part);
    }
    if unc {
        return (!parts.is_empty()).then(|| format!(r"\\{}", parts.join("\\")));
    }
    let drive = parts.first()?;
    if !(drive.len() == 2
        && drive.as_bytes()[0].is_ascii_alphabetic()
        && drive.as_bytes()[1] == b':')
    {
        return None;
    }
    Some(if parts.len() == 1 {
        format!(r"{drive}\")
    } else {
        parts.join("\\")
    })
}

/// The key two Windows paths compare by: cleaned (or just trimmed when
/// unclean), without case and without a trailing slash.
fn dir_key(p: &str) -> String {
    clean_dir(p)
        .unwrap_or_else(|| p.trim().replace('/', "\\"))
        .trim_end_matches('\\')
        .to_lowercase()
}

/// Windows paths compare without case and with any spelling of the slashes.
fn same_dir(a: &str, b: &str) -> bool {
    dir_key(a) == dir_key(b)
}

/// Folders a Defender exclusion must never cover, from the environment:
/// profile, AppData, Windows, Program Files and where downloads land, each
/// also resolved (junctions, short names) when it exists.
fn protected_dirs() -> Vec<String> {
    let mut dirs: Vec<String> = [
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "ProgramData",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "SystemRoot",
        "PUBLIC",
        "TEMP",
        "OneDrive",
    ]
    .iter()
    .filter_map(|v| std::env::var(v).ok())
    .collect();
    if let Ok(home) = std::env::var("USERPROFILE") {
        dirs.extend(["Desktop", "Documents", "Downloads"].map(|d| format!("{home}\\{d}")));
    }
    dirs.extend(known_folders());
    let resolved: Vec<String> = dirs
        .iter()
        .filter_map(|d| fs::canonicalize(d).ok())
        .map(|c| c.to_string_lossy().into_owned())
        .collect();
    dirs.extend(resolved);
    dirs
}

/// Folders nothing below may be excluded either: Windows and Program Files
/// hold programs (unlike AppData and ProgramData, where per-app caches live).
fn system_dirs() -> Vec<String> {
    let mut dirs: Vec<String> = [
        "SystemRoot",
        "windir",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
    ]
    .iter()
    .filter_map(|v| std::env::var(v).ok())
    .collect();
    let resolved: Vec<String> = dirs
        .iter()
        .filter_map(|d| fs::canonicalize(d).ok())
        .map(|c| c.to_string_lossy().into_owned())
        .collect();
    dirs.extend(resolved);
    dirs
}

/// Where Windows keeps the user's Desktop, Documents, Pictures, Music,
/// Videos and Downloads now: each can be moved (e.g. to `D:\Downloads`)
/// without a link at its old place. Asked of Windows itself (the shell's
/// known folders), one per line.
fn known_folders() -> Vec<String> {
    // No double quotes: they would need escaping on the command line.
    let script = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
                  foreach ($f in 'Desktop','MyDocuments','MyPictures','MyMusic','MyVideos') { [Environment]::GetFolderPath($f) }; \
                  try { (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path } catch {}";
    run(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
    .unwrap_or_default()
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .map(str::to_owned)
    .collect()
}

/// Characters Defender reads as wildcards (`*`, `?`) or variables (`%`) in
/// an exclusion path, and others no folder name has.
const NOT_IN_EXCLUSION: &[char] = &['*', '?', '%', '<', '>', '|', '"'];

/// Why the cleaned path `dir` is no folder to exclude from Defender: a
/// drive or share root, a folder holding (or being) one of `protected`, or
/// one inside `system`.
fn too_broad_for_exclusion(
    dir: &str,
    protected: &[String],
    system: &[String],
) -> Option<&'static str> {
    let d = dir_key(dir);
    let unc = d.starts_with(r"\\");
    let is_drive = d.len() == 2 && d.ends_with(':');
    if is_drive || (unc && d[2..].split('\\').count() <= 2) {
        return Some("it is a whole drive");
    }
    let covers = |p: &String| {
        let p = dir_key(p);
        !p.is_empty() && (p == d || p.starts_with(&format!("{d}\\")))
    };
    if protected.iter().any(covers) {
        return Some("it is (or contains) a Windows, profile or download folder");
    }
    let inside = |p: &String| {
        let p = dir_key(p);
        !p.is_empty() && (p == d || d.starts_with(&format!("{p}\\")))
    };
    system
        .iter()
        .any(inside)
        .then_some("it is inside the Windows or Program Files folder")
}

/// The folder to exclude for the cache folder `dir`, as Windows resolves it
/// (junctions, short names) when it exists, or the reason not to: the cache
/// folder is user-editable, and an exclusion covers everything below it.
/// Both the spelling given and the resolved folder must pass.
fn exclusion_target(
    dir: &Path,
    protected: &[String],
    system: &[String],
) -> Result<String, &'static str> {
    const WILD: &str = "it contains wildcard or variable characters (* ? %)";
    // Checked after cleaning: the `\\?\` device prefix has a `?` of its own.
    let raw = dir.to_string_lossy();
    let given = match clean_dir(&raw) {
        Some(given) if given.contains(NOT_IN_EXCLUSION) => return Err(WILD),
        Some(given) => given,
        None if raw.contains(NOT_IN_EXCLUSION) => return Err(WILD),
        None => return Err("it is not a full folder path"),
    };
    let resolved = fs::canonicalize(dir)
        .ok()
        .and_then(|c| clean_dir(&c.to_string_lossy()))
        .unwrap_or_else(|| given.clone());
    if resolved.contains(NOT_IN_EXCLUSION) {
        return Err(WILD);
    }
    for path in [&given, &resolved] {
        if let Some(reason) = too_broad_for_exclusion(path, protected, system) {
            return Err(reason);
        }
    }
    Ok(resolved)
}

fn parse_defender(text: &str, cache_dir: &Path) -> Defender {
    let field = |key: &str| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix(key).map(str::trim))
    };
    let active = field("rtp=").is_some_and(|v| v.eq_ignore_ascii_case("true"))
        && field("mode=").is_none_or(|m| m.is_empty() || m.eq_ignore_ascii_case("normal"));
    if !active {
        return Defender::Inactive;
    }
    let dir = cache_dir.to_string_lossy();
    let excluded: Vec<&str> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("excl="))
        .collect();
    if excluded.iter().any(|e| e.starts_with("N/A")) {
        Defender::Unknown
    } else if excluded.iter().any(|e| same_dir(e, &dir)) {
        Defender::Excluded
    } else {
        Defender::Scanned
    }
}

/// Optional: excluding the compiled pipeline cache from real-time scanning,
/// which saves a few percent of CPU while the first start writes ~75,000
/// files. Never part of "apply all": the user decides.
fn check_defender(cache_dir: &Path) -> Option<Check> {
    if cache_dir.as_os_str().is_empty() {
        return None;
    }
    let title = "Defender exclusion (optional)";
    let shown = match exclusion_target(cache_dir, &protected_dirs(), &system_dirs()) {
        Ok(target) => target,
        Err(reason) => {
            return Some(Check::new(
                "defender",
                title,
                Status::Info,
                format!(
                    "Not offered for the shader cache folder {}: {reason}. Set the cache to a folder of its own to use it.",
                    cache_dir.display()
                ),
            ));
        }
    };
    let why = format!(
        "The first start writes about 75,000 small shader files (2.5 GB); Defender scans each one, costing a few percent of CPU while it compiles. Only this folder would be excluded: {shown} (compiled shader data, no programs)."
    );
    match defender_state(Path::new(&shown)) {
        Defender::Inactive => None,
        Defender::Excluded => {
            let mut check = Check::new(
                "defender",
                title,
                Status::Ok,
                format!("Windows Defender skips the shader cache folder ({shown})."),
            );
            check.fix = Some("Remove Defender exclusion");
            check.admin = true;
            check.action = Some("defender-remove");
            Some(check)
        }
        Defender::Scanned => Some(Check {
            action: Some("defender-add"),
            ..Check::new("defender", title, Status::Info, format!("Windows Defender scans the shader cache folder. {why}"))
                .fix("Add Defender exclusion", true, false)
        }),
        Defender::Unknown => Some(Check {
            action: Some("defender-add"),
            ..Check::new(
                "defender",
                title,
                Status::Info,
                format!("{why} (Windows shows exclusions only to administrators, so it may already be added.)"),
            )
            .fix("Add Defender exclusion", true, false)
        }),
    }
}

/// WHEA-Logger events that report CPU or memory hardware errors (fatal
/// machine check 18, corrected machine check 19, corrected memory error 47).
/// Event 17 is left out: it is the generic corrected-error event, mostly
/// PCI Express root port errors, which do not point at CPU or RAM. Unstable
/// CPUs and RAM (overclocks, XMP/EXPO, PBO) crash shader preparation and the
/// game in drivers or ntdll, which looks like a GPU driver or VODKA crash
/// (vodka #3505, via PR #3512, adapted).
const WHEA_IDS: &[u32] = &[18, 19, 47];
pub(crate) const WHEA_DAYS: u64 = 7;

/// Counts WHEA hardware-error events in `wevtutil qe /f:xml` output. The XML
/// form is not localized, unlike the text form.
pub(crate) fn whea_count(xml: &str) -> usize {
    xml.split("<EventID")
        .skip(1)
        .filter_map(|rest| {
            let value = rest.split_once('>')?.1.split_once('<')?.0;
            value.trim().parse::<u32>().ok()
        })
        .filter(|id| WHEA_IDS.contains(id))
        .count()
}

/// WHEA hardware errors in the System log over the last `hours`; `None` when
/// the log could not be read.
pub(crate) fn whea_errors(hours: u64) -> Option<usize> {
    let ids = WHEA_IDS
        .iter()
        .map(|id| format!("EventID={id}"))
        .collect::<Vec<_>>()
        .join(" or ");
    let query = format!(
        "/q:*[System[Provider[@Name='Microsoft-Windows-WHEA-Logger'] and ({ids}) and TimeCreated[timediff(@SystemTime) <= {}]]]",
        hours * 3_600_000
    );
    let out = run(
        "wevtutil.exe",
        &["qe", "System", &query, "/f:xml", "/c:500"],
    )?;
    Some(whea_count(&out))
}

fn whea_check(count: Option<usize>) -> Check {
    let title = "CPU and RAM stability";
    match count {
        Some(0) => Check::new(
            "whea",
            title,
            Status::Ok,
            "No hardware errors logged by Windows in the last 7 days.",
        ),
        Some(n) => Check::new(
            "whea",
            title,
            Status::Warn,
            format!(
                "{n} hardware errors logged by Windows (WHEA-Logger) in the last 7 days. An unstable CPU or RAM (overclock, XMP/EXPO, PBO) causes random crashes, often during shader preparation. Reset the BIOS to defaults or lower the CPU clock before changing drivers."
            ),
        ),
        None => Check::new("whea", title, Status::Info, "Could not be checked."),
    }
}

/// Every check, for the launcher's config and the settings it read.
pub fn run_checks(config: &Config, root: &Path, console: &str, texture: &str) -> Vec<Check> {
    let facts = facts();
    let procs = processes();
    let mut checks = vec![check_gpu(&facts)];
    checks.extend(check_driver(&facts));
    checks.extend(check_raytracing(&facts));
    checks.extend(check_preset(&facts, console, texture));
    checks.push(check_pagefile(&facts));
    if let Ok(exe) = setup_runner(&config.paths.larp_exe) {
        if let Some(reason) = crate::cpu::incompatibility(exe) {
            checks.push(Check::new("cpu", "CPU", Status::Bad, reason));
        } else {
            checks.extend(check_nvprofile(&facts, exe, root));
        }
        checks.extend(check_gpu_preference(&facts, exe));
    }
    checks.extend(check_hags(&facts));
    checks.push(check_game_files(&config.paths.game_dir));
    checks.push(check_shader_replace(config, root));
    checks.push(check_controllers(&procs));
    checks.extend(check_overlays(&procs));
    checks.push(check_memory(&facts, &config.paths.cache_dir));
    checks.extend(check_defender(&config.paths.cache_dir));
    checks.push(whea_check(whea_errors(WHEA_DAYS * 24)));
    checks
}

enum SetupFix<'a> {
    Pagefile,
    Hags,
    NvProfile(&'a Path),
    GpuPref(&'a Path),
    Shaders,
}

// An explicit fix can arrive independently of the last automatic check.
fn setup_fix<'a>(id: &str, exe: &'a Path) -> Result<SetupFix<'a>> {
    match id {
        "pagefile" => Ok(SetupFix::Pagefile),
        "hags" => Ok(SetupFix::Hags),
        "nvprofile" => Ok(SetupFix::NvProfile(setup_runner(exe)?)),
        "gpupref" => Ok(SetupFix::GpuPref(setup_runner(exe)?)),
        "shaders" => Ok(SetupFix::Shaders),
        other => bail!("Nothing to apply for {other}"),
    }
}

/// Applies the system fix of check `id` (the preset is the frontend's).
pub fn apply(id: &str, config: &Config, root: &Path) -> Result<String> {
    // The Defender buttons name their operation: the state may have changed
    // since the check was shown, and both operations are harmless to repeat.
    if id == "defender-add" || id == "defender-remove" {
        let dir = &config.paths.cache_dir;
        if dir.as_os_str().is_empty() {
            bail!("No shader cache folder is set.");
        }
        // The checked, resolved folder is the one changed.
        let target = match exclusion_target(dir, &protected_dirs(), &system_dirs()) {
            Ok(target) => target,
            Err(reason) => bail!(
                "Not changing a Defender exclusion for {}: {reason}.",
                dir.display()
            ),
        };
        // The folder travels as data, never as script source.
        let path = ps_string(&target);
        if id == "defender-remove" {
            elevated_powershell(&format!("Remove-MpPreference -ExclusionPath ({path})"))?;
            return Ok(
                "Defender exclusion removed: Windows Defender scans the shader cache again.".into(),
            );
        }
        elevated_powershell(&format!("Add-MpPreference -ExclusionPath ({path})"))?;
        return Ok("Defender exclusion added for the shader cache folder.".into());
    }
    match setup_fix(id, &config.paths.larp_exe)? {
        SetupFix::Pagefile => {
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            elevated_powershell(&format!(
                "Set-ItemProperty -Path 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Memory Management' -Name PagingFiles -Type MultiString -Value '{drive}\\pagefile.sys 0 0'"
            ))?;
            Ok("Pagefile set to System Managed. Restart Windows to apply it.".into())
        }
        SetupFix::Hags => {
            elevated_powershell(
                "Set-ItemProperty -Path 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers' -Name HwSchMode -Type DWord -Value 2",
            )?;
            Ok(
                "Hardware-accelerated GPU scheduling turned on. Restart Windows to apply it."
                    .into(),
            )
        }
        SetupFix::NvProfile(exe) => {
            if let Some(reason) = crate::cpu::incompatibility(exe) {
                bail!(reason);
            }
            use crate::process::NvProfileAttempt;
            match crate::process::run_nvprofile_elevated(exe, root) {
                NvProfileAttempt::Applied => Ok("NVIDIA shader cache profile applied.".into()),
                NvProfileAttempt::Unavailable => bail!(
                    "The NVIDIA driver settings are unavailable; the shader profile was not applied."
                ),
                NvProfileAttempt::Failed => bail!(
                    "The NVIDIA profile was not applied (administrator approval canceled or failed)."
                ),
            }
        }
        SetupFix::GpuPref(exe) => {
            set_gpu_pref_high(exe).context("Windows refused the GPU preference.")?;
            Ok("vodka.exe now runs on the High performance GPU.".into())
        }
        SetupFix::Shaders => {
            let dir = resolve_shader_replace_dir(config, root)
                .context("Could not find the shader-replace folder to clean.")?;
            let audit = audit_shader_replace(&dir);
            let mut removed = 0usize;
            for file in &audit.foreign_files {
                fs::remove_file(file)
                    .with_context(|| format!("Removing foreign shader file {}", file.display()))?;
                removed += 1;
            }
            if removed == 0 {
                Ok("shader-replace is already clean.".into())
            } else {
                Ok(format!(
                    "Removed {removed} foreign file(s) from shader-replace. Run Prepare Shaders once if needed."
                ))
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Saves from LarpCity
// ---------------------------------------------------------------------------

use crate::save_import::{TITLE, story_slots};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSource {
    /// The `data` folder holding `7952987A\saves`.
    pub data_dir: PathBuf,
    pub label: String,
    pub chosen: bool,
    /// Story save slots (`SARC*`).
    pub slots: usize,
    /// Newest save, seconds since 1970.
    pub newest: u64,
}

/// LarpCity's data folders: `%LOCALAPPDATA%\larp\data`, the folders its
/// launchers keep beside `larp.exe` under `%LOCALAPPDATA%` (two levels), and
/// `extra` (a folder the user picked). VODKA's own `current` is left out.
pub fn find_saves(current: &Path, extra: Option<&Path>) -> Vec<SaveSource> {
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        candidates.push((local.join("larp").join("data"), "LarpCity (AppData)".into()));
        for entry in fs::read_dir(&local).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if !(name.contains("larp") || name.contains("americas") || name.contains("gta")) {
                continue;
            }
            for sub in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                candidates.push((
                    sub.path().join("data"),
                    entry.file_name().to_string_lossy().into_owned(),
                ));
                for deeper in fs::read_dir(sub.path()).into_iter().flatten().flatten() {
                    candidates.push((
                        deeper.path().join("data"),
                        entry.file_name().to_string_lossy().into_owned(),
                    ));
                }
            }
        }
    }
    collect_sources(current, candidates, extra)
}

fn chosen_data_dirs(folder: &Path) -> impl Iterator<Item = PathBuf> {
    // Import expects the data root even when the picker starts inside the title.
    let title = if folder
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("saves"))
    {
        folder.parent()
    } else {
        Some(folder)
    };
    let data = title
        .filter(|dir| {
            dir.file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case(TITLE))
        })
        .and_then(Path::parent);
    data.into_iter()
        .map(Path::to_owned)
        .chain([folder.to_owned(), folder.join("data")])
}

fn collect_sources(
    current: &Path,
    candidates: Vec<(PathBuf, String)>,
    extra: Option<&Path>,
) -> Vec<SaveSource> {
    // Different data roots can share a title directory through a junction.
    let mut seen = std::collections::HashSet::new();
    if let Ok(saves) = fs::canonicalize(current.join(TITLE).join("saves")) {
        seen.insert(saves);
    }
    let mut found: Vec<SaveSource> = Vec::new();
    // Deduplication keeps the first match, so give the explicit selection priority.
    let chosen = extra
        .into_iter()
        .flat_map(chosen_data_dirs)
        .map(|dir| (dir, "Chosen folder".to_owned(), true));
    let automatic = candidates
        .into_iter()
        .map(|(dir, label)| (dir, label, false));
    for (dir, label, chosen) in chosen.chain(automatic) {
        let saves = dir.join(TITLE).join("saves");
        if !saves.is_dir() {
            continue;
        }
        let Ok(canonical) = fs::canonicalize(&saves) else {
            continue;
        };
        if !seen.insert(canonical) {
            continue;
        }
        let (slots, newest) = story_slots(&saves);
        if slots > 0 {
            found.push(SaveSource {
                data_dir: dir,
                label,
                chosen,
                slots,
                newest,
            });
        }
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.newest));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whea_count_reads_cpu_and_memory_error_ids_from_xml() {
        // (vodka PR #3512: the XML form is locale-independent; only 18/19/47
        // are CPU or RAM machine checks, and attributes must not hide the id.)
        let event = |id: &str| {
            format!(
                "<Event><System><Provider Name='Microsoft-Windows-WHEA-Logger'/><EventID{id}</EventID></System></Event>"
            )
        };
        let xml = [
            ">19",
            " Qualifiers='0'>19",
            ">17",
            ">47",
            ">18",
            ">46",
            ">x",
        ]
        .map(event)
        .concat();
        assert_eq!(whea_count(&xml), 4);
        assert_eq!(whea_count(""), 0);
    }

    #[test]
    fn whea_check_warns_only_on_logged_errors() {
        assert!(matches!(whea_check(Some(0)).status, Status::Ok));
        let warn = whea_check(Some(13));
        assert!(matches!(warn.status, Status::Warn));
        assert!(
            warn.detail.starts_with("13 hardware errors"),
            "{}",
            warn.detail
        );
        assert!(matches!(whea_check(None).status, Status::Info));
    }

    #[test]
    fn setup_runner_rejects_invalid_checks_and_fixes() {
        let temp = tempfile::tempdir().unwrap();
        let title = temp.path().join(crate::config::GAME_EXE);
        let launcher = temp.path().join("VODKA-Launcher.exe");
        let missing = temp.path().join("missing.exe");
        fs::write(&title, b"fixture").unwrap();
        fs::write(&launcher, b"fixture").unwrap();

        for exe in [
            title.as_path(),
            launcher.as_path(),
            missing.as_path(),
            Path::new("relative.exe"),
        ] {
            assert!(setup_runner(exe).is_err(), "{}", exe.display());
            for id in ["nvprofile", "gpupref"] {
                assert!(setup_fix(id, exe).is_err(), "{id}: {}", exe.display());
            }
        }
        assert!(matches!(
            setup_fix("pagefile", &title),
            Ok(SetupFix::Pagefile)
        ));
        assert!(matches!(setup_fix("hags", &title), Ok(SetupFix::Hags)));
        assert!(matches!(
            setup_fix("shaders", &title),
            Ok(SetupFix::Shaders)
        ));
    }

    #[test]
    fn setup_runner_allows_a_renamed_runner_beside_the_title() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join(crate::config::GAME_EXE), b"fixture").unwrap();
        let runner = temp.path().join("portable.EXE");
        fs::write(&runner, b"fixture").unwrap();
        let exe = runner.as_path();
        assert_eq!(setup_runner(exe).unwrap(), exe);
        assert!(matches!(setup_fix("nvprofile", exe), Ok(SetupFix::NvProfile(p)) if p == exe));
        assert!(matches!(setup_fix("gpupref", exe), Ok(SetupFix::GpuPref(p)) if p == exe));
    }

    #[test]
    fn presets_follow_vram() {
        assert_eq!(recommended_preset(5.9), Some(("series-s", "2 levels down")));
        assert_eq!(recommended_preset(8.0), Some(("series-s", "default")));
        assert_eq!(recommended_preset(10.0), Some(("series-s", "default")));
        assert_eq!(recommended_preset(12.0), None);
        assert_eq!(recommended_preset(0.0), None);
    }

    #[test]
    fn defender_output_is_read() {
        let dir = Path::new(r"C:\Users\a\AppData\Roaming\app.skuza.vodka\cache");
        assert_eq!(parse_defender("rtp=none\r\n", dir), Defender::Inactive);
        assert_eq!(
            parse_defender("rtp=True\r\nmode=Passive Mode\r\n", dir),
            Defender::Inactive
        );
        assert_eq!(
            parse_defender("rtp=False\r\nmode=Normal\r\n", dir),
            Defender::Inactive
        );
        assert_eq!(
            parse_defender("rtp=True\r\nmode=Normal\r\n", dir),
            Defender::Scanned
        );
        assert_eq!(
            parse_defender(
                "rtp=True\r\nmode=Normal\r\nexcl=N/A: Must be an administrator to view exclusions\r\n",
                dir
            ),
            Defender::Unknown
        );
        assert_eq!(
            parse_defender(
                "rtp=True\r\nmode=\r\nexcl=D:\\x\r\nexcl=c:\\users\\A\\AppData\\Roaming\\app.skuza.vodka\\cache\\\r\n",
                dir
            ),
            Defender::Excluded
        );
        // Get-MpPreference failed: unknown, not "scanned".
        assert_eq!(
            parse_defender("rtp=True\r\nmode=Normal\r\nexcl=N/A\r\n", dir),
            Defender::Unknown
        );
        // Either slash, and non-ASCII user names in any case.
        assert_eq!(
            parse_defender(
                "rtp=True\r\nmode=Normal\r\nexcl=C:/Users/a/AppData/Roaming/app.skuza.vodka/cache/\r\n",
                dir
            ),
            Defender::Excluded
        );
        let jorg = Path::new(r"C:\Users\J\u{f6}rg\cache");
        assert_eq!(
            parse_defender(
                "rtp=True\r\nmode=Normal\r\nexcl=c:\\users\\J\u{d6}RG\\cache\r\n",
                jorg
            ),
            Defender::Excluded
        );
        assert_eq!(
            parse_defender(
                "rtp=True\r\nmode=Normal\r\nexcl=C:\\Users\\Jorg\\cache\r\n",
                jorg
            ),
            Defender::Scanned
        );
    }

    #[test]
    fn paths_are_cleaned_to_one_spelling() {
        assert_eq!(
            clean_dir(r"C:\Users\\a\cache\").as_deref(),
            Some(r"C:\Users\a\cache")
        );
        assert_eq!(
            clean_dir(r"C:/Users/a. /cache").as_deref(),
            Some(r"C:\Users\a\cache")
        );
        assert_eq!(clean_dir(r"\\?\D:\x").as_deref(), Some(r"D:\x"));
        assert_eq!(
            clean_dir(r"\\?\UNC\nas\share\x").as_deref(),
            Some(r"\\nas\share\x")
        );
        assert_eq!(clean_dir("d:").as_deref(), Some(r"d:\"));
        assert_eq!(clean_dir(r"D:\\").as_deref(), Some(r"D:\"));
        assert_eq!(clean_dir("cache"), None);
        assert_eq!(clean_dir(r"D:\Games\..\x"), None);
        assert_eq!(clean_dir(r"D:\..."), None);
        assert_eq!(clean_dir(""), None);
    }

    #[test]
    fn broad_folders_are_never_excluded() {
        let protected = [
            r"C:\Users\a".to_owned(),
            r"C:\Users\a\AppData\Roaming".to_owned(),
            r"C:\Users\a\Downloads".to_owned(),
            r"C:\Windows".to_owned(),
        ];
        let system = [r"C:\Windows".to_owned(), r"C:\Program Files".to_owned()];
        let target = |d: &str| exclusion_target(Path::new(d), &protected, &system);
        assert_eq!(
            target(r"C:\Users\a\AppData\Roaming\app.skuza.vodka\cache").as_deref(),
            Ok(r"C:\Users\a\AppData\Roaming\app.skuza.vodka\cache")
        );
        assert_eq!(
            target(r"D:\Games\\vodka-cache\").as_deref(),
            Ok(r"D:\Games\vodka-cache")
        );
        // Shares: string checks only, resolving would touch the network.
        let unc = |d: &str| too_broad_for_exclusion(&clean_dir(d).unwrap(), &protected, &system);
        assert_eq!(unc(r"\\nas\share\cache"), None);
        assert_eq!(unc(r"\\nas\share"), Some("it is a whole drive"));
        assert_eq!(unc(r"\\?\UNC\nas\share\"), Some("it is a whole drive"));
        for whole in [r"D:\", "d:", "D:/", r"D:\\", r"\\?\D:\"] {
            assert_eq!(target(whole), Err("it is a whole drive"), "{whole}");
        }
        for p in [
            r"C:\Users",
            r"c:\users\A\",
            r"C:\Users\\a",
            r"C:\Users\a.",
            r"C:\Users\.\a",
            r"C:\Users\a\AppData\Roaming",
            r"C:\Users\a\Downloads",
            r"C:\Windows",
            r"\\?\C:\Windows",
        ] {
            assert!(target(p).is_err(), "{p}");
        }
        for inside in [
            r"C:\Windows\System32",
            r"C:\Program Files\Windows Defender",
            r"c:\program files\vodka\cache",
        ] {
            assert_eq!(
                target(inside),
                Err("it is inside the Windows or Program Files folder"),
                "{inside}"
            );
        }
        // Per-app caches under AppData and ProgramData stay allowed.
        assert!(target(r"C:\ProgramData\vodka\cache").is_ok());
        assert!(
            target(r"C:\Program Files Cache\vodka").is_ok(),
            "only a prefix of the name"
        );
        for wild in [
            r"C:\*",
            r"C:\Win*",
            r"C:\Window?",
            r"%windir%",
            r"C:\Users\%USERNAME%",
        ] {
            assert_eq!(
                target(wild),
                Err("it contains wildcard or variable characters (* ? %)"),
                "{wild}"
            );
        }
        for not_full in ["cache", r"D:\Games\..\", ""] {
            assert_eq!(
                target(not_full),
                Err("it is not a full folder path"),
                "{not_full}"
            );
        }
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64("O\u{2019}Connor".as_bytes()), "T+KAmUNvbm5vcg==");
        // Only base64 characters reach the script, whatever the path holds.
        let expr = ps_string("C:\\Users\\O\u{2019}Connor\\it's'; Write-Output pwned");
        assert!(
            !expr.contains('\u{2019}') && !expr.contains("pwned"),
            "{expr}"
        );
    }

    #[test]
    fn defender_buttons_name_their_operation() {
        let mut cfg = Config::default();
        cfg.paths.cache_dir = PathBuf::new();
        assert!(apply("defender-add", &cfg, Path::new(".")).is_err());
        assert!(apply("defender", &cfg, Path::new(".")).is_err());
        cfg.paths.cache_dir = PathBuf::from(r"D:\");
        let err = apply("defender-add", &cfg, Path::new("."))
            .unwrap_err()
            .to_string();
        assert!(err.contains("whole drive"), "{err}");
    }

    #[test]
    fn raytracing_below_tier_1_1_warns_without_a_fix() {
        #[cfg(windows)]
        {
            use windows::Win32::Graphics::Direct3D12::{
                D3D12_RAYTRACING_TIER_1_0, D3D12_RAYTRACING_TIER_1_1,
            };
            assert_eq!(RAYTRACING_TIER_1_1, D3D12_RAYTRACING_TIER_1_1.0);
            assert_eq!(RAYTRACING_TIER_1_0, D3D12_RAYTRACING_TIER_1_0.0);
        }
        let facts = |tier| Facts {
            gpu: "GPU".into(),
            raytracing_tier: tier,
            ..Facts::default()
        };
        let ok = check_raytracing(&facts(Some(11))).unwrap();
        assert_eq!(ok.status, Status::Ok);
        assert!(ok.detail.contains("tier 1.1"), "{}", ok.detail);
        for tier in [0, 10] {
            let warn = check_raytracing(&facts(Some(tier))).unwrap();
            assert_eq!(warn.status, Status::Warn);
            assert!(warn.fix.is_none());
            assert!(
                warn.detail.contains("not supported") && warn.detail.contains("black"),
                "{}",
                warn.detail
            );
        }
        assert!(
            check_raytracing(&facts(Some(10)))
                .unwrap()
                .detail
                .starts_with("DirectX Raytracing tier 1.0 only")
        );
        assert!(
            check_raytracing(&facts(Some(0)))
                .unwrap()
                .detail
                .starts_with("No DirectX Raytracing support")
        );
        assert_eq!(
            check_raytracing(&facts(Some(12))).unwrap().detail,
            "DirectX Raytracing tier 1.2: supported."
        );
        assert_eq!(check_raytracing(&facts(None)).unwrap().status, Status::Info);
        assert!(check_raytracing(&Facts::default()).is_none());
    }

    #[test]
    fn pagefile_values_are_read() {
        assert_eq!(parse_pagefile(r"?:\pagefile.sys"), Pagefile::Managed);
        assert_eq!(parse_pagefile(r"C:\pagefile.sys 0 0"), Pagefile::Managed);
        assert_eq!(
            parse_pagefile(r"C:\pagefile.sys 16 4096"),
            Pagefile::Custom(4096)
        );
        assert_eq!(
            parse_pagefile(r"C:\pagefile.sys 1024 2048\0D:\pagefile.sys 8192 32768"),
            Pagefile::Custom(34816)
        );
        assert_eq!(parse_pagefile(""), Pagefile::None);
        // Issue #236: configured non-C: managed pagefile drive is respected instead of assuming C:.
        assert_eq!(
            managed_pagefile_drives(r"g:\pagefile.sys 0 0", None, "C:"),
            vec!["G:"]
        );
        assert_eq!(
            managed_pagefile_drives(
                r"C:\pagefile.sys 1024 2048\0G:\pagefile.sys 0 0",
                None,
                "C:"
            ),
            vec!["G:"]
        );
        assert_eq!(
            managed_pagefile_drives(r"?:\pagefile.sys", Some(r"\??\G:\pagefile.sys"), "C:"),
            vec!["G:"]
        );
        assert_eq!(
            managed_pagefile_drives(r"?:\pagefile.sys", None, "C:"),
            vec!["C:"]
        );
    }

    #[test]
    fn fixed_pagefiles_count_each_path_once_and_saturate() {
        assert_eq!(
            parse_pagefile(r"C:\pagefile.sys 2048 12288\0D:\pagefile.sys 2048 12288"),
            Pagefile::Custom(24576)
        );
        assert_eq!(
            parse_pagefile(r"C:\pagefile.sys 16 4096\0\??\c:\PAGEFILE.SYS 16 2048"),
            Pagefile::Custom(4096)
        );
        assert_eq!(
            parse_pagefile(r"D:\Page Files\one.sys 16 4096\0D:\Page Files\two.sys 16 2048"),
            Pagefile::Custom(6144)
        );
        assert_eq!(
            parse_pagefile(r"C:\pagefile.sys 16 18446744073709551615\0D:\pagefile.sys 16 4096"),
            Pagefile::Custom(u64::MAX)
        );
        assert_eq!(
            parse_pagefile(r"C:\pagefile.sys 16 4096\0D:\pagefile.sys 0 0"),
            Pagefile::Managed
        );
    }

    #[test]
    fn reg_query_output_is_parsed() {
        let data = r"C:\pagefile.sys 16 4096\0D:\pagefile.sys 0 0";
        let text = format!(
            "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\...\r\n    PagingFiles    REG_MULTI_SZ    {data}\r\n\r\n"
        );
        assert_eq!(parse_reg_value(&text, "PagingFiles").as_deref(), Some(data));
    }

    #[test]
    fn gpu_preference_matches_whole_fields_and_preserves_other_settings() {
        let current = "AutoHDREnable=1;GpuPreference=1;Other=ゲーム;GpuPreference=1;";
        let updated = high_performance_value(current);
        assert_eq!(updated, "GpuPreference=2;AutoHDREnable=1;Other=ゲーム;");
        assert_eq!(high_performance_value(&updated), updated);
        assert_eq!(high_performance_value(""), "GpuPreference=2;");
        for value in [updated.as_str(), "Other=1;gpupreference=2"] {
            let check = gpu_pref_check(Some(value));
            assert_eq!((check.status, check.fix), (Status::Ok, None));
        }
        for value in ["", current, "GpuPreference=20;", "OtherGpuPreference=2;"] {
            let check = gpu_pref_check(Some(value));
            assert_eq!(
                (check.status, check.fix),
                (Status::Warn, Some("Use High performance GPU"))
            );
        }
        let unreadable = gpu_pref_check(None);
        assert_eq!((unreadable.status, unreadable.fix), (Status::Info, None));
    }

    #[test]
    fn only_explicitly_disabled_hags_offers_an_admin_fix() {
        let on = hags_check(Some(2));
        assert_eq!((on.status, on.fix), (Status::Ok, None));
        let off = hags_check(Some(1));
        assert_eq!((off.status, off.fix), (Status::Warn, Some("Turn on")));
        assert!(off.admin && off.reboot);
        for mode in [None, Some(0), Some(3)] {
            let unknown = hags_check(mode);
            assert_eq!((unknown.status, unknown.fix), (Status::Info, None));
            assert!(!unknown.admin && !unknown.reboot);
        }
    }

    #[test]
    fn a_turned_off_pagefile_is_read_as_off() {
        // With "No paging file" on every drive PagingFiles is an empty
        // REG_MULTI_SZ, and `reg query` prints no data after the type.
        let text =
            "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\...\r\n    PagingFiles    REG_MULTI_SZ    \r\n\r\n";
        let data = parse_reg_value(text, "PagingFiles");
        assert_eq!(data.as_deref(), Some(""));
        assert_eq!(parse_pagefile(&data.unwrap()), Pagefile::None);
        // Another value that only starts with the name is not it.
        assert_eq!(
            parse_reg_value("    PagingFilesOld    REG_SZ    x\r\n", "PagingFiles"),
            None
        );
        assert_eq!(
            parse_reg_value(
                "ERROR: The system was unable to find the specified registry key or value.\r\n",
                "PagingFiles"
            ),
            None
        );
    }
}

#[cfg(test)]
mod shared_tests {
    use super::*;

    #[test]
    #[ignore = "requires the compiled shader pack built with the release DXC"]
    fn legacy_updater_repairs_the_release_pack_but_cannot_mask_damaged_dxil() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shader-replace");
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        fs::create_dir_all(dir.join("nvidia-od")).unwrap();
        let mut config = Config::default();
        config.paths.shader_replace.clear();
        let mut skipped = Vec::new();
        for name in RELEASE_SHADERS.iter().copied().chain([SHADOW_OD]) {
            if matches!(
                name.rsplit('.').next(),
                Some("dxil" | "views" | "interface")
            ) {
                fs::copy(source.join(name), dir.join(name)).unwrap();
            } else {
                skipped.push(name);
            }
        }
        assert_eq!(skipped.len(), 16);
        assert_eq!(
            check_shader_replace(&config, temp.path()).status,
            Status::Warn
        );
        let paired = || SelectedRuntime::Paired;
        let repair =
            restore_promoted_sidecars_checked(&dir, PROMOTED_SIDECARS, SHADER_PACK_SHA256, paired);
        assert_eq!(repair, SidecarRepair::Restored(16));
        let check = check_shader_replace(&config, temp.path());
        assert_eq!(check.status, Status::Ok, "{}", check.detail);
        assert_eq!(bundled_fingerprint(&dir).unwrap(), SHADER_PACK_SHA256);

        for name in &skipped {
            fs::remove_file(dir.join(name)).unwrap();
        }
        let shader = dir.join("2dc364df5d3278b8.compute.dxil");
        fs::write(&shader, b"tampered").unwrap();
        let repair =
            restore_promoted_sidecars_checked(&dir, PROMOTED_SIDECARS, SHADER_PACK_SHA256, paired);
        assert_eq!(repair, SidecarRepair::OtherPack);
        assert!(skipped.iter().all(|name| !dir.join(name).exists()));
        assert_eq!(fs::read(shader).unwrap(), b"tampered");
        assert!(
            bundled_fingerprint(&dir).is_err(),
            "missing declarations must stay missing"
        );
        let supplied = |name: &str| embedded(name);
        assert_ne!(
            shader_fingerprint_with(&dir, &bundled_names(), supplied).unwrap(),
            SHADER_PACK_SHA256
        );
    }

    const OLD_RUNTIME: &str = "88d765f72692-20261211220843";

    fn embedded(name: &str) -> Option<&'static [u8]> {
        PROMOTED_SIDECARS
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, bytes)| bytes)
    }

    /// A complete pack whose declarations are the launcher's own bytes, and
    /// its fingerprint (standing in for the release digest).
    fn fixture_pack(dir: &Path) -> String {
        fs::create_dir_all(dir.join("nvidia-od")).unwrap();
        for name in bundled_names() {
            let fixture = format!("fixture {name}");
            fs::write(dir.join(name), embedded(name).unwrap_or(fixture.as_bytes())).unwrap();
        }
        bundled_fingerprint(dir).unwrap()
    }

    fn remove_sidecars(dir: &Path) -> Vec<&'static str> {
        let names: Vec<_> = PROMOTED_SIDECARS.iter().map(|&(name, _)| name).collect();
        for name in &names {
            fs::remove_file(dir.join(name)).unwrap();
        }
        names
    }

    fn listing(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut files: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| (e.path(), fs::read(e.path()).unwrap()))
            .collect();
        files.sort();
        files
    }

    fn repair(dir: &Path, expected: &str, runtime: SelectedRuntime) -> SidecarRepair {
        restore_promoted_sidecars_checked(dir, PROMOTED_SIDECARS, expected, move || runtime)
    }

    #[test]
    fn migration_leaves_a_clean_current_pack_alone() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        let expected = fixture_pack(&dir);
        let before = listing(&dir);
        let unasked = || -> SelectedRuntime { panic!("a complete pack never reads the runtime") };
        assert_eq!(
            restore_promoted_sidecars_checked(&dir, PROMOTED_SIDECARS, &expected, unasked),
            SidecarRepair::Nothing
        );
        assert_eq!(listing(&dir), before);
    }

    #[test]
    fn migration_restores_the_missing_16_into_a_compatible_pack() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        let expected = fixture_pack(&dir);
        let removed = remove_sidecars(&dir);
        assert_eq!(removed.len(), 16);
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::Restored(16)
        );
        for name in removed {
            assert_eq!(fs::read(dir.join(name)).unwrap(), embedded(name).unwrap());
        }
        assert_eq!(bundled_fingerprint(&dir).unwrap(), expected);
        // Only some missing: the same verification, the same result.
        fs::remove_file(dir.join("940c2635dc1312f4.compute.tsrvs")).unwrap();
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::Restored(1)
        );
        assert_eq!(bundled_fingerprint(&dir).unwrap(), expected);
    }

    #[test]
    fn migration_leaves_an_old_v060_pack_and_runtime_untouched() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        let expected = fixture_pack(&dir);
        remove_sidecars(&dir);
        // The v0.6.0 inventory: older DXIL bytes, a newer shader and its
        // interface absent, a retired shader present.
        fs::write(dir.join("2dc364df5d3278b8.compute.dxil"), b"v0.6.0 shader").unwrap();
        for name in [
            "0aa7934094794dbf.compute.dxil",
            "e4a9f58e3acfcf7b.compute.interface",
        ] {
            if dir.join(name).is_file() {
                fs::remove_file(dir.join(name)).unwrap();
            }
        }
        fs::write(dir.join("6697dff15287e544.compute.dxil"), b"retired").unwrap();
        let before = listing(&dir);

        let old = SelectedRuntime::Unpaired(Some(OLD_RUNTIME.to_owned()));
        let skipped = repair(&dir, &expected, old.clone());
        assert_eq!(skipped, SidecarRepair::OtherRuntime(old));
        let note = skipped.note().unwrap();
        assert!(
            note.contains("VODKA v0.6.0") && note.contains(OLD_RUNTIME),
            "{note}"
        );
        assert_eq!(listing(&dir), before);

        // Even a launcher paired with its runtime never writes into it.
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::OtherPack
        );
        assert_eq!(listing(&dir), before);
    }

    #[test]
    fn migration_rejects_extra_members_even_when_all_known_bytes_match() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        let expected = fixture_pack(&dir);
        let removed = remove_sidecars(&dir);
        for name in [
            ".shader-pack-version",
            "6697dff15287e544.compute.dxil",
            "0123456789abcdef.compute.dxil",
            "nvidia-od/extra.dxil",
        ] {
            let extra = dir.join(name);
            fs::write(&extra, b"custom").unwrap();
            assert_eq!(
                repair(&dir, &expected, SelectedRuntime::Paired),
                SidecarRepair::OtherPack,
                "{name}"
            );
            assert!(removed.iter().all(|file| !dir.join(file).exists()));
            assert_eq!(fs::read(&extra).unwrap(), b"custom");
            fs::remove_file(extra).unwrap();
        }
    }

    #[test]
    fn migration_leaves_partial_or_mismatched_packs_untouched() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        let expected = fixture_pack(&dir);
        remove_sidecars(&dir);
        // Mismatched: one unrelated member changed.
        let other = bundled_names()
            .into_iter()
            .find(|name| name.ends_with(".views"))
            .unwrap();
        fs::write(dir.join(other), b"changed").unwrap();
        let before = listing(&dir);
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::OtherPack
        );
        assert_eq!(listing(&dir), before);
        // Partial: that member missing altogether.
        fs::remove_file(dir.join(other)).unwrap();
        let before = listing(&dir);
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::OtherPack
        );
        assert_eq!(listing(&dir), before);
        // An existing declaration is never replaced, even when it differs.
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        let expected = fixture_pack(&dir);
        remove_sidecars(&dir);
        let kept = dir.join("2dc364df5d3278b8.compute.cbvs");
        fs::write(&kept, b"keep").unwrap();
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::OtherPack
        );
        assert_eq!(fs::read(&kept).unwrap(), b"keep");
        assert!(!dir.join("2dc364df5d3278b8.compute.srvs").exists());
    }

    #[test]
    fn migration_never_writes_into_a_custom_pack_or_for_an_unknown_runtime() {
        let temp = tempfile::tempdir().unwrap();
        let custom = temp.path().join("custom");
        fixture_pack(&custom);
        remove_sidecars(&custom);
        let before = listing(&custom);
        let mut config = Config::default();
        config.paths.shader_replace = custom.clone();
        repair_bundled_promoted_sidecars(&config, temp.path());
        check_shader_replace(&config, temp.path());
        assert_eq!(listing(&custom), before);

        // The bundled folder with a runtime this launcher cannot identify.
        let bundled = temp.path().join("shader-replace");
        fixture_pack(&bundled);
        remove_sidecars(&bundled);
        let before = listing(&bundled);
        config.paths.shader_replace.clear();
        config.paths.larp_exe = temp.path().join("vodka.exe");
        repair_bundled_promoted_sidecars(&config, temp.path());
        assert_eq!(listing(&bundled), before);
        let check = check_shader_replace(&config, temp.path());
        assert_eq!(check.status, Status::Warn);
        assert!(check.fix.is_none());
        assert!(
            check.detail.contains("were not restored")
                && check.detail.contains("without a readable build ID"),
            "{}",
            check.detail
        );
        assert_eq!(listing(&bundled), before);
    }

    #[test]
    fn selected_runtime_pairs_only_with_the_same_build() {
        let launcher = "926b76cb0a93-20261215054955";
        assert_eq!(
            SelectedRuntime::of(Some(launcher.to_owned()), launcher),
            SelectedRuntime::Paired
        );
        let temp = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config.paths.larp_exe = temp.path().join("selected.exe");
        fs::write(
            &config.paths.larp_exe,
            format!("MZ\0VODKA-BUILD-ID:{OLD_RUNTIME};"),
        )
        .unwrap();
        assert_eq!(
            SelectedRuntime::selected(&config),
            SelectedRuntime::Unpaired(Some(OLD_RUNTIME.to_owned()))
        );
        assert_eq!(
            SelectedRuntime::of(None, launcher),
            SelectedRuntime::Unpaired(None)
        );
        let old = SelectedRuntime::of(Some(OLD_RUNTIME.to_owned()), launcher);
        assert_eq!(old, SelectedRuntime::Unpaired(Some(OLD_RUNTIME.to_owned())));
        assert_eq!(
            old.describe(),
            format!("VODKA v0.6.0 (build {OLD_RUNTIME})")
        );
        let other = SelectedRuntime::of(Some("0123456789ab-20260101000000".to_owned()), launcher);
        assert_eq!(other.describe(), "build 0123456789ab-20260101000000");
    }

    #[test]
    fn virtual_members_must_be_truly_absent_and_non_empty() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let names = [
            "0123456789abcdef.compute.dxil",
            "0123456789abcdef.compute.srvs",
        ];
        fs::write(dir.join(names[0]), b"shader").unwrap();
        fs::write(dir.join(names[1]), b"shift 7").unwrap();
        let on_disk = shader_fingerprint(dir, &names).unwrap();
        fs::remove_file(dir.join(names[1])).unwrap();
        let shift = |name: &str| (name == names[1]).then_some(b"shift 7".as_slice());
        assert_eq!(
            shader_fingerprint_with(dir, &names, shift).unwrap(),
            on_disk
        );
        assert!(shader_fingerprint_with(dir, &names, |_| Some(b"".as_slice())).is_err());
        assert!(shader_fingerprint(dir, &names).is_err());
        // A file on disk always wins over the supplied bytes.
        fs::write(dir.join(names[1]), b"shift 6").unwrap();
        assert_ne!(
            shader_fingerprint_with(dir, &names, shift).unwrap(),
            on_disk
        );
    }

    #[test]
    #[cfg_attr(windows, ignore = "requires permission to create symbolic links")]
    fn legacy_updater_never_follows_linked_pack_or_shader_paths() {
        #[cfg(unix)]
        use std::os::unix::fs::{symlink as symlink_dir, symlink as symlink_file};
        #[cfg(windows)]
        use std::os::windows::fs::{symlink_dir, symlink_file};

        let temp = tempfile::tempdir().unwrap();
        let other = temp.path().join("other");
        let expected = fixture_pack(&other);
        remove_sidecars(&other);
        let dir = temp.path().join("shader-replace");
        symlink_dir(&other, &dir).unwrap();
        assert_eq!(
            repair(&dir, &expected, SelectedRuntime::Paired),
            SidecarRepair::Nothing
        );
        assert!(
            PROMOTED_SIDECARS
                .iter()
                .all(|(name, _)| !other.join(name).exists())
        );

        let real = temp.path().join("real");
        let expected = fixture_pack(&real);
        remove_sidecars(&real);
        let shader = real.join("2dc364df5d3278b8.compute.dxil");
        fs::remove_file(&shader).unwrap();
        symlink_file(other.join("2dc364df5d3278b8.compute.dxil"), &shader).unwrap();
        // The linked shader's declarations are not candidates, and the pack
        // with them absent is not this release's.
        assert_eq!(
            repair(&real, &expected, SelectedRuntime::Paired),
            SidecarRepair::OtherPack
        );
        assert!(!shader.with_extension("cbvs").exists());
        fs::remove_file(&shader).unwrap();
        fs::copy(other.join("2dc364df5d3278b8.compute.dxil"), &shader).unwrap();
        let missing = other.join("missing");
        let sidecar = shader.with_extension("cbvs");
        symlink_file(&missing, &sidecar).unwrap();
        assert_eq!(
            repair(&real, &expected, SelectedRuntime::Paired),
            SidecarRepair::OtherPack
        );
        assert_eq!(fs::read_link(sidecar).unwrap(), missing);
        assert!(!missing.exists());
        assert!(!shader.with_extension("srvs").exists());
    }

    #[test]
    fn fingerprint_binds_names_and_bytes_and_requires_every_member() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let names = [
            "0123456789abcdef.compute.dxil",
            "0123456789abcdef.compute.srvs",
        ];
        fs::write(dir.join(names[0]), b"shader").unwrap();
        assert!(shader_fingerprint(dir, &names).is_err());
        fs::write(dir.join(names[1]), b"shift 7").unwrap();
        let expected = shader_fingerprint(dir, &names).unwrap();
        fs::write(dir.join(names[1]), b"shift 6").unwrap();
        assert_ne!(shader_fingerprint(dir, &names).unwrap(), expected);
        fs::write(dir.join(names[1]), b"shift 7").unwrap();
        fs::write(dir.join(names[0]), b"SHADER").unwrap();
        assert_ne!(shader_fingerprint(dir, &names).unwrap(), expected);
        fs::write(dir.join(names[0]), b"").unwrap();
        assert!(shader_fingerprint(dir, &names).is_err());
    }

    #[test]
    fn bundled_integrity_errors_never_offer_cleanup_or_restrict_custom_packs() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        fs::create_dir_all(dir.join("nvidia-od")).unwrap();
        let mut config = Config::default();
        config.paths.shader_replace.clear();
        for name in RELEASE_SHADERS.iter().copied().chain([SHADOW_OD]) {
            fs::write(dir.join(name), b"fixture").unwrap();
        }
        let check = check_shader_replace(&config, temp.path());
        assert_eq!(check.status, Status::Bad);
        assert!(check.fix.is_none() && check.detail.contains("differ"));
        fs::remove_file(dir.join(SHADOW_OD)).unwrap();
        assert!(
            check_shader_replace(&config, temp.path())
                .detail
                .contains(SHADOW_OD)
        );
        fs::remove_file(dir.join("2dc364df5d3278b8.compute.dxil")).unwrap();
        let check = check_shader_replace(&config, temp.path());
        assert!(check.detail.contains("Orphaned") && check.fix.is_none());
        config.paths.shader_replace = dir;
        assert_eq!(
            check_shader_replace(&config, temp.path()).status,
            Status::Ok
        );
    }

    #[test]
    #[ignore = "requires the compiled shader pack built with the release DXC"]
    fn bundled_shader_fingerprint() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shader-replace");
        assert_eq!(bundled_fingerprint(&dir).unwrap(), SHADER_PACK_SHA256);
    }

    #[test]
    fn presets_follow_vram() {
        assert_eq!(recommended_preset(5.9), Some(("series-s", "2 levels down")));
        assert_eq!(recommended_preset(8.0), Some(("series-s", "default")));
        assert_eq!(recommended_preset(10.0), Some(("series-s", "default")));
        assert_eq!(recommended_preset(12.0), None);
        assert_eq!(recommended_preset(0.0), None);
    }

    #[test]
    fn game_files_require_a_readable_dos_header_and_the_startup_files() {
        assert_eq!(check_game_files(Path::new("")).status, Status::Info);
        let temp = tempfile::tempdir().unwrap();
        for (relative, _) in GAME_FILES {
            let file = temp.path().join(relative);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"fixture").unwrap();
        }
        let exe = temp.path().join(crate::config::GAME_EXE);
        assert_eq!(check_game_files(temp.path()).status, Status::Bad);
        for invalid in [b"".as_slice(), b"MZ", &[0; 64]] {
            fs::write(&exe, invalid).unwrap();
            assert_eq!(check_game_files(temp.path()).status, Status::Bad);
        }
        let mut header = [0; 64];
        header[..2].copy_from_slice(b"MZ");
        fs::write(exe, header).unwrap();
        assert_eq!(check_game_files(temp.path()).status, Status::Ok);
        fs::remove_file(temp.path().join(GAME_FILES[0].0)).unwrap();
        let missing = check_game_files(temp.path());
        assert_eq!(missing.status, Status::Bad);
        assert!(missing.detail.contains(GAME_FILES[0].1));
        fs::write(temp.path().join(GAME_FILES[0].0), b"fixture").unwrap();

        for (relative, label) in GAME_FILES {
            let path = temp.path().join(relative);
            fs::write(&path, b"").unwrap();
            let empty = check_game_files(temp.path());
            assert_eq!(empty.status, Status::Bad);
            assert!(empty.detail.contains(*label));
            fs::write(path, b"fixture").unwrap();
        }
    }

    #[test]
    fn radeon_does_not_offer_nvidia_fixes() {
        let facts = Facts {
            vendor: 0x1002,
            gpu: "AMD Radeon".into(),
            vram_gb: 12.,
            ..Facts::default()
        };
        let check = check_gpu(&facts);
        assert_eq!(check.status, Status::Info);
        assert!(check.fix.is_none());
        assert!(check_driver(&facts).is_none());
    }

    #[test]
    fn live_hags_state_wins_over_registry_intent() {
        for mode in [None, Some(0), Some(1), Some(2), Some(3)] {
            let on = hags_status(Hags::Enabled, mode);
            assert_eq!((on.status, on.fix), (Status::Ok, None));
            assert!(!on.admin && !on.reboot);
            let unsupported = hags_status(Hags::Unsupported, mode);
            assert_eq!((unsupported.status, unsupported.fix), (Status::Info, None));
            assert!(!unsupported.admin && !unsupported.reboot);
            assert!(unsupported.detail.contains("does not support"));

            let off = hags_status(Hags::Disabled, mode);
            assert_eq!(off.status, Status::Warn);
            if mode == Some(2) {
                assert!(off.detail.contains("restart Windows"));
                assert!(off.fix.is_none() && !off.admin && !off.reboot);
            } else {
                assert_eq!(off.fix, Some("Turn on"));
                assert!(off.admin && off.reboot);
            }

            let fallback = hags_status(Hags::Unavailable, mode);
            assert!(
                fallback
                    .detail
                    .to_ascii_lowercase()
                    .ends_with("could not be checked.")
            );
            assert_eq!(fallback.fix, (mode == Some(1)).then_some("Turn on"));
            match mode {
                Some(2) => assert_eq!(fallback.status, Status::Ok),
                Some(1) => assert_eq!(fallback.status, Status::Warn),
                _ => assert_eq!(fallback.status, Status::Info),
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn failed_hags_open_never_queries_or_closes() {
        use windows::Win32::Foundation::{LUID, NTSTATUS};
        let state = query_hags(
            LUID::default(),
            |_| NTSTATUS(-1),
            |_| panic!("query after failed open"),
            |_| panic!("close after failed open"),
        );
        assert_eq!(state, Hags::Unavailable);
    }

    #[cfg(windows)]
    #[test]
    fn wddm_caps_and_query_failures_close_the_opened_adapter() {
        use windows::Wdk::Graphics::Direct3D::D3DKMT_WDDM_2_7_CAPS;
        use windows::Win32::Foundation::{LUID, NTSTATUS};
        let caps = |bits: Option<u32>| {
            let mut caps = D3DKMT_WDDM_2_7_CAPS::default();
            if let Some(bits) = bits {
                // Union field assignment of a Copy type needs no unsafe; reads below do.
                caps.Anonymous.Value = bits;
            }
            caps
        };
        for (bits, expected) in [
            (None, Hags::Unavailable),
            (Some(0b00), Hags::Unsupported),
            (Some(0b01), Hags::Disabled),
            (Some(0b11), Hags::Enabled),
        ] {
            let mut queried = false;
            let state = query_hags(
                LUID::default(),
                |open| {
                    open.hAdapter = 7;
                    NTSTATUS(0)
                },
                |query| {
                    queried = true;
                    let buffer = query.pPrivateDriverData.cast::<D3DKMT_WDDM_2_7_CAPS>();
                    // SAFETY: the query's own buffer, sized by the caller.
                    unsafe {
                        *buffer = caps(bits);
                    }
                    NTSTATUS(if bits.is_some() { 0 } else { -1 })
                },
                |close| {
                    assert_eq!(close.hAdapter, 7);
                    NTSTATUS(0)
                },
            );
            assert_eq!(state, expected);
            assert!(queried);
        }
    }

    #[test]
    fn nvidia_versions_come_from_the_umd_version() {
        // 32.0.15.7216
        let umd = (32u64 << 48) | (15 << 16) | 7216;
        assert_eq!(nvidia_version(umd), (572, 16));
        // 32.0.16.2147 → 621.47
        assert_eq!(nvidia_version((32u64 << 48) | (16 << 16) | 2147), (621, 47));
    }

    #[test]
    fn chosen_save_folders_resolve_to_the_data_root() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let title = data.join(TITLE);
        let saves = title.join("saves");
        let other = data.join("other");
        let slot = saves.join("profile/game/SARC0001");
        fs::create_dir_all(&slot).unwrap();
        fs::write(slot.join("save"), b"story").unwrap();
        fs::create_dir(&other).unwrap();
        // Supply all candidates here so tests never inspect real AppData.
        let find = |current: &Path, picked: &Path| collect_sources(current, vec![], Some(picked));
        for picked in [temp.path(), &data, &title, &saves] {
            let found = find(&other, picked);
            assert_eq!(found.len(), 1, "{picked:?}");
            assert_eq!(found[0].data_dir, data);
            assert_eq!(found[0].slots, 1);
            assert!(found[0].chosen);
            assert!(find(&data, picked).is_empty());
        }
        assert!(find(&other, &saves.join("profile")).is_empty());
        fs::remove_file(slot.join("save")).unwrap();
        assert!(find(&other, &saves).is_empty());
    }

    #[test]
    fn picker_prefers_a_duplicate_choice_and_never_marks_unrelated_sources() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("automatic");
        let current = root.path().join("current");
        for dir in [&data, &current] {
            let slot = dir.join(TITLE).join("saves/profile/game/SARC0001");
            fs::create_dir_all(&slot).unwrap();
            fs::write(slot.join("save"), b"story").unwrap();
        }
        let find = |picked: &Path| {
            collect_sources(
                &current,
                vec![(data.clone(), "automatic".into())],
                Some(picked),
            )
        };
        let saves = data.join(TITLE).join("saves");
        let duplicate = find(&saves);
        assert_eq!(duplicate.len(), 1);
        assert!(duplicate[0].chosen);
        assert_eq!(duplicate[0].label, "Chosen folder");
        for picked in [
            saves.join("profile"),
            current.join(TITLE).join("saves"),
            root.path().join("missing"),
        ] {
            let sources = find(&picked);
            assert_eq!(sources.len(), 1, "{picked:?}");
            assert_eq!(sources[0].data_dir, data);
            assert!(!sources[0].chosen, "{picked:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn picker_excludes_and_deduplicates_aliased_title_directories() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let alias = temp.path().join("alias");
        let slot = data.join(TITLE).join("saves/profile/game/SARC0001");
        fs::create_dir_all(&slot).unwrap();
        fs::write(slot.join("save"), b"story").unwrap();
        fs::create_dir(&alias).unwrap();
        std::os::unix::fs::symlink(data.join(TITLE), alias.join(TITLE)).unwrap();

        assert!(collect_sources(&data, vec![], Some(&alias)).is_empty());
        let automatic = vec![(data, "automatic".into())];
        let found = collect_sources(&temp.path().join("current"), automatic, Some(&alias));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].data_dir, alias);
        assert!(found[0].chosen);
    }

    use crate::save_import::save_layout;

    #[test]
    fn picker_dates_the_highest_readable_version_without_cleaning_up() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("A");
        let b = root.path().join("B");
        let saves = a.join(TITLE).join("saves");
        let slot = save_layout::container_dir(&saves.join("profile/title"), "SARC0001");
        let other =
            save_layout::container_dir(&b.join(TITLE).join("saves/profile/title"), "SARC0002");
        let write = |slot: &Path, version: &str, name: &str, blobs: &[&str], seconds: u64| {
            let path = slot.join(version);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("0"), b"data").unwrap();
            let file = path.join("manifest");
            fs::write(&file, save_layout::manifest(name, "", blobs)).unwrap();
            let time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
            fs::File::options()
                .write(true)
                .open(file)
                .unwrap()
                .set_modified(time)
                .unwrap();
        };

        write(&slot, "v1", "SARC0001", &["story"], 100);
        write(&slot, "v2", "SARC0001", &["story", "second"], 300);
        write(&slot, "v3", "SARC0002", &["story"], 400);
        write(&slot, "v4", "SARC0001", &["story"], 500);
        fs::write(slot.join("v4/manifest"), b"torn").unwrap();
        write(&slot, "v05", "SARC0001", &["story"], 600);
        write(&slot, "v6.new", "SARC0001", &["story"], 700);
        write(&other, "v1", "SARC0002", &["story"], 200);

        let sources = || {
            collect_sources(
                root.path(),
                vec![(a.clone(), "A".into()), (b.clone(), "B".into())],
                None,
            )
            .into_iter()
            .map(|s| (s.label, s.newest))
            .collect::<Vec<_>>()
        };
        assert_eq!(sources(), [("B".into(), 200), ("A".into(), 100)]);
        fs::write(slot.join("v2/1"), b"second").unwrap();
        assert_eq!(sources(), [("A".into(), 300), ("B".into(), 200)]);
        write(&slot, "v10", "SARC0001", &["story"], 200);
        assert_eq!(story_slots(&saves), (1, 200));
        for version in ["v1", "v2", "v3", "v4", "v05", "v6.new", "v10"] {
            assert!(slot.join(version).join("0").is_file());
        }
    }

    #[test]
    fn picker_keeps_legacy_blobs_and_skips_empty_or_deleted_slots() {
        let root = tempfile::tempdir().unwrap();
        let game = root.path().join("profile/title");
        let legacy = game.join("SARC0001");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join(".display"), b"label").unwrap();
        fs::write(game.join("SARC0002"), b"not a directory").unwrap();
        fs::create_dir_all(game.join("SARC0003.gone")).unwrap();
        fs::write(game.join("SARC0003.gone/save"), b"deleted").unwrap();
        let torn = save_layout::container_dir(&game, "SARC0004").join("v1");
        fs::create_dir_all(&torn).unwrap();
        fs::write(torn.join("0"), b"no manifest").unwrap();
        assert_eq!(story_slots(root.path()), (0, 0));
        fs::write(legacy.join("old%20save"), b"story").unwrap();
        assert_eq!(story_slots(root.path()).0, 1);
    }

    #[test]
    fn saves_import_keeps_a_backup() {
        let temp = tempfile::tempdir().unwrap();
        let larp = temp.path().join("larp").join("data");
        let game = larp
            .join(TITLE)
            .join("saves")
            .join("0009000000000001")
            .join("t");
        let slot = save_layout::container_dir(&game, "SARC0001").join("v1");
        fs::create_dir_all(&slot).unwrap();
        fs::write(slot.join("0"), b"save").unwrap();
        fs::write(
            slot.join("manifest"),
            save_layout::manifest("SARC0001", "", &["story"]),
        )
        .unwrap();
        let vodka = temp.path().join("vodka");
        let own = vodka.join(TITLE).join("saves").join("old");
        fs::create_dir_all(&own).unwrap();

        // Keep the test independent of any real saves under LOCALAPPDATA.
        let found = collect_sources(&vodka, vec![(larp.clone(), "fixture".into())], None);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].slots, 1);

        let message = crate::save_import::import_saves(&larp, &vodka).unwrap();
        assert!(message.contains("Imported 2"), "{message}");
        assert!(
            vodka
                .join(TITLE)
                .join("saves")
                .join("0009000000000001")
                .is_dir()
        );
        let backups = fs::read_dir(vodka.join(TITLE))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("saves-backup-"))
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn promoted_sidecars_are_release_files_and_reported_when_missing() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        fs::create_dir(&dir).unwrap();
        let mut config = Config::default();
        config.paths.shader_replace.clear();
        for name in RELEASE_SHADERS {
            fs::write(dir.join(name), b"fixture").unwrap();
        }
        for ext in ["cbvs", "srvs", "tsrvs", "tuavs"] {
            let name = format!("2dc364df5d3278b8.compute.{ext}");
            assert!(release_shader_name(&name));
            assert!(!release_shader_name(&format!("{name}.bak")));
            let foreign = dir.join(format!("0123456789abcdef.compute.{ext}"));
            fs::write(&foreign, b"foreign").unwrap();
            assert_eq!(
                audit_shader_replace(&dir).foreign_files,
                vec![foreign.clone()]
            );
            fs::remove_file(&foreign).unwrap();
            assert_eq!(
                check_shader_replace(&config, temp.path()).status,
                Status::Ok
            );
            fs::remove_file(dir.join(&name)).unwrap();
            let check = check_shader_replace(&config, temp.path());
            assert_eq!(check.status, Status::Warn);
            assert!(check.detail.contains("1 missing") && check.fix.is_none());
            fs::write(dir.join(name), b"fixture").unwrap();
        }
    }

    #[test]
    fn partial_bundled_shaders_are_reported_without_a_cleanup_action() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        fs::create_dir(&dir).unwrap();
        let mut config = Config::default();
        config.paths.shader_replace.clear();
        assert!(!RELEASE_SHADERS.is_empty());
        assert!(!RELEASE_SHADERS.contains(&"64ea0f3428db6a24.pixel.dxil"));
        assert!(SHIPPED_SHADERS.contains(&"6697dff15287e544.compute.dxil"));
        assert!(!RELEASE_SHADERS.contains(&"6697dff15287e544.compute.dxil"));
        for name in RELEASE_SHADERS {
            fs::write(dir.join(name), b"fixture").unwrap();
        }
        assert_eq!(
            check_shader_replace(&config, temp.path()).status,
            Status::Ok
        );
        for name in SHIPPED_SHADERS {
            fs::write(dir.join(name), b"fixture").unwrap();
        }
        assert_eq!(
            check_shader_replace(&config, temp.path()).status,
            Status::Ok
        );

        fs::remove_file(dir.join(RELEASE_SHADERS[0])).unwrap();
        let check = check_shader_replace(&config, temp.path());
        assert_eq!(check.status, Status::Warn);
        assert!(check.detail.contains("1 missing"));
        assert!(check.fix.is_none());

        fs::write(
            dir.join(RELEASE_SHADERS[0].to_ascii_uppercase()),
            b"fixture",
        )
        .unwrap();
        let check = check_shader_replace(&config, temp.path());
        assert_eq!(check.status, Status::Warn);
        assert!(check.detail.contains("1 missing"));
        assert!(check.fix.is_none());
    }

    #[test]
    fn shader_replace_audit_flags_and_removes_foreign_packs() {
        assert!(
            !SHIPPED_SHADERS.is_empty(),
            "build.rs should populate SHIPPED_SHADERS"
        );
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("shader-replace");
        fs::create_dir_all(&dir).unwrap();
        let shipped = SHIPPED_SHADERS[0];
        fs::write(dir.join(shipped), b"vodka").unwrap();
        let unrelated = [
            "vodka.exe",
            "launcher-config.json",
            "readme.txt",
            "custom.dxil",
            "user.views",
            "my.interface",
            "a53a7977fe762268.compute.dxil.bak",
        ];
        for other in unrelated {
            fs::write(dir.join(other), b"keep").unwrap();
        }

        let mut cfg = Config::default();
        cfg.paths.shader_replace = dir.clone();
        let clean = check_shader_replace(&cfg, temp.path());
        assert_eq!(clean.status, Status::Ok);
        assert!(clean.fix.is_none());

        fs::write(dir.join(".shader-pack-version"), b"1").unwrap();
        fs::write(dir.join("a53a7977fe762268.compute.dxil"), b"foreign").unwrap();
        let dirty = check_shader_replace(&cfg, temp.path());
        assert_eq!(dirty.status, Status::Bad);
        assert_eq!(dirty.fix, Some("Remove foreign shaders"));
        assert!(dirty.detail.contains("Victory"), "{}", dirty.detail);

        let msg = apply("shaders", &cfg, temp.path()).unwrap();
        assert!(msg.contains("Removed 2"), "{msg}");
        assert!(
            dir.join(shipped).is_file(),
            "VODKA's shipped file must remain"
        );
        assert!(!dir.join(".shader-pack-version").exists());
        assert!(!dir.join("a53a7977fe762268.compute.dxil").exists());
        for other in unrelated {
            assert!(dir.join(other).is_file(), "{other} must remain");
        }

        let after = check_shader_replace(&cfg, temp.path());
        assert_eq!(after.status, Status::Ok);
    }

    #[test]
    fn a_turned_off_pagefile_is_read_as_off() {
        // With "No paging file" on every drive PagingFiles is an empty
        // REG_MULTI_SZ, and `reg query` prints no data after the type.
        let text =
            "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\...\r\n    PagingFiles    REG_MULTI_SZ    \r\n\r\n";
        let data = parse_reg_value(text, "PagingFiles");
        assert_eq!(data.as_deref(), Some(""));
        assert_eq!(parse_pagefile(&data.unwrap()), Pagefile::None);
        // Another value that only starts with the name is not it.
        assert_eq!(
            parse_reg_value("    PagingFilesOld    REG_SZ    x\r\n", "PagingFiles"),
            None
        );
        assert_eq!(
            parse_reg_value(
                "ERROR: The system was unable to find the specified registry key or value.\r\n",
                "PagingFiles"
            ),
            None
        );
    }
}
