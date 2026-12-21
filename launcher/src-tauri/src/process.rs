use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::{
    config::{self, Config, GAME_EXE, PlayStationInput},
    settings::{self, DEFAULT, SETTINGS, Values},
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Play,
    Shaders,
    Profile,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Play => "Play",
            Self::Shaders => "Prepare Shaders",
            Self::Profile => "NVIDIA Shader Profile",
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    kind: Kind,
    active: bool,
    message: String,
    done: Option<u64>,
    total: Option<u64>,
    failed: bool,
    cancelled: bool,
    startup_error: Option<StartupError>,
}

#[derive(Serialize, Clone)]
pub struct Line {
    pub source: &'static str,
    pub text: String,
}

#[derive(Default)]
struct Active {
    kind: Option<Kind>,
    child: Option<Child>,
    cancelled: bool,
}

#[derive(Clone, Default)]
pub struct Runner {
    active: Arc<Mutex<Active>>,
}

pub fn command(path: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

// The safe start's marker: written after a Play ends in the device-removed
// family, taken (deleted) by the next Play's start. Consumed at read, so a
// safe start that is stopped never keeps frame generation off on the start
// after it (vodka-rdna f48ed06's launcher half, adapted).
fn safe_start_path(data_dir: &Path) -> PathBuf {
    data_dir.join("safe-next-start")
}

/// The exit codes the GPU-failure diagnosis names: the device-removed
/// family. Near misses (0x887A0004's enhanced-barriers requirement, exit 1,
/// a panic's 0xC0000409/101) do not arm a safe start.
fn device_removal(code: Option<i32>) -> bool {
    matches!(code.map(|raw| raw as u32), Some(0x887A_0005..=0x887A_0007))
}

/// Takes the marker if the next Play is a safe start; deleting at read is
/// the once-only guarantee itself.
fn take_safe_start(data_dir: &Path) -> bool {
    !data_dir.as_os_str().is_empty() && std::fs::remove_file(safe_start_path(data_dir)).is_ok()
}

fn mark_safe_start(data_dir: &Path) {
    if !data_dir.as_os_str().is_empty()
        && let Err(error) = std::fs::write(safe_start_path(data_dir), b"")
    {
        eprintln!("could not write the safe-start marker: {error}");
    }
}

fn ps_single_quote(text: &str) -> String {
    // PowerShell reads U+2018, U+2019, U+201A and U+201B as a single quote too.
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('\'');
    for c in text.chars() {
        quoted.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            quoted.push(c);
        }
    }
    quoted.push('\'');
    quoted
}

/// What an elevated `nvprofile` run came to: the driver settings were
/// applied, are unavailable (the runtime's exit 3: nothing to apply the
/// profile to), or the run failed (a declined UAC prompt exits 1223,
/// not `exit $null`). (PR #3548, adapted: the launcher must not claim
/// success when the settings are unavailable.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NvProfileAttempt {
    Applied,
    Unavailable,
    Failed,
}

impl NvProfileAttempt {
    fn from_exit_code(code: Option<i32>) -> Self {
        match code {
            Some(0) => Self::Applied,
            Some(3) => Self::Unavailable,
            _ => Self::Failed,
        }
    }
}

pub(crate) const NVPROFILE_UNAVAILABLE: &str =
    "NVIDIA driver settings are unavailable. The shader profile was not applied.";

/// A declined UAC prompt exits 1223 (ERROR_CANCELLED), not `exit $null` (0).
#[cfg(windows)]
pub(crate) fn run_nvprofile_elevated(exe: &Path, root: &Path) -> NvProfileAttempt {
    let script = format!(
        "try {{ $p = Start-Process -FilePath {} -ArgumentList 'nvprofile' -WorkingDirectory {} -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop }} catch {{ exit 1223 }}; if (-not $p) {{ exit 1223 }}; exit $p.ExitCode",
        ps_single_quote(&exe.to_string_lossy()),
        ps_single_quote(&root.to_string_lossy()),
    );
    let status = command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .status();
    NvProfileAttempt::from_exit_code(status.ok().and_then(|s| s.code()))
}

#[cfg(not(windows))]
pub(crate) fn run_nvprofile_elevated(_exe: &Path, _root: &Path) -> NvProfileAttempt {
    NvProfileAttempt::Failed
}

/// Warns in the launcher console before Play / Prepare Shaders when foreign
/// files (such as Victory/ReVictory or LarpCity shader packs) are mixed into
/// VODKA's `shader-replace/` folder.
fn warn_foreign_shaders(config: &Config, root: &Path, output: &mut Output) {
    let Some(dir) = crate::pcsetup::resolve_shader_replace_dir(config, root) else {
        return;
    };
    let audit = crate::pcsetup::audit_shader_replace(&dir);
    if audit.foreign_files.is_empty() {
        return;
    }
    let marker = if audit.has_victory_marker {
        " (Victory / ReVictory shader pack detected)"
    } else {
        ""
    };
    output.note(format!(
        "Warning: found {} foreign file(s) in shader-replace{marker} — foreign shader packs can cause missing pipelines or a black 3D world. Open PC Setup -> Remove foreign shaders to clean it.",
        audit.foreign_files.len(),
    ));
}

const RAW_MOUSE_THREAD: &str = "LARP_MOUSE_RAW_THREAD";

// A manual uninstall can leave the backup and INI beside the restored
// loader. Only read contents when the two nonempty files are the same size.
fn different_loaders(game_dir: &Path) -> std::io::Result<bool> {
    let original = game_dir.join("amd_fidelityfx_loader_xbox_original.dll");
    let active = game_dir.join("amd_fidelityfx_loader_xbox.dll");
    let (a, b) = (original.metadata()?, active.metadata()?);
    if !a.is_file() || !b.is_file() || a.len() == 0 || b.len() == 0 {
        return Ok(false);
    }
    if a.len() != b.len() {
        return Ok(true);
    }
    let (mut original, mut active) = (File::open(original)?, File::open(active)?);
    let (mut left, mut right) = ([0; 8192], [0; 8192]);
    let mut remaining = a.len();
    while remaining > 0 {
        let n = remaining.min(left.len() as u64) as usize;
        original.read_exact(&mut left[..n])?;
        active.read_exact(&mut right[..n])?;
        if left[..n] != right[..n] {
            return Ok(true);
        }
        remaining -= n as u64;
    }
    Ok(false)
}

/// TrueKeys needs WM_INPUT on the game window (#250). Its INI can survive an
/// uninstall, and the original loader may have been renamed before the replacement
/// was installed. Require all three files before changing the Play child.
fn apply_truekeys_compat(
    child: &mut Command,
    kind: Kind,
    game_dir: &Path,
    user_value: Option<&std::ffi::OsStr>,
) -> bool {
    if kind != Kind::Play || user_value.is_some() || game_dir.as_os_str().is_empty() {
        return false;
    }
    if !game_dir.join("truekeys.ini").is_file() || !different_loaders(game_dir).unwrap_or(false) {
        return false;
    }
    child.env(RAW_MOUSE_THREAD, "0");
    true
}

/// Silently ensures the NVIDIA driver shader-heap profile is registered for
/// `vodka.exe` before launching Play; prompts UAC once only when exit code 2
/// indicates the profile needs administrator privileges to be created/updated.
fn ensure_nvprofile(exe: &Path, root: &Path, output: &mut Output) {
    let is_nvidia = crate::hardware::detect()
        .gpu
        .is_some_and(|gpu| gpu.to_ascii_lowercase().contains("nvidia"));
    if !is_nvidia || !exe.is_file() {
        return;
    }
    let Ok(status) = command(exe).current_dir(root).arg("nvprofile").status() else {
        return;
    };
    if status.code() == Some(2) {
        output.message("Applying NVIDIA driver shader profile (UAC prompt)…");
        output.note("NVIDIA driver shader heap profile needs one-time administrator approval.");
        match run_nvprofile_elevated(exe, root) {
            NvProfileAttempt::Applied => output.note("NVIDIA driver shader heap profile applied."),
            NvProfileAttempt::Unavailable => {
                output.note(NVPROFILE_UNAVAILABLE);
            }
            NvProfileAttempt::Failed => {
                output.note("Skipped NVIDIA driver shader heap profile (elevation canceled or failed); continuing launch.");
            }
        }
    }
}

pub fn runtime_dir(exe: &Path) -> Result<PathBuf> {
    config::validate_path("larpExe", exe)?;
    Ok(exe
        .parent()
        .context("The LARP executable needs a parent directory")?
        .to_owned())
}

fn resolve_runtime_dir(
    root: &Path,
    game_dir: &Path,
    subdir: &str,
    marker: &str,
) -> Option<PathBuf> {
    [root.join(subdir), game_dir.join("bin").join(subdir)]
        .into_iter()
        .find(|dir| dir.join(marker).is_file())
}

fn resolve_mfg_unlocker(
    root: &Path,
    game_dir: &Path,
    launch: &config::LaunchOptions,
    streamline_present: bool,
) -> Result<Option<PathBuf>> {
    if !launch.use_mfg_unlocker || !streamline_present {
        return Ok(None);
    }
    if !launch.mfg_unlocker.as_os_str().is_empty() {
        config::validate_path("mfgUnlocker", &launch.mfg_unlocker)?;
        return Ok(Some(launch.mfg_unlocker.clone()));
    }
    Ok([
        root.join("mfg").join("MFGUnlocker.dll"),
        game_dir.join("bin").join("mfg").join("MFGUnlocker.dll"),
    ]
    .into_iter()
    .find(|file| file.is_file()))
}

/// The MFG Unlocker's overlay settings, beside the working directory.
const MFG_UI_INI: &str = "RTX40MFG-UI.ini";

/// Default MFG Unlocker menu hotkey (`VK_INSERT`, 45), avoiding the
/// unlocker's own Backspace default (`VK_BACK`, 8) that conflicts with
/// the B/Cancel binding. (PR #3567, adapted.)
const MFG_DEFAULT_TOGGLE_KEY: &str = "45";

/// `text` (an `RTX40MFG-UI.ini`) with `[Overlay] FirstLaunchMenuShown=1` (so
/// the unlocker does not open its menu over the game on the first start) and a
/// default `ToggleKey=45` (`Insert`) when unset, or `None` when both are
/// already configured. Existing `ToggleKey` values are preserved. Users
/// still open the menu with its hotkey.
fn mfg_menu_marked_seen(text: &str) -> Option<String> {
    let eol = if text.contains("\r\n") || !text.contains('\n') {
        "\r\n"
    } else {
        "\n"
    };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut section = String::new();
    let mut overlay_end = None;
    let mut has_seen = false;
    let mut has_toggle_key = false;
    let mut changed = false;

    for (i, line) in lines.iter_mut().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with(';') || trimmed.starts_with('#') {
            if section == "[overlay]" {
                overlay_end = Some(i + 1);
            }
            continue;
        }
        if trimmed.starts_with('[') {
            section = trimmed.to_ascii_lowercase();
            if section == "[overlay]" {
                overlay_end = Some(i + 1);
            }
            continue;
        }
        if section == "[overlay]" {
            if !trimmed.is_empty() {
                overlay_end = Some(i + 1);
            }
            if let Some((key, value)) = trimmed.split_once('=') {
                let key = key.trim();
                if !has_seen && key.eq_ignore_ascii_case("FirstLaunchMenuShown") {
                    has_seen = true;
                    if value.trim() != "1" {
                        *line = "FirstLaunchMenuShown=1".to_owned();
                        changed = true;
                    }
                } else if key.eq_ignore_ascii_case("ToggleKey") {
                    has_toggle_key = true;
                }
            }
        }
    }

    let mut to_insert = Vec::new();
    if !has_seen {
        to_insert.push("FirstLaunchMenuShown=1".to_owned());
    }
    if !has_toggle_key {
        to_insert.push(format!("ToggleKey={MFG_DEFAULT_TOGGLE_KEY}"));
    }
    if !to_insert.is_empty() {
        changed = true;
        match overlay_end {
            Some(mut at) => {
                for entry in to_insert {
                    lines.insert(at, entry);
                    at += 1;
                }
            }
            None => {
                if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                    lines.push(String::new());
                }
                lines.push("[Overlay]".to_owned());
                lines.extend(to_insert);
            }
        }
    }

    changed.then(|| lines.join(eol) + eol)
}

fn mark_mfg_menu_seen(root: &Path) {
    // VODKA already configures the unlocker: keep its first-launch menu closed.
    let ini = root.join(MFG_UI_INI);
    // Only a missing file is an empty one: a file that cannot be read as
    // text keeps the user's settings instead of being replaced.
    let text = match fs::read_to_string(&ini) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
        Err(error) => {
            eprintln!("could not read {}: {error}", ini.display());
            None
        }
    };
    if let Some(seen) = text.as_deref().and_then(mfg_menu_marked_seen)
        && let Err(error) = fs::write(&ini, seen)
    {
        eprintln!("could not write {}: {error}", ini.display());
    }
}

fn overlay_theme_env(theme: &config::Theme) -> String {
    let mut parts = Vec::with_capacity(1 + theme.colors.len());
    parts.push(theme.preset.clone());
    for (key, value) in &theme.colors {
        parts.push(format!("{key}={value}"));
    }
    parts.join(";")
}

/// The `LARP_*` variables `prepare_command` sets (or leaves unset on purpose) from the
/// launcher's settings. The settings page's own launch keys (`SETTINGS` entries with an `env`,
/// such as `LARP_RESOLUTION`) are managed too, through [`is_managed_larp_env`].
const MANAGED_LARP_ENV_KEYS: &[&str] = &[
    "LARP_LOG",
    "LARP_LOG_FILE",
    "LARP_CRASH_DUMP_DIR",
    "LARP_GAME_DIR",
    "LARP_CACHE_DIR",
    "LARP_SHADER_REPLACE",
    "LARP_DATA_DIR",
    "LARP_DLSS_PATH",
    "LARP_STREAMLINE_DIR",
    "LARP_MNK_BINDINGS",
    "LARP_OVERLAY_THEME",
    "LARP_MFG_UNLOCKER",
    "LARP_DLSS_PRESET",
    "LARP_DLSS_INT8",
    "LARP_DLSS_INT8_DIR",
    "LARP_OWNED",
    "LARP_RT",
    "LARP_SUBRENDER_WORKERS",
    "LARP_VRAM_8GB",
    "LARP_LAZY_PIPELINES",
    "LARP_PERF_OVERLAY",
    "LARP_HIDE_PIPELINE_BANNER",
    "LARP_GAME_LANGUAGE",
    "LARP_ULTRAWIDE",
    "LARP_MODS_DIR",
    "LARP_NO_TEARING",
    "LARP_VSYNC",
    "LARP_ASYNC_COMPUTE",
    "LARP_WEATHER_FIX",
    "LARP_RAIN_FIX",
    "LARP_DS_TRIGGERS",
    "LARP_DS_HAPTICS",
    "LARP_DS_TRIGGER_STRENGTH",
    "LARP_DS_LIGHTBAR",
    "LARP_MIP_BIAS",
    "LARP_KEPT_MIPS_MB",
    "LARP_DSTORAGE_CACHE_GB",
];

/// A `LARP_*` variable (its name in upper case) the launcher owns: cleared before each launch
/// so a value from an earlier run or the launcher's own environment cannot leak into this one.
/// Any other `LARP_*` variable is a user's diagnostic or tuning override and passes through.
fn is_managed_larp_env(upper_name: &str) -> bool {
    MANAGED_LARP_ENV_KEYS.contains(&upper_name)
        || SETTINGS
            .iter()
            .filter_map(|def| def.env)
            .any(|key| key.eq_ignore_ascii_case(upper_name))
}

const NATIVE_MODS_OVERRIDE: &str = "LARP_NO_MODS";

/// The launcher crash-dump activation (16B's lost b33a54d, recovered):
/// the runtime's minidump needs `LARP_CRASH_DUMP_DIR` to fire, and its log
/// needs `LARP_LOG_FILE` — without them a crash on the player's path left
/// neither. The dump folder keeps the newest five.
fn prune_crash_dumps(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut dumps: Vec<_> = entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("dmp"))
        })
        .filter_map(|entry| {
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, entry.path()))
        })
        .collect();
    dumps.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    for (_, path) in dumps.into_iter().skip(5) {
        if let Err(error) = fs::remove_file(&path) {
            eprintln!(
                "could not prune the old crash dump {}: {error}",
                path.display()
            );
        }
    }
}

/// How many crash dumps the folder holds right now, so a failed run can
/// tell whether it wrote one.
fn crash_dump_count(data_dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(data_dir.join("logs")) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("dmp"))
        })
        .count()
}

fn prepare_command(config: &Config, root: &Path, kind: Kind) -> Result<Command> {
    prepare_command_for_adapter(config, root, kind, std::env::var_os("LARP_WARP").as_deref())
}

fn prepare_command_for_adapter(
    config: &Config,
    root: &Path,
    kind: Kind,
    warp: Option<&std::ffi::OsStr>,
) -> Result<Command> {
    let paths = &config.paths;
    config::validate_runner_target(&paths.larp_exe)?;
    if let Some(reason) = crate::cpu::incompatibility(&paths.larp_exe) {
        anyhow::bail!(reason);
    }
    let mut child = command(&paths.larp_exe);
    child.current_dir(root);
    child
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    // Clear only the launcher's own `LARP_*` keys: user overrides such as
    // `LARP_PIPELINE_WORKERS` or `LARP_RT_FAST_TRACE` reach the game (#57, #66).
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy().to_ascii_uppercase();
        if is_managed_larp_env(&name) {
            child.env_remove(key);
        }
    }
    child.env("LARP_LOG", "info").env("NO_COLOR", "1");
    if kind == Kind::Profile {
        return Ok(child);
    }

    config::validate_path("gameDir", &paths.game_dir)?;
    config::validate_path("cacheDir", &paths.cache_dir)?;
    config::validate_path("shaderReplace", &paths.shader_replace)?;

    // Both run and prepare-shaders open this subdirectory. A valid cache
    // root can still contain a file or an inaccessible folder named shaders.
    let shaders = config::writable_dir(&paths.cache_dir.join("shaders"))?;
    fs::create_dir_all(&shaders)
        .with_context(|| format!("Creating the shader cache directory: {}", shaders.display()))?;
    child
        .env("LARP_GAME_DIR", &paths.game_dir)
        .env("LARP_CACHE_DIR", &paths.cache_dir);
    // Every run leaves its own log the runtime truncates per start, and the
    // folder it lives in homes the runtime's minidump beside it (the kinds
    // keep separate names so neither erases the other's evidence; the
    // newest five dumps are kept — pruned before each run).
    if matches!(kind, Kind::Play | Kind::Shaders) && !paths.data_dir.as_os_str().is_empty() {
        let logs = paths.data_dir.join("logs");
        if fs::create_dir_all(&logs).is_ok() {
            prune_crash_dumps(&logs);
            let name = if kind == Kind::Play {
                "play"
            } else {
                "shaders"
            };
            child
                .env("LARP_LOG_FILE", logs.join(format!("{name}.log")))
                .env("LARP_CRASH_DUMP_DIR", &logs);
        }
    }
    let source_shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/replace");
    let shader_replace = if !paths.shader_replace.as_os_str().is_empty() {
        if !paths.shader_replace.is_dir() {
            anyhow::bail!(
                "The configured shader-replace folder does not exist: {}. Extract the full vodka-win64.zip archive or fix Shader Replacements in Settings -> Advanced.",
                paths.shader_replace.display()
            );
        }
        Some(paths.shader_replace.clone())
    } else {
        [root.join("shader-replace"), source_shaders]
            .into_iter()
            .find(|path| path.is_dir())
    };
    let Some(dir) = shader_replace else {
        anyhow::bail!(
            "Missing 'shader-replace' folder next to vodka.exe ({}). Extract the full vodka-win64.zip archive (including the shader-replace folder) into one folder, not just the .exe files.",
            root.join("shader-replace").display()
        );
    };
    child.env("LARP_SHADER_REPLACE", dir);
    let launch = &config.launch;
    if kind == Kind::Shaders {
        // Match the screen effects selected during play without requiring a writable profile.
        if paths.data_dir.is_absolute() {
            child.env("LARP_DATA_DIR", &paths.data_dir);
        }
        // shader_cache::pipeline_host bypasses the offline hardware host for WARP.
        // Keep software validation independent of gameplay's plugin settings.
        if launch.prepare_mode != "balanced" || warp.is_some_and(|v| v == "1") {
            return Ok(child);
        }
    } else {
        // A moved game folder can leave a stale, automatically saved path (#311).
        // Only a missing file should fall back. Keep reporting invalid or inaccessible paths.
        let saved_bindings = !paths.bindings.as_os_str().is_empty()
            && paths
                .bindings
                .try_exists()
                .context("Checking the key bindings file (Settings -> Keybinds)")?;
        if saved_bindings {
            config::validate_path("bindings", &paths.bindings)
                .context("Key bindings file (Settings -> Keybinds)")?;
        }
        let data = config::data_dir(&paths.data_dir)?;
        child.env("LARP_DATA_DIR", data);
        let bindings_file = if saved_bindings {
            Some(paths.bindings.clone())
        } else {
            // A stale saved path falls back just like an unset one (#311).
            crate::bindings::write_resolved(
                Path::new(""),
                &paths.game_dir,
                &paths.data_dir,
                root,
                None,
                |file| {
                    if !file.is_file()
                        && let Err(err) = crate::bindings::create_defaults(file)
                    {
                        // A simultaneous editor save may have created it first.
                        if !file.is_file() {
                            return Err(err);
                        }
                    }
                    Ok(file.to_owned())
                },
            )
            .ok()
        };
        if let Some(bindings) = bindings_file {
            child.env("LARP_MNK_BINDINGS", bindings);
        }
        child.env("LARP_OVERLAY_THEME", overlay_theme_env(&config.theme));
    }

    // Balanced looks up Play's warm manifest before checking previously drawn shaders.
    // It hashes these environment values, including explicit defaults like LARP_RT.
    // The offline host skips presentation plugins and the title's mod loader.
    let dlss_dir = resolve_runtime_dir(root, &paths.game_dir, "dlss", "nvngx_dlss.dll")
        .unwrap_or_else(|| root.join("dlss"));
    let streamline_dir =
        resolve_runtime_dir(root, &paths.game_dir, "streamline", "sl.interposer.dll");
    child.env("LARP_DLSS_PATH", dlss_dir);
    if let Some(ref dir) = streamline_dir {
        child.env("LARP_STREAMLINE_DIR", dir);
    }
    match resolve_mfg_unlocker(root, &paths.game_dir, launch, streamline_dir.is_some()) {
        Ok(Some(mfg)) => {
            child.env("LARP_MFG_UNLOCKER", mfg);
            if kind == Kind::Play {
                mark_mfg_menu_seen(root);
            }
        }
        // A stale optional DLL path must not block offline preparation.
        Err(error) if kind == Kind::Play => return Err(error),
        _ => {}
    }
    if launch.resolution != DEFAULT {
        let resolution = SETTINGS.iter().find(|def| def.key == "resolution").unwrap();
        child.env(resolution.env.unwrap(), &launch.resolution);
    }
    if launch.dlss_int8 != "off" {
        let dir = resolve_runtime_dir(root, &paths.game_dir, "dlss-int8", "dlssg_sm86.dll")
            .unwrap_or_else(|| root.join("dlss-int8"));
        child
            .env("LARP_DLSS_INT8", &launch.dlss_int8)
            .env("LARP_DLSS_INT8_DIR", dir);
    }
    // An explicit LARP_RT=off/hardware from the environment reaches both
    // Play and shader preparation (vodka #1590, #1570): diagnostics for the
    // ray-tracing path (#1568). The managed-keys clear above removed the
    // inherited value, so this reads the launcher's own environment; other
    // values keep the default (and the manifest identity with it).
    let rt = match std::env::var("LARP_RT").as_deref() {
        Ok(mode) => match mode.trim() {
            m if m.eq_ignore_ascii_case("off") => Some("off"),
            m if m.eq_ignore_ascii_case("hardware") => Some("hardware"),
            _ => None,
        },
        _ => None,
    };
    // Only Auto can delegate the display size and other options to uw-options.ini.
    let ultrawide = launch.ultrawide && launch.resolution == DEFAULT;
    child
        .env("LARP_RT", rt.unwrap_or("hardware"))
        .env("LARP_ULTRAWIDE", if ultrawide { "1" } else { "0" });
    // Optional mods never block shader preparation or Play. A missing
    // custom folder is reported in Mods and can be cleared there.
    if launch.disable_native_mods {
        child.env(NATIVE_MODS_OVERRIDE, "1");
    } else if let Ok(Some(dir)) = crate::mods::extra_dir(config) {
        child.env("LARP_MODS_DIR", dir);
    }
    if let Some(bias) = launch.mip_bias {
        child.env("LARP_MIP_BIAS", bias.to_string());
    }
    // GPU crash diagnostics: the engine's device-removed data (DRED) switch,
    // set only when on. `hw` keeps the breadcrumbs and faulting address
    // without changing how lists are sent; `1` also notes what each command
    // runs, and stops folding barriers and parking lists. Not managed: a
    // `LARP_D3D12_DRED` a user set by hand is a diagnostic override and
    // still reaches the game with this off.
    match launch.gpu_crash_diagnostics.as_str() {
        "basic" => {
            child.env("LARP_D3D12_DRED", "hw");
        }
        "detailed" => {
            child.env("LARP_D3D12_DRED", "1");
        }
        _ => {}
    }
    // Auto inherits both overrides, including a disabled HID reader. Native
    // wins over SDL in the runtime, so reset that preference when requesting
    // SDL. Auto mode still allows HID fallback if SDL cannot open the pad.
    match launch.ds_input {
        PlayStationInput::Auto => {}
        PlayStationInput::Native => {
            child
                .env("LARP_DUALSENSE", "native")
                .env("LARP_DS_SDL", "0");
        }
        PlayStationInput::Sdl => {
            child.env("LARP_DUALSENSE", "auto").env("LARP_DS_SDL", "1");
        }
    }
    if kind == Kind::Shaders {
        return Ok(child);
    }

    if launch.dlss_preset != DEFAULT {
        child.env("LARP_DLSS_PRESET", &launch.dlss_preset);
    }
    let owned = [
        (launch.ultimate_edition, "9PN4LLBR8RCH"),
        (launch.vice_city_pack, "9PLVSSH8849X"),
    ]
    .into_iter()
    .filter_map(|(owned, id)| owned.then_some(id))
    .collect::<Vec<_>>();
    if !owned.is_empty() {
        child.env("LARP_OWNED", owned.join(","));
    }

    child
        .env(
            "LARP_SUBRENDER_WORKERS",
            launch.subrender_workers.to_string(),
        )
        .env(
            "LARP_LAZY_PIPELINES",
            if launch.lazy_pipelines { "1" } else { "0" },
        )
        .env("LARP_VRAM_8GB", if launch.vram_8gb { "1" } else { "0" })
        .env(
            "LARP_PERF_OVERLAY",
            if launch.perf_overlay { "1" } else { "0" },
        );
    if launch.hide_pipeline_banner {
        child.env("LARP_HIDE_PIPELINE_BANNER", "1");
    }
    if !launch.game_language.is_empty() && launch.game_language != "auto" {
        child.env("LARP_GAME_LANGUAGE", &launch.game_language);
    }
    if !launch.allow_tearing {
        child.env("LARP_NO_TEARING", "1");
    }
    if launch.vsync {
        child.env("LARP_VSYNC", "1");
    }
    if !launch.async_compute {
        child.env("LARP_ASYNC_COMPUTE", "0");
    }
    if launch.weather_fix {
        child.env("LARP_WEATHER_FIX", "1");
    }
    if launch.rain_fix {
        child.env("LARP_RAIN_FIX", "1");
    }
    // DualSense: left unset when on, so they turn on only while a PlayStation
    // pad is connected (`1` would force the PS5 rumble curve on Xbox pads too).
    if !launch.ds_triggers {
        child.env("LARP_DS_TRIGGERS", "0");
    }
    if !launch.ds_haptics {
        child.env("LARP_DS_HAPTICS", "0");
    }
    if matches!(
        launch.ds_trigger_strength.as_str(),
        "strong" | "medium" | "weak" | "off"
    ) {
        child.env("LARP_DS_TRIGGER_STRENGTH", &launch.ds_trigger_strength);
    }
    if launch.ds_lightbar != "dynamic" && !launch.ds_lightbar.is_empty() {
        child.env("LARP_DS_LIGHTBAR", &launch.ds_lightbar);
    }
    if let Some(mb) = launch.kept_mips_mb {
        child.env("LARP_KEPT_MIPS_MB", mb.to_string());
    }
    if let Some(cap) = launch.dstorage_cache_gb {
        child.env("LARP_DSTORAGE_CACHE_GB", cap.to_string());
    }

    child
        .arg("run")
        .arg(paths.game_dir.join(GAME_EXE))
        .arg("--execute")
        .args(["--console", &launch.console]);
    for (flag, value) in [
        ("--stream-budget", launch.stream_budget),
        ("--card-budget", launch.card_budget),
    ] {
        if let Some(value) = value {
            child.arg(flag).arg(value.to_string());
        }
    }
    child.arg("--");
    if launch.skip_intro {
        child.arg("-skipToIIS");
    }
    Ok(child)
}

// Older runtimes accept these Full and Fast spellings too. Balanced needs
// a newer runtime and must never silently run a different preparation mode.
fn prepare_args(mode: &str) -> &'static [&'static str] {
    match mode {
        "fast" => &[],
        "balanced" => &["--prepare-mode", "balanced"],
        _ => &["--pipelines"],
    }
}

fn unsupported_preparation(lower: &str) -> bool {
    (lower.contains("--prepare-mode") && lower.contains("unexpected argument"))
        || (lower.contains("prepare-shaders")
            && (lower.contains("unrecognized subcommand")
                || lower.contains("unknown command")
                || lower.contains("unexpected argument")
                || lower.contains("unknown subcommand")))
}

fn progress(text: &str) -> Option<(u64, u64)> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("PROGRESS ") {
        let (done, total) = rest.split_whitespace().next()?.split_once('/')?;
        let (done, total): (u64, u64) = (done.parse().ok()?, total.parse().ok()?);
        return (total > 0).then_some((done.min(total), total));
    }
    if let Some(rest) = text.strip_prefix("programs ") {
        let (done, total) = rest.trim().split_once(" translated of ")?;
        let (done, total): (u64, u64) = (
            done.parse().ok()?,
            total.split_whitespace().next()?.parse().ok()?,
        );
        return (total > 0).then_some((done.min(total), total));
    }
    None
}

fn read_lines(stream: impl Read, source: &'static str, output: mpsc::Sender<Line>) {
    let mut reader = BufReader::new(stream);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match reader.read_until(b'\n', &mut bytes) {
            Ok(0) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&bytes)
                    .trim_end_matches(['\n', '\r'])
                    .to_owned();
                if output.send(Line { source, text }).is_err() {
                    break;
                }
            }
            Err(error) => {
                let _ = output.send(Line {
                    source,
                    text: format!("Reading process output: {error}"),
                });
                break;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum StartupError {
    Agility,
    D3d12(u32),
    EnhancedBarriers,
    GameBuild,
}

fn d3d12_startup_error(line: &str) -> Option<StartupError> {
    if line == "Error: VODKA requires Direct3D 12 enhanced barriers (0x887A0004)." {
        return Some(StartupError::EnhancedBarriers);
    }
    // The HRESULT alone does not identify a missing capability.
    let hex = line
        .strip_prefix("Error: VODKA could not initialize Direct3D 12 (0x")?
        .strip_suffix(").")?;
    if hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(StartupError::D3d12(u32::from_str_radix(hex, 16).ok()?))
}

/// Evidence for #908 must arrive in order from the same child's stderr.
#[derive(PartialEq)]
enum SdkFailure {
    Host,
    Thrown,
    Xdxr,
}

fn archive_breakpoint(header: &str) -> bool {
    header
        .strip_prefix("larp: unhandled exception 0x80000003 at larp-image-")
        .and_then(|site| site.strip_suffix(".dll+0x4da6315"))
        .is_some_and(|hash| hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Only the loader's trapping policy emits this header (YCX81, #1327).
fn trapped_import(line: &str) -> Option<&str> {
    let import = line
        .strip_prefix("larp: unimplemented import ")?
        .strip_suffix(" called")?;
    let (dll, symbol) = import.split_once('!')?;
    (!dll.is_empty()
        && !symbol.is_empty()
        && import.len() <= 240
        && import.bytes().all(|b| b.is_ascii_graphic())
        && !symbol.contains('!'))
    .then_some(import)
}

// prepare-shaders can return success without doing useful work. PROGRESS
// includes skips, and Fast and policy exclusions can legitimately make no
// pipelines. Correlate the final stdout report with explicit stderr diagnostics
// in either order, scoped to this child only.
#[derive(Default)]
struct Preparation {
    no_shaders: Option<u64>,
    no_pipelines: bool,
    rejected_pipeline: bool,
    unsupported_mesh: bool,
    cache_error: bool,
}

impl Preparation {
    fn count(text: &str) -> Option<u64> {
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        text.parse().ok()
    }

    fn summary(text: &str) -> Option<(u64, u64, u64)> {
        let report = text.strip_prefix("prepared ")?.trim_start();
        if report == "0/0 shaders (no shader containers found)" {
            return Some((0, 0, 0));
        }
        let (counts, rest) = report.split_once(" shaders (")?;
        let (prepared, total) = counts.split_once('/')?;
        let (cached, rest) = rest.split_once(" cached, ")?;
        let (translated, rest) = rest.split_once(" newly translated, ")?;
        let (pipelines, rest) = rest.split_once(" pipelines, ")?;
        let skipped = Self::count(rest.strip_suffix(" skipped)")?)?;
        Self::count(cached)?;
        Self::count(translated)?;
        let prepared = Self::count(prepared)?;
        let total = Self::count(total)?;
        let pipelines = Self::count(pipelines)?;
        (prepared.checked_add(skipped)? == total).then_some((prepared, total, pipelines))
    }

    fn observe(&mut self, line: &Line) {
        if line.source == "stdout" {
            if let Some((prepared, total, pipelines)) = Self::summary(&line.text) {
                self.no_shaders = (prepared == 0).then_some(total);
                self.no_pipelines = pipelines == 0;
            }
        } else if line.source == "stderr" {
            let Some((count, message)) = line
                .text
                .strip_prefix("Shader preparation: ")
                .and_then(|rest| rest.split_once(' '))
            else {
                return;
            };
            if Self::count(count).is_some_and(|n| n > 0) {
                self.cache_error |= message == "shader cache errors.";
                self.rejected_pipeline |= message.starts_with("pipeline checks failed.");
                self.unsupported_mesh |=
                    message == "mesh pipeline checks unsupported on this device.";
            }
        }
    }

    fn incomplete(&self) -> bool {
        self.cache_error
            || self.no_shaders.is_some()
            || (self.no_pipelines && (self.rejected_pipeline || self.unsupported_mesh))
    }
}

// #927 and #1346 share a breakpoint. Only a terminal request from this
// child can establish what the decoder received. A retry may succeed.
struct ArchiveFailure {
    at: Instant,
    line: u64,
    offset: u64,
    file: String,
    zeros: bool,
}

impl ArchiveFailure {
    fn parse(reason: &str, line: u64) -> Option<Self> {
        let (cause, fields) = reason
            .strip_prefix("zlib (")?
            .split_once(") options=0x1 archive=\"")?;
        let (file, fields) = fields
            .strip_suffix(" hr=0x8007000d")?
            .split_once("\" offset=")?;
        let (offset, fields) = fields.split_once(' ')?;
        let packs = file == "packs.rpf";
        let zeros = cause == "archive record was all zeros on both reads"
            && (file.ends_with(".rpf") || file.ends_with(".ttpf"))
            && file
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && fields
                .strip_prefix("source_size=")
                .and_then(|s| s.split_once(" read="))
                .is_some_and(|(size, s)| {
                    size.parse::<u32>().is_ok_and(|n| n != 0)
                        && s.split_once(' ').is_some_and(|(read, _)| read == size)
                });
        if !packs && !zeros {
            return None;
        }
        Some(Self {
            at: Instant::now(),
            line,
            offset: offset.parse().ok()?,
            file: file.to_owned(),
            zeros,
        })
    }
}

#[derive(Default)]
struct Diagnostics {
    /// The most recent Rust panic. Earlier panics may have been caught.
    panic: Option<String>,
    /// The latest runtime fault header and any following title output.
    fault: Vec<String>,
    terminal: Option<StartupError>,
    terminal_backtrace: bool,
    sdk: Option<SdkFailure>,
    preparation: Preparation,
    archive_failures: [Option<ArchiveFailure>; 2],
    stderr_lines: u64,
    archive_fault: Option<(Instant, &'static str)>,
}

impl Diagnostics {
    fn observe(&mut self, kind: Kind, line: &Line, lower: &str) {
        if kind == Kind::Shaders {
            self.preparation.observe(line);
        }
        if let Some(at) = lower.find("panicked at ") {
            self.panic = Some(line.text[at..].trim().to_owned());
        }
        let trimmed = lower.trim();
        let import_trap =
            kind == Kind::Play && line.source == "stderr" && trapped_import(&line.text).is_some();
        // log_crash only writes to stderr. A delayed stdout line must neither
        // replace that report nor hide a matching crash-file record.
        let gpu_failure = line.source == "stderr" && trimmed.starts_with("larp: host gpu failure:");
        if import_trap
            || trimmed.starts_with("larp: unhandled exception ")
            || gpu_failure
            || trimmed.starts_with("larp: windows commit limit reached")
            || trimmed.starts_with("llvm error: out of memory")
        {
            // #908: the runtime can continue after device creation failed. Only
            // the matching throw in this child can tie a later fault to the SDK.
            self.sdk = (self.sdk == Some(SdkFailure::Host)
                && line.source == "stderr"
                && sdk_throw(trimmed))
            .then_some(SdkFailure::Thrown);
            // Consume the pair once, even on a different fault. Allow for the
            // first-chance stack (up to 40 frames plus registers and TLS).
            let pair = std::mem::take(&mut self.archive_failures);
            self.archive_fault = match pair {
                [Some(a), Some(b)]
                    if line.source == "stderr"
                        && a.at.elapsed() <= Duration::from_secs(2)
                        && self.stderr_lines - a.line < 64
                        && archive_breakpoint(trimmed) =>
                {
                    if a.zeros && b.zeros {
                        Some((
                            Instant::now(),
                            "The game read only zeros from a compressed archive entry twice. Verify your game files and check the storage drive.",
                        ))
                    } else if a.file == "packs.rpf" && b.file == "packs.rpf" {
                        Some((
                            Instant::now(),
                            "The game could not read packs.rpf. Verify your game files and try again.",
                        ))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            self.fault.clear();
            // Keep log_crash headers identical on stderr and in the crash file.
            self.fault.push(if import_trap || gpu_failure {
                line.text.clone()
            } else {
                line.text.trim().trim_start_matches("larp: ").to_owned()
            });
        } else if !self.fault.is_empty()
            && self.fault.len() < 9
            && trimmed.starts_with("title said:")
        {
            if self.sdk == Some(SdkFailure::Thrown)
                && line.source == "stderr"
                && trimmed == "title said: d3d12 xdxr error:"
            {
                self.sdk = Some(SdkFailure::Xdxr);
            }
            self.fault.push(line.text.trim().to_owned());
        }

        if line.source != "stderr" || trimmed.is_empty() {
            return;
        }
        // anyhow may append a backtrace to the final error. Only accept
        // its header after an actual terminal diagnostic, and only numbered
        // frames and source locations after that header. Later errors win.
        if self.terminal.is_some() && self.sdk.is_none() && lower == "stack backtrace:" {
            self.terminal_backtrace = true;
            return;
        }
        if self.terminal_backtrace
            && lower.starts_with(' ')
            && (trimmed.strip_prefix("at ").is_some_and(|s| s.contains(':'))
                || trimmed
                    .split_once(": ")
                    .is_some_and(|(n, _)| n.parse::<u32>().is_ok()))
        {
            return;
        }
        self.terminal_backtrace = false;
        // A plain exit 1 must end with the diagnostic, not an earlier warning
        // or text quoted by the title. Tracing may prepend a UTC timestamp.
        let trace = trimmed
            .split_once(' ')
            .filter(|(stamp, _)| {
                stamp.ends_with('z') && stamp.starts_with(|c: char| c.is_ascii_digit())
            })
            .map_or(trimmed, |(_, rest)| rest.trim_start());
        if self.fault.is_empty() {
            self.observe_storage(trace);
        }
        // Older runtimes wrap a failed offline host in this generic error.
        // Only the immediately preceding host diagnostic identifies the SDK.
        if kind == Kind::Shaders
            && trimmed == "error: no compatible d3d12 hardware adapter"
            && self.terminal == Some(StartupError::Agility)
            && self.sdk == Some(SdkFailure::Host)
        {
            self.sdk = None;
            return;
        }
        self.terminal = if trace.starts_with(
            "error larp_gpu::host: host device: no d3d12 device; command lists will not run error=",
        ) {
            self.sdk = (self.fault.is_empty() && trace.ends_with("(0x887e0003)"))
                .then_some(SdkFailure::Host);
            self.sdk.is_some().then_some(StartupError::Agility)
        } else {
            if trace.starts_with("info larp_gpu::host: host device: d3d12 device made")
                || trimmed.starts_with("error:")
            {
                self.sdk = None;
            }
            match trimmed {
                "error: the d3d12 sdk version configuration of the host exe is invalid."
                | "error: the d3d12 sdk version configuration of the host exe is invalid. (0x887e0003)" => {
                    Some(StartupError::Agility)
                }
                "error: no table of the pieces' functions for this build (pieces): streamed buffers cannot be bound" => {
                    Some(StartupError::GameBuild)
                }
                _ if matches!(kind, Kind::Play | Kind::Shaders) => d3d12_startup_error(&line.text),
                _ => None,
            }
        };
    }

    fn observe_storage(&mut self, trace: &str) {
        self.stderr_lines += 1;
        // Only fail_with_read reports a terminal zlib failure. A retry can
        // succeed, and the request's free-form name is not the file identity.
        if let Some(reason) =
            trace.strip_prefix("warn larp_hle::modules::dstorage: dstorage: request failed: ")
        {
            if let Some(failure) = ArchiveFailure::parse(reason, self.stderr_lines) {
                self.archive_failures = [self.archive_failures[1].take(), Some(failure)];
            } else {
                self.archive_failures = [None, None];
            }
        } else if let Some(fields) = trace.strip_prefix(
            "warn larp_hle::modules::dstorage::inflate_cache: dstorage: retried archive read \
             with zlib-rs archive=\"",
        ) {
            // Multiple streaming requests can be in flight for the same archive.
            if fields.ends_with(" recovered=true")
                && let Some((file, rest)) = fields.split_once("\" offset=")
            {
                let offset = rest
                    .split_once(' ')
                    .and_then(|(n, _)| n.parse::<u64>().ok());
                if self
                    .archive_failures
                    .iter()
                    .flatten()
                    .any(|p| p.file == file && offset.is_none_or(|n| p.offset == n))
                {
                    self.archive_failures = [None, None];
                }
            }
        }
    }

    fn archive_hint(&self, kind: Kind, code: Option<i32>) -> Option<&'static str> {
        // The title can spend several seconds writing its crash report.
        if kind != Kind::Play
            || code.map(|c| c as u32) != Some(0x8000_0003)
            || self.archive_fault?.0.elapsed() > Duration::from_secs(15)
        {
            return None;
        }
        let lower = self.fault.join("\n").to_ascii_lowercase();
        (!commit_failure(&lower) && !lower.contains("llvm error: out of memory"))
            .then_some(self.archive_fault?.1)
    }

    fn startup_error(&self, kind: Kind, code: Option<i32>, tail: &str) -> Option<StartupError> {
        if kind == Kind::Profile || self.panic.is_some() {
            return None;
        }
        match code.map(|raw| raw as u32) {
            Some(1) if tail.is_empty() => self
                .terminal
                .filter(|error| kind == Kind::Play || *error != StartupError::GameBuild),
            Some(0xE06D_7363) if kind == Kind::Play && self.sdk == Some(SdkFailure::Xdxr) => {
                let lower = tail.to_ascii_lowercase();
                (!commit_failure(&lower) && cpp_specific_hint(&lower).is_none())
                    .then_some(StartupError::Agility)
            }
            _ => None,
        }
    }
}

struct RunReport {
    exit: ExitStatus,
    pid: u32,
    started: u64,
    unknown_prepare: bool,
    compatibility_mode: bool,
    diagnostics: Diagnostics,
}

struct Output {
    app: AppHandle,
    log: File,
    status: Status,
}

impl Output {
    fn message(&mut self, message: impl Into<String>) {
        self.status.message = message.into();
        let _ = self.app.emit("process-status", &self.status);
    }

    fn lines(&mut self, lines: &[Line]) {
        for line in lines {
            let _ = writeln!(self.log, "[{}] {}", line.source, line.text);
        }
        let _ = self.app.emit("process-log", lines);
    }

    fn note(&mut self, text: impl Into<String>) {
        self.lines(&[Line {
            source: "launcher",
            text: text.into(),
        }]);
    }
}

impl Runner {
    pub fn busy(&self) -> bool {
        self.active.lock().unwrap().kind.is_some()
    }

    pub fn stop(&self) -> Result<()> {
        let mut active = self.active.lock().unwrap();
        if active.kind.is_some() {
            active.cancelled = true;
            if let Some(child) = active.child.as_mut()
                && child.try_wait()?.is_none()
            {
                child.kill().context("Stopping vodka.exe")?;
            }
        }
        Ok(())
    }

    pub fn start(
        &self,
        app: AppHandle,
        base: &Path,
        config: Config,
        kind: Kind,
        changes: Values,
    ) -> Result<()> {
        let mut active = self.active.lock().unwrap();
        ensure!(active.kind.is_none(), "An operation is already running");
        config.validate()?;
        let root = runtime_dir(&config.paths.larp_exe)?;
        // A portable config may have been created on an RTX machine. Only
        // change this launch, preserving the saved choices for that PC.
        let mut config = config;
        let nvidia = crate::hardware::detect().vendor_id == Some(0x10de);
        ensure!(
            kind != Kind::Profile || nvidia,
            "NVIDIA profile requires an NVIDIA GPU."
        );
        if !nvidia {
            config.launch.use_mfg_unlocker = false;
            config.launch.dlss_int8 = "off".into();
            config.launch.dlss_preset = DEFAULT.into();
        }
        let first = prepare_command(&config, &root, kind)?;
        if kind == Kind::Play {
            settings::save(&config.paths.data_dir, &changes)?;
        }
        let logs = base.join("logs");
        fs::create_dir_all(&logs)?;
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(logs.join("launcher.log"))?;
        let mut output = Output {
            app,
            log,
            status: Status {
                kind,
                active: true,
                message: String::new(),
                done: None,
                total: None,
                failed: false,
                cancelled: false,
                startup_error: None,
            },
        };
        *active = Active {
            kind: Some(kind),
            child: None,
            cancelled: false,
        };
        drop(active);
        let runner = self.clone();
        output.message(format!("Starting {}", kind.label()));
        thread::spawn(move || {
            output.note(format!(
                "{} • {}",
                kind.label(),
                config.paths.larp_exe.display()
            ));
            // Every adapter with its own driver version, so a mismatched
            // hybrid laptop's numbers are on record from the start.
            for line in crate::hardware::startup_gpu_lines(&crate::hardware::detect()) {
                output.note(line);
            }
            // A failed run that wrote a minidump names it in the notes; the
            // count is taken before the child starts.
            let dumps_before = crash_dump_count(&config.paths.data_dir);
            let result = runner.run(first, &config, &root, nvidia, &mut output);
            if kind == Kind::Play
                && config.launch.auto_minimize
                && let Some(window) = output.app.get_webview_window("main")
            {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            let mut active = runner.active.lock().unwrap();
            output.status.active = false;
            output.status.cancelled = active.cancelled;
            let message = if active.cancelled {
                if kind == Kind::Play {
                    "Game stopped".into()
                } else {
                    "Operation canceled".into()
                }
            } else {
                match result {
                    Ok(report) if report.exit.success() && report.compatibility_mode => {
                        "Shader translation finished in compatibility mode".into()
                    }
                    Ok(report)
                        if (report.exit.success()
                            && report.diagnostics.preparation.incomplete())
                            || (report.exit.code() == Some(1)
                                && report.diagnostics.preparation.cache_error) =>
                    {
                        output.status.failed = true;
                        if let Some(total) = report.diagnostics.preparation.no_shaders {
                            output.status.done = Some(total);
                            output.status.total = Some(total);
                        }
                        "Shader preparation incomplete".into()
                    }
                    Ok(report) if report.exit.success() => format!("{} finished", kind.label()),
                    Ok(report) if kind == Kind::Profile && report.exit.code() == Some(3) => {
                        "NVIDIA shader profile needs no changes".into()
                    }
                    Ok(report) => {
                        output.status.failed = true;
                        if kind == Kind::Play && device_removal(report.exit.code()) {
                            mark_safe_start(&config.paths.data_dir);
                        }
                        if !report.exit.success()
                            && kind != Kind::Profile
                            && crash_dump_count(&config.paths.data_dir) > dumps_before
                        {
                            let logs = config.paths.data_dir.join("logs");
                            output.note(format!(
                                "The run wrote a crash dump: {}. Attach it to any report.",
                                logs.display()
                            ));
                        }
                        if kind == Kind::Profile && report.exit.code() == Some(2) {
                            "NVIDIA shader profile requires administrator rights".into()
                        } else {
                            let (message, hardware_hint, startup_error) =
                                diagnose_exit(kind, &report, &root, &config.paths.data_dir);
                            output.status.startup_error = startup_error;
                            // A worker can finish out of order, so the checkpoint
                            // is a count, never the identity of a shader; only
                            // the failed child's own stderr names the fault site.
                            if kind == Kind::Shaders
                                && let Some(line) = preparation_checkpoint(
                                    report.exit.code(),
                                    output.status.done,
                                    output.status.total,
                                    &report.diagnostics.fault,
                                )
                            {
                                output.note(line);
                            }
                            if let Some(hint) = report
                                .diagnostics
                                .archive_hint(kind, report.exit.code())
                                .or(hardware_hint)
                            {
                                output.note(message);
                                hint.to_owned()
                            } else {
                                message
                            }
                        }
                    }
                    Err(error) => {
                        output.status.failed = true;
                        format!("{error:#}")
                    }
                }
            };
            output.note(&message);
            output.message(message);
            *active = Active::default();
        });
        Ok(())
    }

    fn run(
        &self,
        mut first: Command,
        config: &Config,
        root: &Path,
        nvidia: bool,
        output: &mut Output,
    ) -> Result<RunReport> {
        let kind = output.status.kind;
        if apply_truekeys_compat(
            &mut first,
            kind,
            &config.paths.game_dir,
            std::env::var_os(RAW_MOUSE_THREAD).as_deref(),
        ) {
            output.note(
                "TrueKeys files detected. Selected game-window mouse input for this launch (LARP_MOUSE_RAW_THREAD=0).",
            );
        }
        match kind {
            Kind::Play => {
                let bindings = &config.paths.bindings;
                if !bindings.as_os_str().is_empty() && !bindings.exists() {
                    output.note(format!(
                        "Saved key bindings file {} is missing. Using default bindings location.",
                        bindings.display()
                    ));
                }
                // The safe start (vodka-rdna f48ed06's launcher half, adapted):
                // after a Play ends in a device removal, the next Play runs
                // frame generation off for that one start — consumed at read,
                // so a safe start that is stopped leaves the start after it at
                // the player's settings (their fix for the kept-off bug).
                if take_safe_start(&config.paths.data_dir) {
                    first.env("LARP_FRAME_GENERATION", "off");
                    output.note(
                        "Last run ended in a GPU reset. Frame generation stays off for this one start; the next start uses your settings again.",
                    );
                }
                crate::pcsetup::repair_bundled_promoted_sidecars(config, root);
                warn_foreign_shaders(config, root, output);
                if nvidia {
                    ensure_nvprofile(&config.paths.larp_exe, root, output);
                }
            }
            Kind::Shaders => {
                crate::pcsetup::repair_bundled_promoted_sidecars(config, root);
                warn_foreign_shaders(config, root, output);
                first
                    .arg("prepare-shaders")
                    .arg(&config.paths.game_dir)
                    .args(prepare_args(&config.launch.prepare_mode));
            }
            Kind::Profile => {
                first.arg("nvprofile");
            }
        };
        let report = self.execute(
            first,
            output,
            kind == Kind::Play && config.launch.auto_minimize,
        )?;
        if kind == Kind::Profile
            && report.exit.code() == Some(2)
            && !self.active.lock().unwrap().cancelled
        {
            output.message("Applying NVIDIA shader profile (UAC prompt)…");
            if run_nvprofile_elevated(&config.paths.larp_exe, root) != NvProfileAttempt::Failed {
                let mut recheck = prepare_command(config, root, kind)?;
                recheck.arg("nvprofile");
                return self.execute(recheck, output, false);
            }
        }
        if kind == Kind::Shaders
            && !report.exit.success()
            && report.unknown_prepare
            && !self.active.lock().unwrap().cancelled
        {
            ensure!(
                config.launch.prepare_mode != "balanced",
                "Balanced requires a newer vodka.exe. Update or choose Fast or Full."
            );
            output.status.done = None;
            output.status.total = None;
            output.message("Translating shaders in compatibility mode");
            output.note("This runtime uses translate. Compatibility mode may leave the gameplay cache unchanged.");
            let mut fallback = prepare_command(config, root, kind)?;
            fallback
                .arg("translate")
                .arg(&config.paths.game_dir)
                .args(prepare_args(&config.launch.prepare_mode));
            let mut report = self.execute(fallback, output, false)?;
            report.compatibility_mode = true;
            return Ok(report);
        }
        Ok(report)
    }

    fn execute(
        &self,
        mut command: Command,
        output: &mut Output,
        minimize_window: bool,
    ) -> Result<RunReport> {
        let mut active = self.active.lock().unwrap();
        ensure!(!active.cancelled, "Operation canceled");
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let mut child = command.spawn().context("Starting vodka.exe")?;
        let pid = child.id();
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        active.child = Some(child);
        drop(active);

        if output.status.kind == Kind::Play {
            output.message("Game running");
            if minimize_window && let Some(window) = output.app.get_webview_window("main") {
                let _ = window.minimize();
            }
        } else if output.status.kind == Kind::Profile {
            output.message("Applying NVIDIA shader profile");
        } else if !output.status.message.starts_with("Translating") {
            output.message("Preparing shaders");
        }
        let (send, receive) = mpsc::channel();
        let error_send = send.clone();
        thread::spawn(move || read_lines(stdout, "stdout", send));
        thread::spawn(move || read_lines(stderr, "stderr", error_send));
        let mut unknown_prepare = false;
        let mut diagnostics = Diagnostics::default();
        let mut exit = None;
        let mut disconnected = false;
        let mut exited_at = None;
        while exit.is_none() || !disconnected {
            let mut lines = Vec::new();
            match receive.recv_timeout(Duration::from_millis(60)) {
                Ok(line) => lines.push(line),
                Err(mpsc::RecvTimeoutError::Disconnected) => disconnected = true,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
            for _ in 0..255 {
                match receive.try_recv() {
                    Ok(line) => lines.push(line),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
            let mut update = None;
            for line in &lines {
                let lower = line.text.to_ascii_lowercase();
                diagnostics.observe(output.status.kind, line, &lower);
                unknown_prepare |= unsupported_preparation(&lower);
                if output.status.kind == Kind::Shaders {
                    if let Some((done, total)) = progress(&line.text) {
                        output.status.done = Some(done);
                        output.status.total = Some(total);
                        update = Some(line.text.clone());
                    } else if lower.starts_with("containers ") || lower.starts_with("programs ") {
                        update = Some(line.text.clone());
                    }
                }
            }
            if !lines.is_empty() {
                output.lines(&lines);
            }
            if let Some(message) = update {
                output.message(message);
            }
            if exit.is_none() {
                exit = self
                    .active
                    .lock()
                    .unwrap()
                    .child
                    .as_mut()
                    .unwrap()
                    .try_wait()?;
                if exit.is_some() {
                    exited_at = Some(Instant::now());
                }
            }
            if exited_at.is_some_and(|time| time.elapsed() > Duration::from_secs(1)) {
                break;
            }
            if disconnected && exit.is_none() {
                thread::sleep(Duration::from_millis(60));
            }
        }
        self.active.lock().unwrap().child = None;
        Ok(RunReport {
            exit: exit.unwrap(),
            pid,
            started,
            unknown_prepare,
            compatibility_mode: false,
            diagnostics,
        })
    }
}

/// The loader appends one timestamped record per panic or fault. A stack alone
/// can exceed 24 lines, and the previous run can be just seconds old.
fn latest_crash_record(text: &str, pid: u32, started: u64) -> Option<&str> {
    // A title line may itself quote a timestamp. Only a complete header at
    // the start of a line can end the previous report.
    let mut end = text.len();
    text.rmatch_indices("unix time ")
        .find_map(|(start, marker)| {
            if start != 0 && !text[..start].ends_with('\n') {
                return None;
            }
            let (header, body) = text[start + marker.len()..end].split_once('\n')?;
            let (time, process) = header.trim_end().split_once(", process ")?;
            let process = process.parse::<u32>().ok()?;
            let time = time.parse::<u64>().ok()?;
            end = start;
            (process == pid && time >= started).then_some(body.trim())
        })
}

fn crash_tail(report: &RunReport, root: &Path, data_dir: &Path) -> String {
    // Prefer the child's own output. It survives a fault before the file was flushed.
    if !report.diagnostics.fault.is_empty() {
        return report.diagnostics.fault.join("\n");
    }
    [data_dir, root]
        .into_iter()
        .filter(|dir| !dir.as_os_str().is_empty())
        .find_map(|dir| {
            let mut file = File::open(dir.join("7952987A").join("crashes.log")).ok()?;
            let start = file.metadata().ok()?.len().saturating_sub(64 * 1024);
            file.seek(SeekFrom::Start(start)).ok()?;
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).ok()?;
            latest_crash_record(&String::from_utf8_lossy(&bytes), report.pid, report.started)
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

fn diagnose_exit(
    kind: Kind,
    report: &RunReport,
    root: &Path,
    data_dir: &Path,
) -> (String, Option<&'static str>, Option<StartupError>) {
    let tail = crash_tail(report, root, data_dir);
    let code = report.exit.code();
    let diagnostics = &report.diagnostics;
    // Keep the original diagnosis in launcher.log even when the UI offers recovery.
    let message = diagnose_run(kind, code, diagnostics.panic.as_deref(), &tail);
    // The caller keeps the original diagnosis in launcher.log and shows this hint instead.
    let hardware_hint = hardware_error_hint(code, recent_hardware_errors);
    (
        message,
        hardware_hint,
        diagnostics.startup_error(kind, code, &tail),
    )
}

/// Windows logged CPU or RAM hardware errors (WHEA-Logger) in the last day.
fn recent_hardware_errors() -> bool {
    crate::pcsetup::whea_errors(24).is_some_and(|n| n > 0)
}

/// Access violations and illegal instructions in the same day as WHEA-Logger
/// CPU or RAM errors point at unstable hardware, not the GPU driver (vodka
/// #3505, via PR #3512, adapted to this fork's flat launcher modules).
fn hardware_error_hint(
    code: Option<i32>,
    recent_errors: impl FnOnce() -> bool,
) -> Option<&'static str> {
    matches!(code.map(|c| c as u32), Some(0xC000_0005 | 0xC000_001D))
        .then(recent_errors)?
        .then_some("VODKA crashed and Windows logged CPU or RAM hardware errors (WHEA-Logger) today. An unstable CPU or RAM (overclock, XMP/EXPO, PBO) is the likely cause, not the GPU driver: reset the BIOS to defaults or lower the CPU clock, then try again. Details: PC Setup.")
}

/// VODKA stopped on an internal error of its own (a Rust panic). Those also
/// end with 0xC0000409 (a panic on a thread that cannot unwind) or exit code
/// 101, which must not be reported as a VRAM, pagefile or GPU problem.
fn diagnose_panic(kind: Kind, code: Option<i32>, panic: &str) -> String {
    let code = code
        .map(|raw| format!(" ({:#010x})", raw as u32))
        .unwrap_or_default();
    let mut at: String = panic.chars().take(160).collect();
    if at.len() < panic.len() {
        at.push('…');
    }
    format!(
        "{} stopped on an internal VODKA error{code}: {at}. Update VODKA to the latest version; if it still happens, report it on GitHub with your logs (Console → Open Logs Folder).",
        kind.label()
    )
}

/// The primary exception when it differs from the exit status (an access
/// violation can end the process as exit 0xC0000409), with its fault site.
fn primary_exception(exit: u32, lower: &str) -> Option<(u32, Option<(&str, u64)>)> {
    let header = lower.lines().rev().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("larp: ")
            .unwrap_or(line)
            .strip_prefix("unhandled exception ")
    })?;
    let (reported, location) = header.split_once(" at ")?;
    let code = u32::from_str_radix(reported.strip_prefix("0x")?, 16).ok()?;
    if code == exit {
        return None;
    }
    let site = location.split_whitespace().next().and_then(|token| {
        let (module, offset) = token.rsplit_once("+0x")?;
        if token.len() > 120 || module.is_empty() || !offset.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        Some((module, u64::from_str_radix(offset, 16).ok()?))
    });
    Some((code, site))
}

/// Match only the last unhandled exception header, never a caller or a
/// first-chance exception. The loader prints optional details after the site.
fn fault_site(lower: &str, code: u32) -> Option<(&str, u64)> {
    let header = lower.lines().rev().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("larp: ")
            .unwrap_or(line)
            .strip_prefix("unhandled exception ")
    })?;
    let (reported, location) = header.split_once(" at ")?;
    if u32::from_str_radix(reported.strip_prefix("0x")?, 16).ok()? != code {
        return None;
    }
    let token = location.split_whitespace().next()?;
    let (module, offset) = token.rsplit_once("+0x")?;
    if token.len() > 120 || module.is_empty() || !offset.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some((module, u64::from_str_radix(offset, 16).ok()?))
}

/// What a failed shader-preparation run died with, paired with the count it
/// last reported: "Shader preparation stopped: last progress {done}/{total},
/// exit 0x{exit:08X}[, exception 0x{code:08X}][, at {module}+0x{offset}]".
/// Workers can finish out of order, so this checkpoint is a count, never the
/// identity of a shader; only the failed child's own stderr names the site
/// (vodka PR #3438, adapted onto this fork's process pipeline).
fn preparation_checkpoint(
    exit: Option<i32>,
    done: Option<u64>,
    total: Option<u64>,
    fault: &[String],
) -> Option<String> {
    let (exit, done, total) = (exit? as u32, done?, total?);
    if exit == 0 || total == 0 || done > total {
        return None;
    }
    let lower = fault.join("\n").to_ascii_lowercase();
    let (code, site) = primary_exception(exit, &lower).unwrap_or((exit, fault_site(&lower, exit)));
    let mut line =
        format!("Shader preparation stopped: last progress {done}/{total}, exit 0x{exit:08X}");
    if code != exit {
        line.push_str(&format!(", exception 0x{code:08X}"));
    }
    if let Some((module, offset)) = site {
        line.push_str(&format!(", at {module}+0x{offset:x}"));
    }
    Some(line)
}

fn commit_failure(lower: &str) -> bool {
    lower.contains("os error 1455")
        || lower.contains("paging file is too small")
        || lower.contains("windows commit limit reached")
}

// log_crash writes one header followed only by optional title output. Never
// pick a quoted header or one preceding another fault in the same record.
fn loader_failure_header(tail: &str) -> Option<&str> {
    let mut lines = tail.lines();
    let header = lines.next()?;
    lines
        .all(|line| line.trim_start().starts_with("title said:"))
        .then_some(header)
}

// hodenbaer (#1507). host::fail appends GetDeviceRemovedReason after the
// operation and DRED, before any free-form debug message. Keep only the code.
fn removal_reason(header: &str) -> Option<&'static str> {
    let failure = header.strip_prefix("larp: host GPU failure: ")?;
    // New runtimes put the queried HRESULT first. Do not search arbitrary
    // breadcrumbs or debug-layer text for a lookalike field.
    if let Some(fields) = failure.strip_prefix("removed_hr=0x") {
        let (code, _) = fields.split_once("; ")?;
        return removal_name(code);
    }
    let mut fields = failure.split("; ").skip(1).take_while(|field| {
        !field.starts_with("debug layer:") && !field.starts_with("no debug layer messages")
    });
    let reason = fields.find_map(|field| field.strip_prefix("device removed: "))?;
    // Require one complete HRESULT in the final field, even on localized hosts.
    if fields.next().is_some() {
        return None;
    }
    let (description, code) = reason.rsplit_once(" (0x")?;
    if description.trim().is_empty() || description.contains("0x") || description.contains("0X") {
        return None;
    }
    removal_name(code.strip_suffix(')')?)
}

fn removal_name(code: &str) -> Option<&'static str> {
    match code {
        "887A0006" => Some("DXGI_ERROR_DEVICE_HUNG (0x887A0006)"),
        "887A0007" => Some("DXGI_ERROR_DEVICE_RESET (0x887A0007)"),
        "887A0020" => Some("DXGI_ERROR_DRIVER_INTERNAL_ERROR (0x887A0020)"),
        _ => None,
    }
}

fn diagnose_run(kind: Kind, code: Option<i32>, panic: Option<&str>, crash_tail: &str) -> String {
    let Some(raw) = code else {
        return format!("{} ended unexpectedly", kind.label());
    };
    let hex = raw as u32;
    if kind == Kind::Play
        && hex == 0xC000_0409
        && let Some(import) = loader_failure_header(crash_tail).and_then(trapped_import)
    {
        return format!(
            "VODKA could not resolve the import {import} (0xC0000409). See launcher.log for details."
        );
    }
    // d3d12x::host_gpu_failed exits with DEVICE_REMOVED even when the
    // device reported a more specific reason for this failure.
    if kind == Kind::Play
        && hex == 0x887A_0005
        && let Some(reason) = loader_failure_header(crash_tail).and_then(removal_reason)
    {
        return format!("GPU failure (0x887A0005). {reason}.");
    }
    if matches!(hex, 0x887A_0005..=0x887A_0007) {
        return format!(
            "GPU failure (0x{hex:08X}). Check the driver and see launcher.log for details."
        );
    }
    let lower = crash_tail.to_ascii_lowercase();
    if commit_failure(&lower) {
        return "Windows ran out of virtual memory / pagefile (os error 1455): Your Windows commit limit was exhausted. Set Windows pagefile to System Managed in PC Setup (with 20+ GB free on your Windows drive), close heavy background apps, and restart Windows.".into();
    }
    if lower.contains("llvm error: out of memory") {
        return format!(
            "{} stopped because LLVM ran out of memory (0x{hex:08X}). Close heavy apps and check the Windows pagefile.",
            kind.label()
        );
    }
    // Mip and audio workers can recover from panics. A subsequent fault,
    // GPU failure or unrelated exit code takes precedence over that panic.
    if matches!(hex, 101 | 0xC000_0409) && !lower.contains("unhandled exception ") {
        if lower.contains("host gpu failure")
            || lower.contains("device removed")
            || ["0x887a0005", "0x887a0006", "0x887a0007"]
                .iter()
                .any(|code| lower.contains(code))
        {
            return format!(
                "{} stopped after a reported GPU failure (exit 0x{hex:08X}). Check launcher.log for the device error.",
                kind.label()
            );
        }
        if let Some(panic) = panic {
            return diagnose_panic(kind, code, panic);
        }
    }
    let site = fault_site(&lower, hex);
    let module = site.map_or("", |(name, _)| name);
    let game_offset = site.and_then(|(name, offset)| {
        (name.starts_with("larp-image-") && name.ends_with(".dll")).then_some(offset)
    });
    match hex {
        0xC000_001D => {
            let location = site
                .map(|(name, offset)| format!(" at {name}+0x{offset:x}"))
                .unwrap_or_default();
            format!(
                "{} stopped on an illegal instruction (0xC000001D){location}. Include your CPU model and launcher.log in the report (Console → Open Logs Folder).",
                kind.label()
            )
        }
        0xC000_0005 if kind == Kind::Shaders && module == "amdxc64.dll" => {
            "AMD shader compiler crashed (0xC0000005). Update your Radeon driver. If it happens again, share launcher.log.".into()
        }
        0xC000_0005 if kind == Kind::Shaders => {
            "Shader preparation crashed (0xC0000005). Click Prepare Shaders again: finished shaders are kept, so it continues where it stopped. If it keeps crashing, update your GPU driver, set your Windows pagefile to System Managed, and close other heavy apps.".into()
        }
        0xC000_0005 => {
            if matches!(game_offset, Some(0x2215c35 | 0x23cf683)) {
                "30-Second Hang Watchdog (0xC0000005): A game frame or shader/pipeline compile stalled for over 30s. Click Play again — compiled shaders are already saved. If it happens mid-game, close heavy background apps and check crashes.log.".into()
            } else if module == "amdxc64.dll" {
                "Crash (0xC0000005 in AMD shader compiler): Update your AMD Radeon driver, try Series S, and share launcher.log if the crash repeats.".into()
            } else if matches!(module, "nvwgf2umx.dll" | "sl.interposer.dll") || module.contains("mfgunlocker") {
                "Crash (0xC0000005 in NVIDIA / Frame Gen driver): Try turning off Built-in MFG-Unlocker or Frame Generation, and update your NVIDIA driver.".into()
            } else if game_offset.is_some() {
                "Crash (0xC0000005 inside game code): Check that your Windows pagefile is System Managed (at least 2x RAM) and verify your game .rpf files are not corrupted.".into()
            } else {
                "Crash (0xC0000005 access violation): Try disabling Built-in MFG-Unlocker in Settings -> Upscaling, ensure Windows pagefile is System Managed, and check crashes.log in Open Logs Folder.".into()
            }
        }
        0xC000_0409 => {
            format!("{} stopped unexpectedly (0xC0000409). This code alone does not identify the cause. Check launcher.log for the last error (Console → Open Logs Folder).", kind.label())
        }
        0x8000_0003 => {
            if game_offset == Some(0x3e42541) {
                "Game Assertion (0x80000003): Missing data\\ttdb\\graphics\\ttdb_graphics.ttpf in your game folder. Re-verify your game dump.".into()
            } else if matches!(game_offset, Some(0x2237178 | 0x2237320)) {
                "Game Assertion (0x80000003): Missing or corrupted appdata0.rpf. Ensure game_scarlett_master.exe is in the same folder as your .rpf files.".into()
            } else if game_offset == Some(0x2219650) {
                "Game assertion at +0x2219650 (0x80000003). If you use Native/DLAA on Series S, try Quality or Performance. Otherwise check crashes.log for details.".into()
            } else if matches!(game_offset, Some(0x1ce6e13 | 0x29defb1)) {
                "Game Assertion (0x80000003): Corrupted or truncated .rpf archive in your game folder. Re-copy your game files.".into()
            } else if matches!(game_offset, Some(0x2215c35 | 0x23cf683)) {
                "30-Second Hang Watchdog (0x80000003): First-time shader/pipeline compile took over 30s. Simply click Play again — compiled shaders are already saved!".into()
            } else {
                "Game Assertion / Breakpoint (0x80000003): Check data\\7952987A\\crashes.log for the +0x offset, or verify your game files.".into()
            }
        }
        0xE06D_7363 => diagnose_cpp_exception(kind, crash_tail),
        78 => {
            "Unsupported GPU (exit 78): Your GPU does not support DirectX 12 Hardware Ray Tracing (DXR), which the game requires (RTX 20-series / RX 6000-series or newer).".into()
        }
        _ => format!("{} ended with exit code {raw} ({hex:#010x})", kind.label()),
    }
}

/// An unhandled C++ exception (0xE06D7363): thrown by the game or by a graphics
/// component (driver, Streamline, frame generation). VODKA's crash line names
/// what was thrown; it is shown, with a hint for the causes it points to.
fn diagnose_cpp_exception(kind: Kind, crash_tail: &str) -> String {
    let lower = crash_tail.to_ascii_lowercase();
    let thrown = crash_tail
        .lines()
        .find(|l| l.contains("0xe06d7363") || l.contains("0xE06D7363"))
        .and_then(|l| l.split_once("(C++ "))
        .map(|(_, rest)| {
            rest.trim_end_matches(')')
                .trim_end_matches(" thrown")
                .to_owned()
        });
    let said = crash_tail
        .lines()
        .filter_map(|l| l.trim().strip_prefix("title said:"))
        .map(str::trim)
        .find(|l| !l.is_empty());
    let mut message = format!(
        "{} stopped on an error the game or a graphics component did not handle (0xE06D7363)",
        kind.label()
    );
    if let Some(said) = said {
        let said: String = said.chars().take(140).collect();
        message.push_str(&format!(": the game said \"{said}\""));
    } else if let Some(thrown) = thrown {
        message.push_str(&format!(" ({thrown})"));
    }
    message.push_str(". ");
    let hint = if let Some(hint) = cpp_specific_hint(&lower) {
        hint
    } else if lower.lines().next().is_some_and(sdk_throw) {
        "Direct3D 12 reported an invalid SDK configuration (0x887E0003). Check the Agility SDK in Runtimes."
    } else {
        "Update your GPU driver, try with Frame Generation and Built-in MFG-Unlocker off, and click Play again. If it keeps happening, report it on GitHub with your logs (Console -> Open Logs Folder)."
    };
    message.push_str(hint);
    message
}

fn sdk_throw(line: &str) -> bool {
    let header = line.strip_prefix("larp: ").unwrap_or(line);
    header.starts_with("unhandled exception 0xe06d7363 at ")
        && header.ends_with(" (c++ .j = 0x887e0003 thrown)")
}

fn cpp_specific_hint(lower: &str) -> Option<&'static str> {
    if lower.contains("887a0005") || lower.contains("887a0006") || lower.contains("887a0007") {
        Some(
            "The GPU driver reset: update your graphics driver, use Series S on 8 GB cards, and close browsers and overlays.",
        )
    } else if lower.contains("8007000e")
        || lower.contains("bad_alloc")
        || lower.contains("out of memory")
    {
        Some(
            "Windows ran out of memory: set your pagefile to System Managed and close other heavy apps.",
        )
    } else if lower.contains("sl.") || lower.contains("mfgunlocker") || lower.contains("nvngx") {
        Some(
            "It came from DLSS / Frame Generation: turn off Built-in MFG-Unlocker or Frame Generation and update your NVIDIA driver.",
        )
    } else {
        None
    }
}

#[cfg(test)]
mod tests_contract;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_dumps_prune_to_the_newest_five_and_count_grows() {
        // (16B's lost b33a54d, recovered: the folder keeps the newest five
        // dumps, pruned before each run, and the failed-run note rides on
        // the count growing.)
        let temp = tempfile::tempdir().unwrap();
        let logs = temp.path().join("logs");
        fs::create_dir_all(&logs).unwrap();
        assert_eq!(crash_dump_count(temp.path()), 0);
        for i in 0..7 {
            let dump = logs.join(format!("crash-{i}.dmp"));
            fs::write(&dump, b"").unwrap();
            // Distinct mtimes: the newest five must be 2..6, so 0 and 1 go.
            let at = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i);
            let file = std::fs::File::options().write(true).open(&dump).unwrap();
            file.set_modified(at).unwrap();
        }
        prune_crash_dumps(&logs);
        assert_eq!(crash_dump_count(temp.path()), 5);
        assert!(!logs.join("crash-0.dmp").exists());
        assert!(!logs.join("crash-1.dmp").exists());
        assert!(logs.join("crash-6.dmp").exists());
        // Anything else in the folder is not a dump to prune.
        fs::write(logs.join("play.log"), b"log").unwrap();
        prune_crash_dumps(&logs);
        assert!(logs.join("play.log").exists());
    }

    #[test]
    fn safe_start_arms_on_device_removal_only_and_takes_once() {
        // (vodka-rdna f48ed06, adapted: near misses never arm a safe start, and
        // the marker is consumed at read so a stopped safe start keeps the
        // start after it at the player's settings.)
        for armed in [0x887a0005_u32, 0x887a0006, 0x887a0007] {
            assert!(device_removal(Some(armed as i32)));
        }
        for miss in [0x887a0004_u32, 1, 101, 0xc0000409] {
            assert!(!device_removal(Some(miss as i32)));
        }
        assert!(!device_removal(None));
        let temp = tempfile::tempdir().unwrap();
        assert!(!take_safe_start(temp.path())); // nothing marked yet
        mark_safe_start(temp.path());
        assert!(take_safe_start(temp.path())); // the once-only take
        assert!(!take_safe_start(temp.path())); // and never twice
        let empty = Path::new("");
        mark_safe_start(empty); // no data dir configured: nothing to write
        assert!(!take_safe_start(empty));
    }

    #[test]
    fn preparation_failure_pairs_progress_with_the_same_child_fault() {
        // (vodka PR #3438: the count pairs with the failed worker's own stderr,
        // never another worker's, and a mismatched exception outranks the exit.)
        let fault = ["larp: unhandled exception 0xc0000005 at nvwgf2umx.dll+0x1285ed1".to_owned()];
        let exit = Some(0xc0000409_u32 as i32);
        let note = preparation_checkpoint(exit, Some(21912), Some(25985), &fault).unwrap();
        assert!(
            note.contains("21912/25985, exit 0xC0000409, exception 0xC0000005"),
            "{note}"
        );
        assert!(note.ends_with("nvwgf2umx.dll+0x1285ed1"), "{note}");
        let other = preparation_checkpoint(Some(1), Some(4), Some(4), &fault).unwrap();
        assert!(!other.contains("nvwgf2umx"), "{other}");
        assert_eq!(
            preparation_checkpoint(Some(0), Some(4), Some(4), &fault),
            None
        );
        assert_eq!(preparation_checkpoint(exit, None, Some(4), &fault), None);
        assert_eq!(preparation_checkpoint(exit, Some(5), Some(4), &fault), None);
        assert_eq!(preparation_checkpoint(exit, Some(0), Some(0), &fault), None);
    }

    #[test]
    fn profile_command_noop_is_distinct_from_an_applied_profile() {
        // (PR #3548, adapted: exit 3 is unavailable, not success.)
        assert_eq!(
            NvProfileAttempt::from_exit_code(Some(0)),
            NvProfileAttempt::Applied
        );
        assert_eq!(
            NvProfileAttempt::from_exit_code(Some(3)),
            NvProfileAttempt::Unavailable
        );
        for code in [None, Some(1), Some(2), Some(1223)] {
            assert_eq!(
                NvProfileAttempt::from_exit_code(code),
                NvProfileAttempt::Failed
            );
        }
    }

    const HOST: &str = "2026-12-12T10:41:33.655710Z ERROR larp_gpu::host: host device: no D3D12 device; command lists will not run error=Fehler (0x887E0003)";
    const SDK: &str = "Error: The D3D12 SDK version configuration of the host exe is invalid.";
    const INIT: &str = "Error: VODKA could not initialize Direct3D 12 (0x80004005).";
    const BARRIERS: &str = "Error: VODKA requires Direct3D 12 enhanced barriers (0x887A0004).";
    const PIECES: &str = "Error: no table of the pieces' functions for this build (pieces): streamed buffers cannot be bound";
    const THROW: &str = "larp: unhandled exception 0xe06d7363 at KERNELBASE.dll+0xc56ca (C++ .J = 0x887e0003 thrown)";
    const XDXR: &str = "  title said: D3D12 XDXR Error:";
    const CPP: i32 = 0xE06D_7363_u32 as i32;

    fn diagnostics_for(kind: Kind, stderr: &[&str]) -> Diagnostics {
        let mut diagnostics = Diagnostics::default();
        let (send, receive) = mpsc::channel();
        read_lines(stderr.join("\r\n").as_bytes(), "stderr", send);
        for line in receive {
            diagnostics.observe(kind, &line, &line.text.to_ascii_lowercase());
        }
        diagnostics
    }

    fn diagnostics(stderr: &[&str]) -> Diagnostics {
        diagnostics_for(Kind::Play, stderr)
    }

    fn recovery(kind: Kind, code: i32, stderr: &[&str]) -> Option<StartupError> {
        let d = diagnostics_for(kind, stderr);
        d.startup_error(kind, Some(code), &d.fault.join("\n"))
    }

    const PACKS_FAILURE: &str = "2026-12-12T12:06:13.169408Z  WARN larp_hle::modules::dstorage: dstorage: request failed: zlib (invalid stored block lengths) options=0x1 archive=\"packs.rpf\" offset=4166680592 source_size=426 read=426 destination_size=672 intermediate_size=0 tag=0 name=\"\" hr=0x8007000d";
    const RETRY: &str = "WARN larp_hle::modules::dstorage::inflate_cache: dstorage: retried archive read with zlib-rs archive=\"packs.rpf\" offset=4166680592 requested=426 read=426 trailer_read=0 digest=abcd changed=false written=672 recovered=true";
    const BREAK: &str =
        "larp: unhandled exception 0x80000003 at larp-image-b99f876b74d4a77f.dll+0x4da6315";
    const BREAK_EXIT: Option<i32> = Some(0x8000_0003_u32 as i32);

    #[test]
    fn repeated_zero_reads_require_matching_terminal_archive_failures() {
        let zero = PACKS_FAILURE
            .replace(
                "invalid stored block lengths",
                "archive record was all zeros on both reads",
            )
            .replace("packs.rpf", "levels.rpf")
            .replace("4166680592", "36605364336")
            .replace("426", "31");
        let second = zero
            .replace("36605364336", "36605362192")
            .replace("=31 ", "=2136 ");
        let hint = |lines: &[&str]| diagnostics(lines).archive_hint(Kind::Play, BREAK_EXIT);
        let expected = "The game read only zeros from a compressed archive entry twice. Verify your game files and check the storage drive.";
        assert_eq!(hint(&[&zero, &second, BREAK]), Some(expected));
        let terrain = second.replace("levels.rpf", "ttdb_terrain_image_based_0_1.ttpf");
        assert_eq!(hint(&[&terrain, &terrain, BREAK]), Some(expected));
        assert_eq!(hint(&[&zero, BREAK]), None);
        let same_offset = RETRY.replace("4166680592", "36605364336");
        let same_file = RETRY.replace("packs.rpf", "levels.rpf");
        let recovered = same_offset.replace("packs.rpf", "levels.rpf");
        assert_eq!(hint(&[&zero, &second, &recovered, BREAK]), None);
        for other in [RETRY, &same_offset, &same_file] {
            assert_eq!(hint(&[&zero, &second, other, BREAK]), Some(expected));
        }
        let mixed = zero.replace("levels.rpf", "packs.rpf");
        let unrelated = RETRY.replace("4166680592", "4166668784");
        assert_eq!(
            hint(&[&mixed, PACKS_FAILURE, &unrelated, BREAK]),
            hint(&[PACKS_FAILURE, PACKS_FAILURE, BREAK])
        );
        assert_eq!(
            hint(&[&zero, &second, BREAK, "title said: os error 1455"]),
            None
        );
        assert_eq!(hint(&[&zero, PACKS_FAILURE, BREAK]), None);
        for invalid in [
            zero.replace("read=31 ", "read=30 "),
            zero.replace(
                "archive record was all zeros on both reads",
                "unknown compression method",
            ),
            zero.replace("options=0x1", "options=0x400001"),
            zero.replace("levels.rpf", "other.bin"),
            zero.replace("0x8007000d", "0x80070057"),
            format!("INFO title: {zero}"),
        ] {
            assert_eq!(hint(&[&zero, &invalid, BREAK]), None, "{invalid}");
        }
        let d = diagnostics(&[&zero, &second, BREAK]);
        assert_eq!(d.archive_hint(Kind::Shaders, BREAK_EXIT), None);
        assert_eq!(d.archive_hint(Kind::Play, Some(1)), None);
    }

    #[test]
    fn packs_hint_requires_terminal_file_failures_before_the_game_breakpoint() {
        let other = PACKS_FAILURE.replace("4166680592", "4166681024");
        let first = BREAK.replace("unhandled", "first-chance");
        let retry = RETRY.replace(
            "written=672 recovered=true",
            "recovered=false reason=\"invalid stored block lengths\"",
        );
        // Ten failures in #927, each with its own retry on development builds.
        let mut lines = [&retry[..], PACKS_FAILURE, &retry, &other].repeat(5);
        lines.push(&first);
        lines.extend(["  #0  larp-image-b99f876b74d4a77f.dll+0x4da6315"; 40]);
        lines.extend([BREAK, "INFO title: BacktraceBreakpad"]);
        let d = diagnostics(&lines);
        assert_eq!(
            d.archive_hint(Kind::Play, BREAK_EXIT),
            Some("The game could not read packs.rpf. Verify your game files and try again.")
        );
        assert_eq!(d.archive_hint(Kind::Shaders, BREAK_EXIT), None);
        assert_eq!(d.archive_hint(Kind::Profile, BREAK_EXIT), None);
        assert_eq!(
            d.archive_hint(Kind::Play, Some(0xc0000005_u32 as i32)),
            None
        );
        assert_eq!(d.archive_hint(Kind::Play, None), None);
        assert_eq!(d.fault, [BREAK.trim_start_matches("larp: ")]);

        let hint = |lines: &[&str]| diagnostics(lines).archive_hint(Kind::Play, BREAK_EXIT);
        let other_record = RETRY.replace("4166680592", "4166668784");
        assert!(hint(&[PACKS_FAILURE, &other, &other_record, BREAK]).is_some());
        let unrelated = BREAK.replace("4da6315", "4da63150");
        for lines in [
            vec![BREAK],
            vec![PACKS_FAILURE, BREAK],
            vec![&retry, &retry, BREAK],
            vec![RETRY, RETRY, BREAK],
            vec![PACKS_FAILURE, &other, RETRY, BREAK],
            vec![PACKS_FAILURE, &other, &first],
            vec![BREAK, PACKS_FAILURE, &other],
            vec![PACKS_FAILURE, &other, &unrelated, BREAK],
            vec![PACKS_FAILURE, &other, BREAK, &unrelated],
            vec![PACKS_FAILURE, &other, BREAK, "title said: os error 1455"],
        ] {
            assert_eq!(hint(&lines), None, "{lines:?}");
        }
        for failure in [
            PACKS_FAILURE.replace("archive=\"packs.rpf\" ", ""),
            PACKS_FAILURE
                .replace("packs.rpf", "other.rpf")
                .replace("name=\"\"", "name=\"packs.rpf\""),
            PACKS_FAILURE.replace("options=0x1", "options=0x400001"),
            PACKS_FAILURE.replace("0x8007000d", "0x80070057"),
            PACKS_FAILURE.replace("zlib (invalid stored block lengths)", "zlib before BCPack"),
            format!("INFO title: {PACKS_FAILURE}"),
        ] {
            assert_eq!(hint(&[PACKS_FAILURE, &failure, BREAK]), None, "{failure}");
        }
        for fault in [
            unrelated,
            BREAK.replace("larp-image-", "other-"),
            BREAK.replace("0x80000003", "0xc0000005"),
        ] {
            assert_eq!(hint(&[PACKS_FAILURE, &other, &fault]), None, "{fault}");
        }
    }

    #[test]
    fn packs_evidence_is_recent_and_scoped_to_one_childs_stderr() {
        let observe = |d: &mut Diagnostics, source, text: &str| {
            d.observe(
                Kind::Play,
                &Line {
                    source,
                    text: text.into(),
                },
                &text.to_ascii_lowercase(),
            );
        };
        for stdout in 0..3 {
            let mut d = Diagnostics::default();
            for (i, text) in [PACKS_FAILURE, PACKS_FAILURE, BREAK]
                .into_iter()
                .enumerate()
            {
                observe(&mut d, if i == stdout { "stdout" } else { "stderr" }, text);
            }
            assert_eq!(d.archive_hint(Kind::Play, BREAK_EXIT), None);
        }
        let mut stale = diagnostics(&[PACKS_FAILURE, PACKS_FAILURE]);
        stale.archive_failures[0].as_mut().unwrap().at -= Duration::from_secs(3);
        observe(&mut stale, "stderr", BREAK);
        assert_eq!(stale.archive_hint(Kind::Play, BREAK_EXIT), None);
        let mut busy = diagnostics(&[PACKS_FAILURE, PACKS_FAILURE]);
        for _ in 0..64 {
            observe(&mut busy, "stderr", "INFO title: running");
        }
        observe(&mut busy, "stderr", BREAK);
        assert_eq!(busy.archive_hint(Kind::Play, BREAK_EXIT), None);
        let mut late = diagnostics(&[PACKS_FAILURE, PACKS_FAILURE, BREAK]);
        late.archive_fault.as_mut().unwrap().0 -= Duration::from_secs(16);
        assert_eq!(late.archive_hint(Kind::Play, BREAK_EXIT), None);
    }

    #[test]
    fn startup_recovery_is_separate_from_the_original_process_message() {
        for (error, key) in [
            (Some(StartupError::Agility), serde_json::json!("agility")),
            (
                Some(StartupError::D3d12(0x8000_4005)),
                serde_json::json!({ "d3d12": 0x8000_4005_u32 }),
            ),
            (
                Some(StartupError::EnhancedBarriers),
                serde_json::json!("enhancedBarriers"),
            ),
            (
                Some(StartupError::GameBuild),
                serde_json::json!("gameBuild"),
            ),
            (None, serde_json::Value::Null),
        ] {
            let status = serde_json::to_value(Status {
                kind: Kind::Play,
                active: false,
                failed: true,
                cancelled: false,
                message: THROW.into(),
                done: None,
                total: None,
                startup_error: error,
            })
            .unwrap();
            assert_eq!(status["message"], THROW);
            assert_eq!(status["startupError"], key);
        }
    }

    #[test]
    fn startup_recovery_requires_the_terminal_stderr_of_the_right_command() {
        for line in [HOST, SDK, &format!("{SDK} (0x887E0003)")] {
            for kind in [Kind::Play, Kind::Shaders] {
                assert_eq!(recovery(kind, 1, &[line]), Some(StartupError::Agility));
            }
        }
        assert_eq!(
            recovery(Kind::Play, 1, &[PIECES]),
            Some(StartupError::GameBuild)
        );
        assert_eq!(recovery(Kind::Shaders, 1, &[PIECES]), None);
        for text in [HOST, SDK, PIECES, INIT, BARRIERS] {
            assert_eq!(recovery(Kind::Profile, 1, &[text]), None);
            assert_eq!(
                recovery(Kind::Play, 1, &[text, "Error: missing file"]),
                None
            );
            assert_eq!(
                recovery(Kind::Play, 1, &["panicked at main.rs:1", text]),
                None
            );
            assert_eq!(recovery(Kind::Play, 1, &[THROW, text]), None);
            for code in [0, 78, 101, 0xC000_0005_u32 as i32, CPP] {
                assert_eq!(recovery(Kind::Play, code, &[text]), None);
            }
            let mut d = Diagnostics::default();
            d.observe(
                Kind::Play,
                &Line {
                    source: "stdout",
                    text: text.into(),
                },
                &text.to_ascii_lowercase(),
            );
            assert_eq!(d.startup_error(Kind::Play, Some(1), ""), None);
        }
        for text in [
            "build          unknown (abc)",
            "Error: unrelated (0x887E0003)",
            &HOST.replace("887E0003", "887A0005"),
            &format!("INFO title: {HOST}"),
            &format!("title said: {PIECES}"),
            &format!("{PIECES} (ignored)"),
        ] {
            assert_eq!(recovery(Kind::Play, 1, &[text]), None, "{text}");
        }
    }

    #[test]
    fn startup_recovery_matches_explicit_d3d12_play_and_preparation_failures() {
        assert_eq!(
            recovery(Kind::Play, 1, &[HOST, INIT]),
            Some(StartupError::D3d12(0x8000_4005))
        );
        assert_eq!(
            recovery(Kind::Play, 1, &[INIT, BARRIERS]),
            Some(StartupError::EnhancedBarriers)
        );
        let generic = INIT.replace("80004005", "887A0004");
        assert_eq!(
            recovery(Kind::Play, 1, &[&generic]),
            Some(StartupError::D3d12(0x887A_0004))
        );
        for (text, expected) in [
            (INIT, StartupError::D3d12(0x8000_4005)),
            (BARRIERS, StartupError::EnhancedBarriers),
        ] {
            assert_eq!(recovery(Kind::Shaders, 1, &[text]), Some(expected));
            assert_eq!(recovery(Kind::Shaders, 1, &[HOST, text]), Some(expected));
            assert_eq!(recovery(Kind::Shaders, 0, &[text]), None);
            assert_eq!(
                recovery(Kind::Shaders, 1, &[text, "Error: missing file"]),
                None
            );
            for quoted in [
                format!("title said: {text}"),
                format!("INFO title: {text}"),
                format!("  {text}"),
                format!("{text} (ignored)"),
            ] {
                assert_eq!(recovery(Kind::Play, 1, &[&quoted]), None, "{quoted}");
                assert_eq!(recovery(Kind::Shaders, 1, &[&quoted]), None, "{quoted}");
            }
            let d = diagnostics(&[text]);
            assert_eq!(d.startup_error(Kind::Play, Some(1), THROW), None);
        }
        for invalid in [
            INIT.replace("80004005", "8004005"),
            INIT.replace("80004005", "800004005"),
            INIT.replace("80004005", "+0004005"),
            INIT.replace("80004005", "8000400G"),
            BARRIERS.replace("887A0004", "80004005"),
        ] {
            assert_eq!(recovery(Kind::Play, 1, &[&invalid]), None, "{invalid}");
        }
    }

    #[test]
    fn startup_recovery_follows_the_terminal_error_through_an_anyhow_backtrace() {
        let frames = [
            INIT,
            "",
            "Stack backtrace:",
            "   0: anyhow::error",
            "             at src/main.rs:42:9",
            "   1: vodka::main",
        ];
        for kind in [Kind::Shaders, Kind::Play] {
            assert_eq!(
                recovery(kind, 1, &frames),
                Some(StartupError::D3d12(0x8000_4005))
            );
            for other in ["Error: missing file", "   unrelated warning", THROW] {
                let mut lines = frames.to_vec();
                lines.push(other);
                assert_eq!(recovery(kind, 1, &lines), None);
            }
            assert_eq!(recovery(kind, 1, &[INIT, frames[3]]), None);
            assert_eq!(recovery(kind, 1, &[HOST, frames[2], frames[3]]), None);
            assert_eq!(recovery(kind, 0, &frames), None);
        }
    }

    #[test]
    fn offline_adapter_error_keeps_only_the_matching_host_recovery() {
        const ADAPTER: &str = "Error: no compatible D3D12 hardware adapter";
        assert_eq!(
            recovery(Kind::Shaders, 1, &[HOST, ADAPTER]),
            Some(StartupError::Agility)
        );
        assert_eq!(recovery(Kind::Play, 1, &[HOST, ADAPTER]), None);
        assert_eq!(recovery(Kind::Shaders, 0, &[HOST, ADAPTER]), None);
        assert_eq!(recovery(Kind::Shaders, CPP, &[HOST, ADAPTER]), None);
        let other = HOST.replace("887E0003", "887A0005");
        for lines in [
            vec![ADAPTER],
            vec![&other, ADAPTER],
            vec![
                HOST,
                "INFO larp_gpu::host: host device: D3D12 device made",
                ADAPTER,
            ],
            vec![HOST, "Error: missing file", ADAPTER],
            vec![HOST, ADAPTER, "Error: missing file"],
            vec![HOST, THROW, ADAPTER],
        ] {
            assert_eq!(recovery(Kind::Shaders, 1, &lines), None, "{lines:?}");
        }
    }

    #[test]
    fn sdk_recovery_correlates_the_current_host_failure_with_the_final_xdxr_throw() {
        let lines = [
            HOST,
            "INFO title: D3D12 XDXR Error:",
            THROW,
            "  #0 KERNELBASE.dll+0xc56ca",
            XDXR,
            "  title said: Unexpected internal Failure: D3D12SerializeVersionedRootSignature()",
        ];
        assert_eq!(
            recovery(Kind::Play, CPP, &lines),
            Some(StartupError::Agility)
        );
        assert_eq!(
            recovery(Kind::Play, CPP, &[HOST, THROW, XDXR, XDXR]),
            Some(StartupError::Agility)
        );
        assert_eq!(recovery(Kind::Shaders, CPP, &lines), None);
        for index in 0..3 {
            let mut d = Diagnostics::default();
            for (i, text) in [HOST, THROW, XDXR].into_iter().enumerate() {
                let source = if i == index { "stdout" } else { "stderr" };
                d.observe(
                    Kind::Play,
                    &Line {
                        source,
                        text: text.into(),
                    },
                    &text.to_ascii_lowercase(),
                );
            }
            assert_eq!(
                d.startup_error(Kind::Play, Some(CPP), &d.fault.join("\n")),
                None
            );
        }
        let tail = diagnostics(&lines).fault.join("\n");
        let message = diagnose_run(Kind::Play, Some(CPP), None, &tail);
        assert!(message.contains("0xE06D7363") && message.contains("D3D12 XDXR Error:"));
        for lines in [
            vec![THROW, XDXR],
            vec![HOST, THROW],
            vec![HOST, XDXR, THROW],
            vec![
                HOST,
                "INFO larp_gpu::host: host device: D3D12 device made",
                THROW,
                XDXR,
            ],
            vec![HOST, "panicked at shader.rs:1", THROW, XDXR],
            vec![HOST, THROW, XDXR, "larp: host GPU failure: device removed"],
            vec![HOST, THROW, XDXR, "title said: os error 1455"],
            vec![HOST, THROW, XDXR, "title said: bad_alloc"],
            vec![HOST, THROW, XDXR, "title said: 0x887a0005"],
            vec![HOST, THROW, XDXR, THROW, XDXR],
            vec![
                HOST,
                THROW,
                XDXR,
                "larp: unhandled exception 0xe06d7363 at other.dll+0x1",
                XDXR,
            ],
        ] {
            assert_eq!(recovery(Kind::Play, CPP, &lines), None, "{lines:?}");
        }
        let other = THROW.replace("887e0003", "8007000e");
        assert_eq!(recovery(Kind::Play, CPP, &[HOST, &other, XDXR]), None);
        let message = diagnose_run(Kind::Play, Some(CPP), None, &format!("{other}\n{XDXR}"));
        assert!(message.contains("out of memory") && !message.contains("Agility"));
        let unrelated = "unhandled exception 0xe06d7363 at other.dll+0x1\ntitle said: D3D12 XDXR Error: 0x887E0003";
        assert!(!diagnose_run(Kind::Play, Some(CPP), None, unrelated).contains("Agility"));
    }

    #[test]
    fn matching_crash_file_suppresses_plain_startup_recovery() {
        #[cfg(unix)]
        use std::os::unix::process::ExitStatusExt;
        #[cfg(windows)]
        use std::os::windows::process::ExitStatusExt;

        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("7952987A");
        fs::create_dir(&data).unwrap();
        let report = RunReport {
            #[cfg(unix)]
            exit: ExitStatus::from_raw(1 << 8),
            #[cfg(windows)]
            exit: ExitStatus::from_raw(1),
            pid: 42,
            started: 17,
            unknown_prepare: false,
            compatibility_mode: false,
            diagnostics: diagnostics(&[PIECES]),
        };
        let diagnose = || diagnose_exit(Kind::Play, &report, temp.path(), Path::new(""));
        let log = data.join("crashes.log");
        fs::write(
            &log,
            "unix time 16, process 42\nwindows commit limit reached",
        )
        .unwrap();
        assert_eq!(diagnose().2, Some(StartupError::GameBuild));
        fs::write(
            &log,
            "unix time 17, process 42\nwindows commit limit reached",
        )
        .unwrap();
        let (message, _, hint) = diagnose();
        assert!(message.contains("os error 1455"));
        assert_eq!(hint, None);
    }

    #[test]
    fn hardware_error_hint_needs_a_crash_code_and_logged_whea_errors() {
        // (vodka PR #3512: only an access violation or illegal instruction in
        // the same day as WHEA-Logger CPU/RAM events points at the hardware,
        // and the event log is only queried for those two codes.)
        let access = Some(0xC000_0005_u32 as i32);
        let illegal = Some(0xC000_001D_u32 as i32);
        assert!(hardware_error_hint(access, || true).is_some_and(|m| m.contains("WHEA-Logger")));
        assert!(hardware_error_hint(illegal, || true).is_some());
        assert_eq!(hardware_error_hint(access, || false), None);
        assert_eq!(
            hardware_error_hint(Some(0xC000_0409_u32 as i32), || panic!("not queried")),
            None
        );
        assert_eq!(hardware_error_hint(None, || panic!("not queried")), None);
    }

    #[test]
    fn breakpoint_hints_require_the_actual_game_fault_site() {
        let diagnose =
            |tail: &str| diagnose_run(Kind::Play, Some(0x8000_0003_u32 as i32), None, tail);
        let direct = "unhandled exception 0x80000003 at larp-image-test.dll+0x2219650";
        // #485: +0x2219650 was frame 1. The breakpoint was at +0x22106e0.
        let frame = "larp: unhandled exception 0x80000003 at larp-image-test.dll+0x22106e0\n\
                     #1  larp-image-test.dll+0x2219650\n#2  larp-image-test.dll+0x2237178";
        for tail in [
            frame.to_owned(),
            format!("{direct}\n{frame}"),
            format!("{direct}0"),
            direct.replace("larp-image-test", "other"),
            direct.replace("0x80000003", "0xc0000005"),
            direct.replace("unhandled exception", "first-chance exception"),
        ] {
            let message = diagnose(&tail);
            assert!(
                !message.contains("DLAA") && !message.contains("appdata0"),
                "{message}"
            );
        }
        for header in [direct.to_owned(), format!("larp: {direct}")] {
            assert!(diagnose(&header).contains("If you use Native/DLAA"));
        }
    }

    #[test]
    fn crash_record_is_scoped_to_this_process_and_launch() {
        let log = format!(
            "unix time 17, process 42\nlarp: panic on thread \"worker\": os error 1455\n\
             unix time 19, process 42\nlarp: unhandled exception 0xc000001d at vodka.exe+0x28589f\n{}\
             unix time 20, process 142\nlarp: host GPU failure: device removed\n",
            "  #1  other.dll+0x1\n".repeat(40)
        );
        let record = latest_crash_record(&log, 42, 18).unwrap();
        assert!(record.starts_with("larp: unhandled exception"));
        assert!(!record.contains("1455") && !record.contains("device removed"));
        assert_eq!(latest_crash_record(&log, 42, 20), None);
        assert_eq!(latest_crash_record(&log, 2, 18), None);
    }

    #[test]
    fn illegal_instruction_only_reports_a_matching_site() {
        let code = Some(0xC000_001D_u32 as i32);
        let tail = "larp: unhandled exception 0xc000001d at vodka.exe+0x28589f (code 07 85 e9)";
        let message = diagnose_run(Kind::Play, code, None, tail);
        assert!(message.contains("illegal instruction (0xC000001D) at vodka.exe+0x28589f"));
        assert!(!message.contains("07 85"));
        for invalid in [
            String::new(),
            tail.replace("28589f", "xyz"),
            format!("{tail}\nlarp: unhandled exception 0xc0000005 at other.dll+0x1"),
        ] {
            let text = diagnose_run(Kind::Shaders, code, None, &invalid);
            assert!(
                text.starts_with("Prepare Shaders stopped on an illegal instruction (0xC000001D).")
            );
        }
    }

    const GPU_HUNG: &str = "larp: host GPU failure: host GPU device removed after a submission of 2 lists; \
        no GPU diagnostics requested. Enable GPU crash details in Settings > Advanced to collect DRED data.; \
        device removed: Fehler (0x887A0006); no debug layer messages (LARP_D3D12_DEBUG=1, \
        where the D3D12 has the layer; vkd3d-proton has none, and reports a fault in its own log \
        with VKD3D_CONFIG=fault and VKD3D_DEBUG=err)";
    const HUNG_NOTICE: &str = "GPU failure (0x887A0005). DXGI_ERROR_DEVICE_HUNG (0x887A0006).";
    const RESET_NOTICE: &str = "GPU failure (0x887A0005). DXGI_ERROR_DEVICE_RESET (0x887A0007).";

    #[test]
    fn removal_code_precedes_a_truncated_dred_report() {
        // (vodka PR #3492: the new runtimes put the queried HRESULT first, so a
        // DRED list truncated past the launcher's line limit cannot hide it —
        // and no other field may be searched for a lookalike.)
        let line = "larp: host GPU failure: removed_hr=0x887A0006; adapter=10DE:0ABC; breadcrumbs [truncated]";
        assert_eq!(
            removal_reason(line),
            Some("DXGI_ERROR_DEVICE_HUNG (0x887A0006)")
        );
        assert_eq!(removal_reason(&line.replace("0006;", "00060;")), None);
        assert_eq!(
            removal_reason(&line.replace("removed_hr", "debug layer: removed_hr")),
            None
        );
        assert_eq!(removal_reason(&line.replace("0006;", "0005;")), None);
    }

    #[test]
    fn play_removal_preserves_only_the_terminal_device_reason() {
        let code = Some(0x887A_0005_u32 as i32);
        let diagnose = |d: Diagnostics| diagnose_run(Kind::Play, code, None, &d.fault.join("\n"));
        let removed = |lines: &[&str]| diagnose(diagnostics(lines));
        let reset = GPU_HUNG.replace("887A0006", "887A0007");
        let generic = removed(&[]);
        assert_eq!(removed(&[GPU_HUNG]), HUNG_NOTICE);
        assert_eq!(removed(&[&reset]), RESET_NOTICE);
        let internal = GPU_HUNG.replace(
            "Fehler (0x887A0006)",
            "Problema interno del driver (0x887A0020)",
        );
        assert_eq!(
            removed(&[&internal]),
            "GPU failure (0x887A0005). DXGI_ERROR_DRIVER_INTERNAL_ERROR (0x887A0020)."
        );
        assert_eq!(
            removed(&[&internal.replace("887A0020", "887A00200")]),
            generic
        );
        let quoted = format!("  title said: {GPU_HUNG}");
        let header = reset.split_once("; no debug layer").unwrap().0;
        let debug = format!("{header}; debug layer: previous error (0x887A0006)");
        assert_eq!(removed(&[GPU_HUNG, &debug, &quoted]), RESET_NOTICE);
        assert_eq!(removed(&[&reset, &quoted]), RESET_NOTICE);
        assert_eq!(removed(&[header]), RESET_NOTICE);
        assert_eq!(removed(&[GPU_HUNG, BREAK, &quoted]), generic);
        for invalid in [
            GPU_HUNG.replace("887A0006", "887A00060"),
            GPU_HUNG.replace("887A0006", "887A0005"),
            GPU_HUNG.replace("; device removed:", "; debug layer: noise; device removed:"),
            GPU_HUNG.replace(
                "; device removed:",
                "; device removed: X (0x887A0007); device removed:",
            ),
            GPU_HUNG.replace("Fehler", "X (0x887A0007)"),
            GPU_HUNG.replace("Fehler", "X 0X887A0007"),
            "larp: host GPU failure: device removed".into(),
        ] {
            assert_eq!(removed(&[GPU_HUNG, &invalid]), generic, "{invalid}");
        }
        let stdout = Line {
            source: "stdout",
            text: reset,
        };
        for (mut d, expected) in [
            (Diagnostics::default(), generic.as_str()),
            (diagnostics(&[GPU_HUNG]), HUNG_NOTICE),
        ] {
            d.observe(Kind::Play, &stdout, &stdout.text.to_ascii_lowercase());
            assert_eq!(diagnose(d), expected);
        }
        for (kind, exit) in [
            (Kind::Play, Some(0x887A_0007_u32 as i32)),
            (Kind::Shaders, code),
            (Kind::Profile, code),
        ] {
            assert_eq!(
                diagnose_run(kind, exit, None, GPU_HUNG),
                diagnose_run(kind, exit, None, "")
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn play_removal_uses_only_a_fresh_matching_crash_record_without_a_stderr_fault() {
        use std::os::windows::process::ExitStatusExt;

        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("7952987A");
        fs::create_dir(&data).unwrap();
        let log = data.join("crashes.log");
        let diagnose = |record: &str, stderr: &[&str]| {
            fs::write(&log, record).unwrap();
            let mut report = RunReport {
                exit: ExitStatus::from_raw(0x887A_0005),
                pid: 42,
                started: 17,
                unknown_prepare: false,
                compatibility_mode: false,
                diagnostics: diagnostics(stderr),
            };
            let stdout = Line {
                source: "stdout",
                text: GPU_HUNG.into(),
            };
            report
                .diagnostics
                .observe(Kind::Play, &stdout, &stdout.text.to_ascii_lowercase());
            diagnose_exit(Kind::Play, &report, Path::new(""), temp.path())
        };
        let reset = GPU_HUNG.replace("887A0006", "887A0007");
        let stale =
            format!("unix time 16, process 42\n{GPU_HUNG}\nunix time 18, process 142\n{reset}\n");
        let current =
            format!("{stale}unix time 19, process 42\n{reset}\n  title said: {GPU_HUNG}\n");
        let generic = diagnose("", &[]);
        assert_eq!(diagnose(&stale, &[]), generic);
        assert_eq!(diagnose(&current, &[]), (RESET_NOTICE.into(), None, None));
        assert_eq!(
            diagnose(&current, &[GPU_HUNG]),
            (HUNG_NOTICE.into(), None, None)
        );
        assert_eq!(diagnose(&current, &[GPU_HUNG, BREAK]), generic);
        assert_eq!(
            diagnose(&current, &["larp: host GPU failure: unknown"]),
            generic
        );
        for later in [
            format!("{current}{BREAK}\n"),
            format!("{current}unix time 20, process 42\n{BREAK}\n  title said: {reset}\n"),
            format!("{current}unix time 20, process 42\nlarp: panic on thread x\n{GPU_HUNG}\n"),
        ] {
            assert_eq!(diagnose(&later, &[]), generic);
        }
    }

    #[test]
    fn gpu_exits_keep_their_code_even_after_a_caught_panic() {
        for code in [0x887A_0005_u32, 0x887A_0006, 0x887A_0007] {
            for kind in [Kind::Play, Kind::Shaders] {
                let text =
                    diagnose_run(kind, Some(code as i32), Some("panicked at mips.rs:42"), "");
                assert!(
                    text.starts_with(&format!("GPU failure (0x{code:08X})")),
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn fast_fail_needs_evidence_before_identifying_a_cause() {
        let panic = Some("panicked at mips.rs:42");
        let code = Some(0xC000_0409_u32 as i32);
        for exit in [code, Some(101)] {
            let text = diagnose_run(Kind::Play, exit, panic, "");
            assert!(text.contains("internal VODKA error") && text.contains("mips.rs:42"));
            let pagefile = diagnose_run(
                Kind::Play,
                exit,
                panic,
                "The paging file is too small (os error 1455)",
            );
            assert!(pagefile.contains("os error 1455"));
            let memory = diagnose_run(Kind::Play, exit, panic, "LLVM ERROR: out of memory");
            assert!(memory.contains("LLVM") && !memory.contains("1455"));
            let gpu = diagnose_run(
                Kind::Play,
                exit,
                panic,
                "larp: host GPU failure: device removed",
            );
            assert!(gpu.contains("GPU failure") && !gpu.contains("internal VODKA error"));
        }
        let fault = "unhandled exception 0xc0000409 at other.dll+0x1234";
        for text in [
            diagnose_run(Kind::Play, code, None, ""),
            diagnose_run(Kind::Play, code, panic, fault),
            diagnose_run(Kind::Play, Some(0xC000_0005_u32 as i32), panic, ""),
        ] {
            assert!(
                !text.contains("internal VODKA error") && !text.contains("VRAM"),
                "{text}"
            );
        }
    }

    const IMPORT_TRAP: &str =
        "larp: unimplemented import libHttpClient.GDK.dll!HCInitialize called";
    const FAST_FAIL: Option<i32> = Some(0xC000_0409_u32 as i32);

    #[test]
    fn import_trap_requires_play_fast_fail_and_the_latest_fault() {
        let d = diagnostics(&[
            "panicked at mips.rs:42",
            IMPORT_TRAP,
            "  title said: loading",
        ]);
        let tail = d.fault.join("\n");
        let message = diagnose_run(Kind::Play, FAST_FAIL, d.panic.as_deref(), &tail);
        assert!(message.contains("libHttpClient.GDK.dll!HCInitialize (0xC0000409)"));
        assert!(!diagnose_run(Kind::Play, Some(101), None, &tail).contains("HCInitialize"));
        for kind in [Kind::Shaders, Kind::Profile] {
            assert!(diagnostics_for(kind, &[IMPORT_TRAP]).fault.is_empty());
            assert!(!diagnose_run(kind, FAST_FAIL, None, &tail).contains("HCInitialize"));
        }
        let later = "larp: unhandled exception 0xc0000409 at other.dll+0x1234";
        let d = diagnostics(&[IMPORT_TRAP, later]);
        let message = diagnose_run(Kind::Play, FAST_FAIL, None, &d.fault.join("\n"));
        assert!(message.contains("This code alone"));
        let mixed = format!("{IMPORT_TRAP}\n{later}");
        assert!(diagnose_run(Kind::Play, FAST_FAIL, None, &mixed).contains("This code alone"));
    }

    #[test]
    fn import_trap_ignores_stdout_warnings_and_quoted_or_malformed_lines() {
        let mut d = Diagnostics::default();
        let line = Line {
            source: "stdout",
            text: IMPORT_TRAP.into(),
        };
        d.observe(Kind::Play, &line, &line.text.to_ascii_lowercase());
        assert!(d.fault.is_empty());
        for text in [
            "WARN larp_loader::thunks: unimplemented import: called, returning 0 dll=x.dll symbol=f",
            "title said: larp: unimplemented import x.dll!f called",
            "unimplemented import x.dll!f called",
            "larp: unimplemented import x.dll! called",
            "larp: unimplemented import !f called",
            "larp: unimplemented import x.dll!f!g called",
            "larp: unimplemented import x.dll!f extra called",
        ] {
            assert!(diagnostics(&[text]).fault.is_empty(), "{text}");
            assert!(diagnose_run(Kind::Play, FAST_FAIL, None, text).contains("This code alone"));
        }
    }

    #[test]
    fn import_trap_distinguishes_multiline_title_output_on_stderr_and_in_crash_log() {
        let title = concat!(
            "  title said: loading\n",
            "  title said: unix time 19, process 42\n",
            "  title said: larp: unimplemented import quoted.dll!f called\n",
            "  title said: \n",
            "  title said: next\n",
        );
        for (header, trapped) in [
            (
                "larp: unhandled exception 0xc0000409 at other.dll+0x1234",
                false,
            ),
            (IMPORT_TRAP, true),
        ] {
            let report = format!("{header}\n{title}");
            let stderr = diagnostics(&[&report]).fault.join("\n");
            let log = format!("unix time 18, process 42\n{report}\n");
            let record = latest_crash_record(&log, 42, 17).unwrap();
            assert_eq!(record, report.trim_end());
            for tail in [stderr.as_str(), record] {
                let message = diagnose_run(Kind::Play, FAST_FAIL, None, tail);
                assert_eq!(
                    message.contains("libHttpClient.GDK.dll!HCInitialize"),
                    trapped
                );
                assert!(!message.contains("quoted.dll"), "{message}");
            }
        }
    }

    #[test]
    fn import_trap_requires_the_current_childs_crash_header() {
        let diagnose = |log: &str| {
            let tail = latest_crash_record(log, 42, 17).unwrap_or_default();
            diagnose_run(Kind::Play, FAST_FAIL, None, tail)
        };
        let stale = format!(
            "unix time 16, process 42\n{IMPORT_TRAP}\nunix time 18, process 142\n{IMPORT_TRAP}\n"
        );
        assert!(diagnose(&stale).contains("This code alone"));
        let current =
            format!("{stale}unix time 19, process 42\n{IMPORT_TRAP}\n  title said: loading\n");
        assert!(diagnose(&current).contains("libHttpClient.GDK.dll!HCInitialize"));
        let later =
            format!("{current}unix time 20, process 42\nlarp: panic on thread x\n{IMPORT_TRAP}\n");
        assert!(diagnose(&later).contains("This code alone"));
    }

    #[test]
    fn cpp_exceptions_show_what_was_thrown() {
        let tail = "unhandled exception 0xe06d7363 at KERNELBASE.dll+0xc569a (C++ .J = 0x887e0003 thrown)\ntitle said: D3D12 XDXR Error:";
        let message = diagnose_run(Kind::Play, Some(0xE06D_7363_u32 as i32), None, tail);
        assert!(message.contains("0xE06D7363"), "{message}");
        assert!(message.contains("D3D12 XDXR Error:"), "{message}");
        let message = diagnose_run(Kind::Play, Some(0xE06D_7363_u32 as i32), None, "");
        assert!(message.contains("Update your GPU driver"), "{message}");
        assert!(!message.contains("exit code"), "{message}");
    }

    #[test]
    fn shader_prepare_identifies_only_the_faulting_amd_compiler() {
        let code = Some(0xC000_0005_u32 as i32);
        let site = "larp: unhandled exception 0xc0000005 at amdxc64.dll+0xd5aab3 (read 0x0: nothing mapped there)";
        let message = diagnose_run(Kind::Shaders, code, None, site);
        assert!(message.contains("AMD shader compiler"), "{message}");
        assert!(!message.contains("pagefile"));
        for unrelated in [
            "larp: first-chance exception 0xc0000005 at amdxc64.dll+0xd5aab3",
            "larp: unhandled exception 0xc0000005 at other.dll+0x18\n#1 amdxc64.dll+0xd5aab3",
            "larp: unhandled exception 0xc000001d at amdxc64.dll+0xd5aab3",
        ] {
            assert!(!diagnose_run(Kind::Shaders, code, None, unrelated).contains("AMD"));
        }
    }

    #[test]
    fn shader_prepare_crashes_get_their_own_advice() {
        let message = diagnose_run(Kind::Shaders, Some(0xC000_0005_u32 as i32), None, "");
        assert!(message.contains("Prepare Shaders again"), "{message}");
        assert!(!message.contains("MFG"), "{message}");
    }

    #[test]
    fn panics_are_not_reported_as_vram_problems() {
        let text = diagnose_panic(
            Kind::Shaders,
            Some(101),
            "panicked at crates\\larp-shader\\src\\emit\\bitcode\\opt.rs:4211:27:",
        );
        assert!(text.contains("internal VODKA error (0x00000065)"));
        assert!(text.contains("opt.rs:4211"));
        assert!(!text.contains("VRAM"));
    }

    #[test]
    fn shader_preparation_uses_legacy_flags_where_supported() {
        assert_eq!(prepare_args("full"), ["--pipelines"]);
        assert!(prepare_args("fast").is_empty());
        assert_eq!(prepare_args("balanced"), ["--prepare-mode", "balanced"]);
        assert!(unsupported_preparation(
            "error: unexpected argument '--prepare-mode' found"
        ));
        assert!(unsupported_preparation(
            "unrecognized subcommand 'prepare-shaders'"
        ));
        assert!(!unsupported_preparation(
            "prepare-shaders failed to open the cache"
        ));
        assert!(!unsupported_preparation("unexpected argument '--workers'"));
    }

    #[test]
    fn preparation_can_process_every_container_without_preparing_any_shader() {
        let empty = |kind, source, text: &str| {
            let mut d = Diagnostics::default();
            d.observe(
                kind,
                &Line {
                    source,
                    text: text.into(),
                },
                &text.to_ascii_lowercase(),
            );
            d.preparation.no_shaders
        };
        for (total, report) in [
            (0, "prepared     0/0 shaders (no shader containers found)"),
            (
                2,
                "prepared     0/2 shaders (0 cached, 0 newly translated, 0 pipelines, 2 skipped)",
            ),
        ] {
            assert_eq!(empty(Kind::Shaders, "stdout", report), Some(total));
            assert_eq!(empty(Kind::Shaders, "stderr", report), None);
            assert_eq!(empty(Kind::Play, "stdout", report), None);
        }
        for report in [
            "PROGRESS 0/2",
            "PROGRESS 2/2",
            "prepared     1/2 shaders (0 cached, 1 newly translated, 0 pipelines, 1 skipped)",
            "prepared     2/2 shaders (2 cached, 0 newly translated, 2 pipelines, 0 skipped)",
            "prepared     0/unknown shaders",
            "programs     0 translated of 4",
        ] {
            assert_eq!(empty(Kind::Shaders, "stdout", report), None, "{report}");
        }
    }

    #[test]
    fn zero_pipelines_needs_failed_or_unsupported_checks_in_the_same_shader_child() {
        const FAILURE: &str = "Shader preparation: 2 pipeline checks failed. These pipelines may need to compile during play.";
        const UNSUPPORTED: &str =
            "Shader preparation: 1 mesh pipeline checks unsupported on this device.";
        const NONE: &str =
            "prepared     2/2 shaders (2 cached, 0 newly translated, 0 pipelines, 0 skipped)";
        const SKIPPED: &str =
            "prepared     1/2 shaders (0 cached, 1 newly translated, 0 pipelines, 1 skipped)";
        const SOME: &str =
            "prepared     2/2 shaders (2 cached, 0 newly translated, 1 pipelines, 0 skipped)";
        let child = |kind, lines: &[(&'static str, &str)]| {
            let mut diagnostics = Diagnostics::default();
            for &(source, text) in lines {
                diagnostics.observe(
                    kind,
                    &Line {
                        source,
                        text: text.into(),
                    },
                    &text.to_ascii_lowercase(),
                );
            }
            diagnostics.preparation
        };
        let shaders = |lines: &[(&'static str, &str)]| child(Kind::Shaders, lines);
        for (report, evidence) in [(NONE, FAILURE), (SKIPPED, UNSUPPORTED), (NONE, UNSUPPORTED)] {
            let lines = [("stdout", report), ("stderr", evidence)];
            let result = shaders(&lines);
            assert!(result.incomplete());
            assert_eq!(result.rejected_pipeline, evidence == FAILURE);
            assert_eq!(result.unsupported_mesh, evidence == UNSUPPORTED);
            assert!(shaders(&[lines[1], lines[0]]).incomplete());
            assert!(!child(Kind::Play, &lines).incomplete());
            assert!(!shaders(&[("stdout", report)]).incomplete());
            assert!(!shaders(&[("stderr", evidence)]).incomplete());
            assert!(!shaders(&[("stderr", report), ("stderr", evidence)]).incomplete());
            assert!(!shaders(&[("stdout", report), ("stdout", evidence)]).incomplete());
            assert!(!shaders(&[("stdout", SOME), ("stderr", evidence)]).incomplete());
        }
        for message in [
            "Shader preparation: 0 mesh pipeline checks unsupported on this device.",
            "Shader preparation: +1 mesh pipeline checks unsupported on this device.",
            "Shader preparation: ? mesh pipeline checks unsupported on this device.",
            "Shader preparation: 1 mesh pipeline checks unsupported on this device. extra",
            "log: Shader preparation: 1 mesh pipeline checks unsupported on this device.",
        ] {
            assert!(!shaders(&[("stdout", NONE), ("stderr", message)]).incomplete());
        }
        for report in [
            "PROGRESS 2/2",
            "prepared ?/2 shaders (0 cached, 1 newly translated, 0 pipelines, 1 skipped)",
            "prepared 1/2 shaders (0 cached, 1 newly translated, 0 pipelines, 0 skipped)",
            "prepared 1/2 shaders (0 cached, 1 newly translated, 0 pipelines, ",
        ] {
            assert!(!shaders(&[("stdout", report), ("stderr", UNSUPPORTED)]).incomplete());
        }
    }

    #[test]
    fn preparation_detects_unsaved_shaders_even_with_successful_pipelines() {
        let mut diagnostics = Diagnostics::default();
        for (kind, source, text, expected) in [
            (
                Kind::Play,
                "stderr",
                "Shader preparation: 2 shader cache errors.",
                false,
            ),
            (
                Kind::Shaders,
                "stdout",
                "Shader preparation: 2 shader cache errors.",
                false,
            ),
            (
                Kind::Shaders,
                "stderr",
                "Shader preparation: 0 shader cache errors.",
                false,
            ),
            (
                Kind::Shaders,
                "stderr",
                "Shader preparation: ? shader cache errors.",
                false,
            ),
            (
                Kind::Shaders,
                "stderr",
                "Shader preparation: 2 shader cache errors.",
                true,
            ),
            (
                Kind::Shaders,
                "stdout",
                "prepared     2/2 shaders (0 cached, 2 newly translated, 2 pipelines, 0 skipped)",
                true,
            ),
        ] {
            diagnostics.observe(
                kind,
                &Line {
                    source,
                    text: text.into(),
                },
                &text.to_lowercase(),
            );
            assert_eq!(diagnostics.preparation.incomplete(), expected);
        }
    }

    #[test]
    fn shader_progress_accepts_both_cli_formats() {
        assert_eq!(progress("PROGRESS 4/12 compiling"), Some((4, 12)));
        assert_eq!(
            progress("programs     59 translated of 60 (600 IR instructions)"),
            Some((59, 60))
        );
        assert_eq!(progress("PROGRESS 0/0"), None);
        assert_eq!(progress("containers   10 (1 duplicates skipped)"), None);
    }

    #[test]
    fn truekeys_requires_both_loaders_and_the_ini() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path();
        let ini = game.join("truekeys.ini");
        let original = game.join("amd_fidelityfx_loader_xbox_original.dll");
        let loader = game.join("amd_fidelityfx_loader_xbox.dll");
        let check = |dir: &Path, expected: bool| {
            let mut child = command("vodka.exe");
            assert_eq!(
                apply_truekeys_compat(&mut child, Kind::Play, dir, None),
                expected
            );
            let change = child.get_envs().find(|(key, _)| *key == RAW_MOUSE_THREAD);
            if expected {
                assert_eq!(change.unwrap().1, Some("0".as_ref()));
            } else {
                assert!(change.is_none());
            }
        };
        check(Path::new(""), false);
        check(game, false);
        fs::write(&ini, b"").unwrap();
        check(game, false);
        fs::write(&loader, b"restored").unwrap();
        check(game, false); // Uninstalled, with a leftover INI.
        fs::rename(&loader, &original).unwrap();
        check(game, false); // Interrupted before installing the replacement.
        fs::copy(&original, &loader).unwrap();
        check(game, false); // Manual restore kept both the backup and INI.
        fs::write(&loader, []).unwrap();
        check(game, false);
        fs::write(&loader, b"replaced").unwrap();
        check(game, true); // Equal length, different contents.
        fs::write(&loader, b"replacement").unwrap();
        check(game, true);
        fs::remove_file(&ini).unwrap();
        check(game, false);
    }

    #[test]
    fn truekeys_preserves_user_overrides_and_skips_non_play_commands() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path();
        for file in [
            "truekeys.ini",
            "amd_fidelityfx_loader_xbox_original.dll",
            "amd_fidelityfx_loader_xbox.dll",
        ] {
            fs::write(game.join(file), file.as_bytes()).unwrap();
        }
        assert!(!is_managed_larp_env(RAW_MOUSE_THREAD));
        for (kind, value) in [
            (Kind::Play, Some("1")),
            (Kind::Play, Some("0")),
            (Kind::Play, Some("")),
            (Kind::Profile, None),
            (Kind::Shaders, None),
        ] {
            let mut child = command("vodka.exe");
            assert!(!apply_truekeys_compat(
                &mut child,
                kind,
                game,
                value.map(AsRef::as_ref)
            ));
            assert!(!child.get_envs().any(|(key, _)| key == RAW_MOUSE_THREAD));
        }
    }

    #[test]
    fn title_executable_is_never_the_runner_for_play_or_preparation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut cfg = shader_config(root);
        let folder = cfg.paths.game_dir.clone();
        for name in ["vodka.exe", "larp.exe", "my-runtime.exe"] {
            let runner = folder.join(name);
            fs::write(&runner, b"runner").unwrap();
            assert_eq!(runtime_dir(&runner).unwrap(), folder);
        }

        let title = folder.join(GAME_EXE.to_ascii_uppercase());
        fs::write(&title, b"title").unwrap();
        cfg.paths.larp_exe = title.clone();
        assert!(!config::migrate_core_exe(&mut cfg.paths, Some(&folder)));
        assert_eq!(cfg.paths.larp_exe, title);
        let message = "Select the VODKA executable (vodka.exe)";
        assert_eq!(runtime_dir(&title).unwrap_err().to_string(), message);
        for kind in [Kind::Play, Kind::Shaders, Kind::Profile] {
            let err = prepare_command(&cfg, root, kind).unwrap_err();
            assert_eq!(err.to_string(), message);
        }
    }

    #[test]
    fn play_and_prepare_check_the_same_shader_subdirectory_before_launch() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let game = root.join("game");
        let cache = root.join("custom cache");
        fs::create_dir(&game).unwrap();
        fs::create_dir(&cache).unwrap();
        fs::create_dir(root.join("shader-replace")).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let cfg = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: root.join("data"),
                cache_dir: cache.clone(),
                ..Default::default()
            },
            ..Default::default()
        };
        let shaders = cache.join("shaders");
        fs::write(&shaders, b"existing file").unwrap();
        for kind in [Kind::Shaders, Kind::Play] {
            let error = prepare_command(&cfg, root, kind).unwrap_err();
            assert!(format!("{error:#}").contains(&shaders.display().to_string()));
            assert_eq!(fs::read(&shaders).unwrap(), b"existing file");
        }
        fs::remove_file(&shaders).unwrap();
        for kind in [Kind::Shaders, Kind::Play] {
            let command = prepare_command(&cfg, root, kind).unwrap();
            let path = command
                .get_envs()
                .find(|(key, _)| *key == "LARP_CACHE_DIR")
                .unwrap()
                .1;
            assert_eq!(path, Some(cache.as_os_str()));
            assert!(shaders.is_dir());
        }
    }

    fn shader_config(root: &Path) -> Config {
        let game = root.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(root.join("shader-replace")).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: root.join("custom profile"),
                cache_dir: root.join("cache"),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn child_env<'a>(child: &'a Command, name: &str) -> Option<&'a std::ffi::OsStr> {
        child
            .get_envs()
            .find(|(key, _)| *key == name)
            .and_then(|(_, value)| value)
    }

    #[test]
    fn shader_preparation_forwards_the_profile_without_creating_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut cfg = shader_config(root);
        for (mode, warp, shared) in [
            ("fast", None, false),
            ("full", None, false),
            ("balanced", None, true),
            ("balanced", Some("0"), true),
            ("balanced", Some("1"), false),
        ] {
            cfg.launch.prepare_mode = mode.into();
            let child = prepare_command_for_adapter(
                &cfg,
                root,
                Kind::Shaders,
                warp.map(std::ffi::OsStr::new),
            )
            .unwrap();
            assert_eq!(
                child_env(&child, "LARP_DATA_DIR"),
                Some(cfg.paths.data_dir.as_os_str())
            );
            assert_eq!(child_env(&child, "LARP_RT").is_some(), shared);
            assert_eq!(child_env(&child, "LARP_DLSS_PATH").is_some(), shared);
        }
        assert!(!cfg.paths.data_dir.exists());
        assert!(!cfg.paths.game_dir.join("bindings.ini").exists());
    }

    /// Env-var mutation is process-global: the value-setting tests hold
    /// this lock while a variable is set, and the variable is removed when
    /// the guard drops.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn test_env_guard(name: &'static str, value: &str) -> EnvGuard<'static> {
        let guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: every value-setting test holds ENV_LOCK, so no other
        // thread of the test binary reads the environment while it is set;
        // the guard removes the variable before the lock is released.
        unsafe { std::env::set_var(name, value) };
        EnvGuard { name, _lock: guard }
    }

    struct EnvGuard<'a> {
        name: &'static str,
        _lock: std::sync::MutexGuard<'a, ()>,
    }

    impl Drop for EnvGuard<'_> {
        fn drop(&mut self) {
            // SAFETY: as above, under ENV_LOCK.
            unsafe { std::env::remove_var(self.name) };
        }
    }

    #[test]
    fn ray_tracing_override_reaches_shader_preparation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let cfg = shader_config(root);
        // The value is normalized; anything but off/hardware keeps the
        // hardware default that the warm manifest identity hashes.
        for (input, mode) in [
            (Some(" off "), "off"),
            (Some("OFF"), "off"),
            (Some("Hardware"), "hardware"),
            (Some(""), "hardware"),
            (Some("invalid"), "hardware"),
            (None, "hardware"),
        ] {
            let guard = input.map(|v| test_env_guard("LARP_RT", v));
            let child = prepare_command_for_adapter(&cfg, root, Kind::Shaders, None).unwrap();
            assert_eq!(
                child_env(&child, "LARP_RT").and_then(|v| v.to_str()),
                Some(mode),
                "{input:?}"
            );
            drop(guard);
        }
    }

    #[test]
    fn balanced_matches_play_manifest_inputs_without_play_side_effects() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut cfg = shader_config(root);
        cfg.launch.prepare_mode = "balanced".into();
        let check = |cfg: &Config, keys: &[&str]| {
            let prep = prepare_command_for_adapter(cfg, root, Kind::Shaders, None).unwrap();
            assert!(prep.get_args().next().is_none());
            assert!(child_env(&prep, "LARP_MNK_BINDINGS").is_none());
            assert!(!root.join(MFG_UI_INI).exists());
            let play = prepare_command(cfg, root, Kind::Play).unwrap();
            for &key in keys {
                let value = child_env(&play, key).unwrap_or_else(|| panic!("Play missing {key}"));
                assert_eq!(child_env(&prep, key), Some(value), "{key}");
            }
        };
        check(&cfg, &["LARP_RT", "LARP_ULTRAWIDE", "LARP_DLSS_PATH"]);

        for (dir, file) in [
            ("streamline", "sl.interposer.dll"),
            ("mfg", "MFGUnlocker.dll"),
            ("dlss-int8", "dlssg_sm86.dll"),
        ] {
            let path = cfg.paths.game_dir.join("bin").join(dir);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join(file), b"marker").unwrap();
        }
        cfg.paths.mods_dir = root.join("mods");
        fs::create_dir(&cfg.paths.mods_dir).unwrap();
        cfg.launch.dlss_int8 = "m-int8".into();
        cfg.launch.resolution = "1920x1080".into();
        cfg.launch.ultrawide = true;
        cfg.launch.mip_bias = Some(-0.5);
        cfg.launch.ds_input = PlayStationInput::Native;
        cfg.launch.gpu_crash_diagnostics = "detailed".into();
        check(
            &cfg,
            &[
                "LARP_STREAMLINE_DIR",
                "LARP_MFG_UNLOCKER",
                "LARP_DLSS_INT8",
                "LARP_DLSS_INT8_DIR",
                "LARP_RESOLUTION",
                "LARP_ULTRAWIDE",
                "LARP_MIP_BIAS",
                "LARP_MODS_DIR",
                "LARP_DUALSENSE",
                "LARP_D3D12_DRED",
            ],
        );
        assert!(root.join(MFG_UI_INI).is_file());
    }

    #[test]
    fn explicit_resolution_takes_precedence_over_the_ultrawide_toggle() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut cfg = shader_config(root);
        cfg.launch.resolution = "1920x1080".into();
        cfg.launch.ultrawide = true;
        let play = prepare_command(&cfg, root, Kind::Play).unwrap();
        assert_eq!(child_env(&play, "LARP_RESOLUTION"), Some(std::ffi::OsStr::new("1920x1080")));
        assert_eq!(child_env(&play, "LARP_ULTRAWIDE"), Some(std::ffi::OsStr::new("0")));
        // Back to Auto ("default"): the toggle now reaches the core.
        cfg.launch.resolution = "default".into();
        let play = prepare_command(&cfg, root, Kind::Play).unwrap();
        assert_eq!(child_env(&play, "LARP_RESOLUTION"), None);
        assert_eq!(child_env(&play, "LARP_ULTRAWIDE"), Some(std::ffi::OsStr::new("1")));
    }

    #[test]
    fn balanced_tolerates_missing_play_only_files() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut cfg = shader_config(root);
        cfg.launch.prepare_mode = "balanced".into();
        cfg.launch.disable_native_mods = true;
        cfg.launch.mfg_unlocker = root.join("missing.dll");
        fs::create_dir(root.join("streamline")).unwrap();
        fs::write(root.join("streamline/sl.interposer.dll"), b"marker").unwrap();
        let prep = prepare_command_for_adapter(&cfg, root, Kind::Shaders, None).unwrap();
        assert!(child_env(&prep, "LARP_MFG_UNLOCKER").is_none());
        assert!(prepare_command(&cfg, root, Kind::Play).is_err());

        fs::write(&cfg.launch.mfg_unlocker, b"marker").unwrap();
        let ini = settings::path(&cfg.paths.data_dir);
        fs::create_dir_all(ini.parent().unwrap()).unwrap();
        let saved = b"frame_generation=2x\n";
        fs::write(&ini, saved).unwrap();
        for kind in [Kind::Shaders, Kind::Play] {
            let child = prepare_command_for_adapter(&cfg, root, kind, None).unwrap();
            assert_eq!(
                child_env(&child, NATIVE_MODS_OVERRIDE),
                Some(std::ffi::OsStr::new("1"))
            );
        }
        assert_eq!(fs::read(ini).unwrap(), saved);
        assert!(!root.join(MFG_UI_INI).exists());
    }

    #[test]
    fn play_falls_back_only_for_missing_saved_bindings() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let game = root.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(root.join("shader-replace")).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game.clone(),
                larp_exe: root.join("vodka.exe"),
                data_dir: root.join("data"),
                cache_dir: root.join("cache"),
                bindings: root.join("moved").join("bindings.ini"),
                ..Default::default()
            },
            ..Default::default()
        };
        let selected = |cfg: &Config| {
            let child = prepare_command(cfg, root, Kind::Play).unwrap();
            child
                .get_envs()
                .find(|(k, _)| *k == "LARP_MNK_BINDINGS")
                .and_then(|(_, v)| v.map(PathBuf::from))
                .unwrap()
        };
        let default = game.join("bindings.ini");
        assert_eq!(selected(&config), default);
        assert!(default.is_file() && !config.paths.bindings.exists());
        fs::write(&default, b"existing custom bindings").unwrap();
        assert_eq!(selected(&config), default);
        assert_eq!(fs::read(&default).unwrap(), b"existing custom bindings");
        config.paths.bindings = root.join("custom.ini");
        fs::write(&config.paths.bindings, b"custom").unwrap();
        assert_eq!(selected(&config), config.paths.bindings);
        config.paths.bindings = game.join(GAME_EXE);
        let err = prepare_command(&config, root, Kind::Play).unwrap_err();
        assert!(format!("{err:#}").contains("Key bindings file"));
    }

    #[test]
    fn play_and_the_keybinds_tab_use_the_same_default_bindings_file() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let game = root.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(root.join("shader-replace")).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let config = Config {
            paths: config::Paths {
                game_dir: game.clone(),
                larp_exe: root.join("vodka.exe"),
                data_dir: root.join("data"),
                cache_dir: root.join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        let play = || {
            let child = prepare_command(&config, root, Kind::Play).unwrap();
            child
                .get_envs()
                .find(|(k, _)| *k == "LARP_MNK_BINDINGS")
                .and_then(|(_, v)| v.map(PathBuf::from))
                .unwrap()
        };
        let tab = || {
            let paths = &config.paths;
            crate::bindings::resolve_path(&paths.bindings, &paths.game_dir, &paths.data_dir, root)
        };
        let in_game = game.join("bindings.ini");
        let in_data = config.paths.data_dir.join("bindings.ini");

        // A game folder that takes no bindings.ini (a folder of that name stands in
        // for a read-only one): Play makes the defaults in the data folder, and the
        // Keybinds tab edits them there.
        fs::create_dir(&in_game).unwrap();
        assert_eq!(play(), in_data);
        assert_eq!(tab(), in_data);

        // The file in use stays in use once the game folder can be written again.
        fs::remove_dir(&in_game).unwrap();
        fs::write(&in_data, b"edited bindings").unwrap();
        assert_eq!(play(), in_data);
        assert_eq!(tab(), in_data);
        assert!(!in_game.exists());
        assert_eq!(fs::read(&in_data).unwrap(), b"edited bindings");

        // A file in the game folder comes first for both.
        fs::write(&in_game, b"custom bindings").unwrap();
        assert_eq!(play(), in_game);
        assert_eq!(tab(), in_game);
    }

    #[test]
    fn play_sets_dlss_int8_environment_only_when_enabled() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        let game = temp.path().join("game");
        let runtime = game.join("bin").join("dlss-int8");
        fs::create_dir_all(&runtime).unwrap();
        fs::write(runtime.join("dlssg_sm86.dll"), b"marker").unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };

        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert!(child.get_envs().all(|(key, value)| {
            !key.to_string_lossy().starts_with("LARP_DLSS_INT8") || value.is_none()
        }));

        config.launch.dlss_int8 = "m-int8".into();
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        let env: std::collections::HashMap<_, _> = child.get_envs().collect();
        assert_eq!(
            env[std::ffi::OsStr::new("LARP_DLSS_INT8")],
            Some(std::ffi::OsStr::new("m-int8"))
        );
        assert_eq!(
            env[std::ffi::OsStr::new("LARP_DLSS_INT8_DIR")],
            Some(runtime.as_os_str())
        );
    }

    #[test]
    fn mfg_first_launch_menu_is_marked_seen_and_seeds_the_toggle_key() {
        // (PR #3567, adapted: the seed key is Insert; EOL style is preserved.)
        assert_eq!(
            mfg_menu_marked_seen("").unwrap(),
            "[Overlay]\r\nFirstLaunchMenuShown=1\r\nToggleKey=45\r\n"
        );
        assert_eq!(
            mfg_menu_marked_seen("[Overlay]\nLayoutScale=1.5\n[Diagnostics]\nLogging=0\n").unwrap(),
            "[Overlay]\nLayoutScale=1.5\nFirstLaunchMenuShown=1\nToggleKey=45\n[Diagnostics]\nLogging=0\n"
        );
        assert_eq!(
            mfg_menu_marked_seen("[Overlay]\r\nFirstLaunchMenuShown=0\r\n").unwrap(),
            "[Overlay]\r\nFirstLaunchMenuShown=1\r\nToggleKey=45\r\n"
        );
        assert_eq!(
            mfg_menu_marked_seen("[overlay]\nFirstLaunchMenuShown = 1\n").unwrap(),
            "[overlay]\nFirstLaunchMenuShown = 1\nToggleKey=45\n"
        );
        // An explicit ToggleKey (even the Backspace default, 8) is preserved.
        assert_eq!(
            mfg_menu_marked_seen("[overlay]\nFirstLaunchMenuShown = 1\ntogglekey = 8\n").unwrap(),
            "[overlay]\nFirstLaunchMenuShown = 1\ntogglekey = 8\n"
        );
        assert_eq!(
            mfg_menu_marked_seen("[Overlay]\r\nFirstLaunchMenuShown=0\r\nToggleKey = 119\r\n")
                .unwrap(),
            "[Overlay]\r\nFirstLaunchMenuShown=1\r\nToggleKey = 119\r\n"
        );
        // Commented-out keys are not keys: the seed lands after them.
        assert_eq!(
            mfg_menu_marked_seen(
                "[Overlay]\n;ToggleKey=8\n# ToggleKey = 9\nFirstLaunchMenuShown=1\n[Other]\nToggleKey=8\n"
            )
            .unwrap(),
            "[Overlay]\n;ToggleKey=8\n# ToggleKey = 9\nFirstLaunchMenuShown=1\nToggleKey=45\n[Other]\nToggleKey=8\n"
        );
        assert_eq!(
            mfg_menu_marked_seen("[Diagnostics]\nLogging=0").unwrap(),
            "[Diagnostics]\nLogging=0\n\n[Overlay]\nFirstLaunchMenuShown=1\nToggleKey=45\n"
        );
    }

    #[test]
    fn mfg_unlocker_auto_resolves_and_requires_streamline() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("bin");
        let game = temp.path().join("game");
        let mfg = root.join("mfg").join("MFGUnlocker.dll");
        fs::create_dir_all(mfg.parent().unwrap()).unwrap();
        fs::write(&mfg, b"dll").unwrap();

        let mut launch = config::LaunchOptions::default();
        assert!(launch.use_mfg_unlocker);
        assert_eq!(
            resolve_mfg_unlocker(&root, &game, &launch, false).unwrap(),
            None
        );
        assert_eq!(
            resolve_mfg_unlocker(&root, &game, &launch, true).unwrap(),
            Some(mfg.clone())
        );

        launch.use_mfg_unlocker = false;
        assert_eq!(
            resolve_mfg_unlocker(&root, &game, &launch, true).unwrap(),
            None
        );
    }

    /// These overrides pass through unless the user explicitly selects a mode.
    const OPTIONAL_OVERRIDES: &[&str] = &["LARP_D3D12_DRED", "LARP_DUALSENSE", "LARP_DS_SDL"];

    /// Every `"LARP_*"` key literal in `prepare_command`'s source, so a key added there later
    /// without adding it to [`MANAGED_LARP_ENV_KEYS`] fails this test.
    fn prepare_command_literal_keys() -> Vec<String> {
        let source = include_str!("process.rs");
        let start = source
            .find("fn prepare_command_for_adapter(")
            .expect("command builder in process.rs");
        // (up to its closing brace, the first line that is only `}`, whatever the line endings)
        let mut keys = Vec::new();
        let mut closed = false;
        for line in source[start..].lines() {
            if line.trim_end() == "}" {
                closed = true;
                break;
            }
            let mut rest = line;
            while let Some(at) = rest.find("\"LARP_") {
                let tail = &rest[at + 1..];
                let end = tail.find('"').expect("closing quote");
                keys.push(tail[..end].to_owned());
                rest = &tail[end + 1..];
            }
        }
        assert!(closed, "end of prepare_command");
        keys
    }

    #[test]
    fn every_key_prepare_command_sets_is_managed() {
        let literals = prepare_command_literal_keys();
        // (a sanity check that the scan found the body: these are set on every launch)
        for key in [
            "LARP_LOG",
            "LARP_GAME_DIR",
            "LARP_RT",
            "LARP_NO_TEARING",
            "LARP_MFG_UNLOCKER",
        ] {
            assert!(
                literals.iter().any(|k| k == key),
                "{key} not found in prepare_command"
            );
        }
        for key in &literals {
            if OPTIONAL_OVERRIDES.contains(&key.as_str()) {
                assert!(
                    !is_managed_larp_env(key),
                    "{key} must pass through by default"
                );
                continue;
            }
            assert!(
                is_managed_larp_env(key),
                "{key} is set by prepare_command but not managed"
            );
        }
        for def in SETTINGS {
            if let Some(key) = def.env {
                assert!(
                    is_managed_larp_env(&key.to_ascii_uppercase()),
                    "SETTINGS env key {key} not managed"
                );
            }
        }

        // And what a launch with every optional key turned on really sets.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        let game = temp.path().join("game");
        let runtime = game.join("bin").join("dlss-int8");
        fs::create_dir_all(&runtime).unwrap();
        fs::write(runtime.join("dlssg_sm86.dll"), b"marker").unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        let launch = &mut config.launch;
        launch.resolution = "1920x1080".into();
        launch.dlss_preset = "k".into();
        launch.dlss_int8 = "m-int8".into();
        launch.ultimate_edition = true;
        launch.allow_tearing = false;
        launch.ds_input = PlayStationInput::Native;
        launch.ds_triggers = false;
        launch.ds_haptics = false;
        launch.ds_trigger_strength = "weak".into();
        launch.ds_lightbar = "off".into();
        launch.mip_bias = Some(-0.5);
        launch.kept_mips_mb = Some(1024);
        launch.dstorage_cache_gb = Some(4);
        launch.gpu_crash_diagnostics = "basic".into();
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        let set: Vec<String> = child
            .get_envs()
            .filter(|(_, value)| value.is_some())
            .map(|(key, _)| key.to_string_lossy().to_ascii_uppercase())
            .filter(|key| key.starts_with("LARP_"))
            .collect();
        for key in [
            "LARP_RESOLUTION",
            "LARP_NO_TEARING",
            "LARP_MIP_BIAS",
            "LARP_KEPT_MIPS_MB",
            "LARP_DSTORAGE_CACHE_GB",
            "LARP_D3D12_DRED",
            "LARP_DUALSENSE",
            "LARP_DS_SDL",
        ] {
            assert!(
                set.iter().any(|k| k == key),
                "{key} not set by the test launch"
            );
        }
        for key in &set {
            if OPTIONAL_OVERRIDES.contains(&key.as_str()) {
                continue;
            }
            assert!(
                is_managed_larp_env(key),
                "{key} is set by prepare_command but not managed"
            );
        }
    }

    #[test]
    fn optional_overrides_preserve_auto_and_route_playstation_independently_of_effects() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(config.launch.gpu_crash_diagnostics, "off", "off by default");
        let launch_env = |child: &Command, name: &str| {
            child
                .get_envs()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .and_then(|(_, value)| value.map(|v| v.to_owned()))
        };
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(launch_env(&child, "LARP_D3D12_DRED"), None);
        assert_eq!(config.launch.ds_input, PlayStationInput::Auto);
        for key in ["LARP_DUALSENSE", "LARP_DS_SDL", "LARP_SDL", "LARP_SDL_PATH"] {
            // No explicit assignment or removal, even when inherited.
            // (`LARP_SDL=0` keeps SDL3.dll unloaded for a pad-crash triage,
            // so it only ever reaches the game from the user's own
            // environment — vodka 7fc23cf's passthrough rule, here too.)
            assert!(!child.get_envs().any(|(k, _)| k.eq_ignore_ascii_case(key)));
        }
        config.launch.gpu_crash_diagnostics = "detailed".into();
        for (mode, hid, sdl) in [
            (PlayStationInput::Native, "native", "0"),
            (PlayStationInput::Sdl, "auto", "1"),
        ] {
            config.launch.ds_input = mode;
            for enabled in [true, false] {
                config.launch.ds_triggers = enabled;
                config.launch.ds_haptics = enabled;
                config.launch.ds_trigger_strength = "weak".into();
                config.launch.ds_lightbar = "amber".into();
                let child = prepare_command(&config, &root, Kind::Play).unwrap();
                assert_eq!(launch_env(&child, "LARP_D3D12_DRED"), Some("1".into()));
                assert_eq!(launch_env(&child, "LARP_DUALSENSE"), Some(hid.into()));
                assert_eq!(launch_env(&child, "LARP_DS_SDL"), Some(sdl.into()));
                assert_eq!(
                    launch_env(&child, "LARP_DS_TRIGGER_STRENGTH"),
                    Some("weak".into())
                );
                assert_eq!(launch_env(&child, "LARP_DS_LIGHTBAR"), Some("amber".into()));
                for key in ["LARP_DS_TRIGGERS", "LARP_DS_HAPTICS"] {
                    assert_eq!(launch_env(&child, key), (!enabled).then(|| "0".into()));
                }
            }
        }
    }

    #[test]
    fn unmanaged_larp_overrides_pass_through() {
        for key in [
            "LARP_PIPELINE_WORKERS",
            "LARP_SL_BUFFERS",
            "LARP_RT_FAST_TRACE",
            "LARP_SLFG_NO_CAMERA",
            "LARP_SHADER_OPT",
            "LARP_NO_MODS",
            "LARP_WARP",
            "LARP_D3D12_DRED",
        ] {
            assert!(
                !is_managed_larp_env(key),
                "{key} is a user override and must not be cleared"
            );
        }
        // (a managed key matches whatever case the variable was set in)
        assert!(is_managed_larp_env("LARP_RESOLUTION"));
        assert!(is_managed_larp_env("LARP_CACHE_DIR"));
    }

    #[test]
    fn unreadable_mfg_settings_are_left_alone() {
        // The unlocker's ini can hold bytes that are not UTF-8 (an ANSI or
        // UTF-16 file): a failed read must not replace the user's settings.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        let game = temp.path().join("game");
        for (dir, file) in [
            ("mfg", "MFGUnlocker.dll"),
            ("streamline", "sl.interposer.dll"),
            ("shader-replace", "x"),
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
            fs::write(root.join(dir).join(file), b"dll").unwrap();
        }
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        let ini = root.join(MFG_UI_INI);
        let ansi = b"[Overlay]\r\nLayoutScale=1.5\r\nFont=Caf\xe9\r\n[Hotkeys]\r\nMenu=45\r\n";
        fs::write(&ini, ansi).unwrap();
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert!(
            child
                .get_envs()
                .any(|(key, value)| key == "LARP_MFG_UNLOCKER" && value.is_some())
        );
        assert_eq!(fs::read(&ini).unwrap(), ansi);

        // A missing file is still created, and a readable one still updated
        // (both with the seeded ToggleKey; PR #3567, adapted).
        fs::remove_file(&ini).unwrap();
        prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(
            fs::read(&ini).unwrap(),
            b"[Overlay]\r\nFirstLaunchMenuShown=1\r\nToggleKey=45\r\n"
        );
        fs::write(&ini, b"[Overlay]\r\nLayoutScale=1.5\r\n").unwrap();
        prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(
            fs::read(&ini).unwrap(),
            b"[Overlay]\r\nLayoutScale=1.5\r\nFirstLaunchMenuShown=1\r\nToggleKey=45\r\n"
        );
        // An explicit ToggleKey (including Backspace = 8) is preserved.
        let custom = b"[Overlay]\r\nFirstLaunchMenuShown=1\r\nToggleKey=8\r\n";
        fs::write(&ini, custom).unwrap();
        prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(fs::read(&ini).unwrap(), custom);
    }

    #[test]
    fn powershell_quoting_doubles_every_quote_powershell_reads_as_one() {
        assert_eq!(ps_single_quote(r"C:\Games\VODKA 1"), r"'C:\Games\VODKA 1'");
        assert_eq!(ps_single_quote(r"C:\It's"), r"'C:\It''s'");
        // PowerShell also ends a single-quoted string at U+2018, U+2019,
        // U+201A and U+201B, and reads a doubled one as that character.
        assert_eq!(
            ps_single_quote("C:\\O\u{2019}Brien"),
            "'C:\\O\u{2019}\u{2019}Brien'"
        );
        assert_eq!(
            ps_single_quote("\u{2018}a\u{201A}b\u{201B}"),
            "'\u{2018}\u{2018}a\u{201A}\u{201A}b\u{201B}\u{201B}'"
        );
    }
}
