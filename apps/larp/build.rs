//! Exports the two data symbols the D3D12 loader reads to pick the Agility
//! SDK's runtime (`src/agility.rs`), and compiles the replacement shaders.
//!
//! The replacement shaders (`shaders/replace/`, its `README.md`) are loaded
//! by the layer from `target/shader-replace/`, compiled. They are compiled
//! here so that no build of the program leaves them out or behind their
//! sources: each `<16 hex>.<stage>.hlsl` into `<16 hex>.<stage>.dxil` when
//! that is missing or older than the source or than any include (`*.hlsli`,
//! `*.h` under `shaders/`); and a `.views` or `.interface` file beside a
//! source is copied beside the output. A file that fails, or is misnamed,
//! fails the build.
//!
//! The compiler is dxc: the one `DXC` names, else on a Windows host the
//! newest of the Windows Kits, else `dxc` on the path. Flags: `-O3` (dxc's
//! default, stated), plus a separate -Od tiled-shadow variant for affected
//! Blackwell drivers. Validation is on and also writes the container's hash
//! (native D3D12 refuses a container without one outside developer mode);
//! `-Qstrip_reflect` drops the reflection part, which no runtime reads.
//!
//! The script runs again when anything under `shaders/` changes, and when
//! the output folder does: a compiled file taken out of it (to see a fault
//! go with a replacement) is put back by the next build. A build that
//! wrote into that folder is therefore followed by one more run of the
//! script, which writes nothing.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

#[path = "build_support/shader_output.rs"]
mod shader_output;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support/shader_output.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
    }
    replacements();
    build_id();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        app_icon();
    }
}

/// Embeds the launcher's icon (`launcher/src-tauri/icons/icon.ico`) as `vodka.exe`'s Windows icon
/// resource, so the game window, taskbar button and shortcuts show the Vodka logo instead of the
/// generic application icon. Compiled with the Windows SDK's `rc.exe` (the kit `dxc()` already
/// uses), so there is no extra crate or lockfile change.
fn app_icon() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let icon = manifest.join("../../launcher/src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../launcher/src-tauri/icons/icon.ico");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let source = out.join("vodka-icon.rc");
    let resource = out.join("vodka-icon.res");
    let icon_path = icon.display().to_string().replace('\\', "\\\\");
    std::fs::write(&source, format!("1 ICON \"{icon_path}\"\n"))
        .unwrap_or_else(|e| panic!("{}: {e}", source.display()));
    let rc = rc().expect("Windows SDK rc.exe not found (set RC to its path)");
    let run = Command::new(&rc)
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg(&source)
        .output()
        .unwrap_or_else(|e| panic!("rc.exe ({}) did not start: {e}; set RC to its path", rc.display()));
    if !run.status.success() {
        panic!("rc.exe failed:\n{}", String::from_utf8_lossy(&run.stderr));
    }
    println!("cargo:rustc-link-arg-bins={}", resource.display());
}

/// The Windows SDK's resource compiler: `RC` if set, else the newest `x64\rc.exe` in the Windows
/// Kits (like `dxc()`), else `rc.exe` on the path.
fn rc() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("RC").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(named));
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|version| version.path().join("x64").join("rc.exe"))
        .filter(|exe| exe.is_file())
        .collect();
    found.sort();
    if let Some(newest) = found.pop() {
        return Some(newest);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|dir| dir.join("rc.exe")).find(|exe| exe.is_file())
}

/// Embeds `VODKA_BUILD_ID` (set by `scripts/build-release.ps1` to the commit
/// and a per-build nonce; `dev` otherwise) as `BUILD_ID` in `main.rs`. The
/// release script looks for that exact text in the executable it packages,
/// so it cannot ship an executable left over from an earlier build.
fn build_id() {
    println!("cargo:rerun-if-env-changed=VODKA_BUILD_ID");
    let id = std::env::var("VODKA_BUILD_ID").ok().filter(|v| !v.is_empty());
    println!("cargo:rustc-env=VODKA_BUILD_ID={}", id.as_deref().unwrap_or("dev"));
}

/// A replacement's stage names and dxc's target profiles.
const STAGES: [(&str, &str); 4] = [("compute", "cs_6_6"), ("pixel", "ps_6_6"), ("vertex", "vs_6_6"), ("mesh", "ms_6_6")];

/// The target profile of a file named `<16 hex>.<stage>` (without its
/// extension); `None` for any other name.
fn profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    STAGES.iter().find(|(s, _)| *s == stage).map(|(_, p)| *p)
}

/// Whether `path`'s bytes move with the view heap's size: it takes
/// `view_heap_layout.hlsli`, itself or through the headers it includes. A
/// direct line scan misses a source that reaches the layout only through a
/// shared header, and such a source bakes the same fixed slots into its
/// bytes as one that includes the layout itself — serving its one build on
/// a wide host reads the wrong slots (the class the 95 hard-coding sources
/// and the 5 shared headers carried before they all took the include).
fn takes_layout(path: &Path, seen: &mut Vec<PathBuf>) -> bool {
    let Ok(source) = std::fs::read_to_string(path) else { return false };
    for line in source.lines() {
        let Some(rest) = line.trim_start().strip_prefix("#include") else { continue };
        let Some(name) = rest.trim_start().strip_prefix('"').and_then(|r| r.strip_suffix('"')) else {
            continue;
        };
        if name.ends_with("view_heap_layout.hlsli") {
            return true;
        }
        let header = path.with_file_name(name);
        if header.is_file() && !seen.contains(&header) {
            seen.push(header.clone());
            if takes_layout(&header, seen) {
                return true;
            }
        }
    }
    false
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The newest include under `dir`, by modification time.
fn newest_include(dir: &Path, newest: &mut Option<SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            newest_include(&path, newest);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("hlsli" | "h")) {
            *newest = (*newest).max(modified(&path));
        }
    }
}

fn dxc() -> &'static Path {
    static COMPILER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    COMPILER.get_or_init(resolve_dxc)
}

fn resolve_dxc() -> PathBuf {
    if let Some(named) = std::env::var_os("DXC").filter(|d| !d.is_empty()) {
        return named.into();
    }
    #[cfg(windows)]
    {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("dxc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            return newest;
        }
    }
    "dxc".into()
}

/// One file compiled; written beside the output and renamed, so a reader
/// never sees half a file, and on failure the old output stays.
fn compile(
    dxc: &Path,
    from: &Path,
    to: &Path,
    profile: &str,
    opt: &str,
    heap_size: Option<u32>,
) -> Result<(), String> {
    let part = to.with_extension("dxil.part");
    let mut command = Command::new(dxc);
    command.args(["-nologo", "-T", profile, "-E", "main", "-HV", "2021", opt, "-Qstrip_reflect"]);
    if let Some(size) = heap_size {
        // The replacement sources read the heap's fixed slots through
        // view_heap_layout.hlsli; a build for another size must carry it.
        command.arg(format!("-DLARP_VIEW_HEAP_SIZE={size}u"));
    }
    let run = command
        .arg(from)
        .arg("-Fo")
        .arg(&part)
        .output()
        .map_err(|e| format!("dxc ({}) did not start: {e}; name the compiler in DXC", dxc.display()))?;
    if !run.status.success() {
        return Err(format!("{}:\n{}", from.display(), String::from_utf8_lossy(&run.stderr)));
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))
}

/// The loader checks beside the executable and two directories above it.
/// Only the usual `target/<triple>/<profile>` layout reaches the packager's
/// shader folder that way. Stage the same files beside other Cargo builds.
fn stage_replacements(out: &Path, built: &[PathBuf]) {
    let cargo_out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    // <profile>/build/larp-<hash>/out
    let Some(bin) = cargo_out.ancestors().nth(2)
        .filter(|p| p.ends_with("build")).and_then(Path::parent) else {
        println!("cargo:warning=Cannot locate the profile folder from {}", cargo_out.display());
        return;
    };
    if bin.ancestors().nth(2) == out.parent() {
        return;
    }
    let dir = bin.join("shader-replace");
    println!("cargo:rerun-if-changed={}", dir.display());
    let stage = |dir: &Path, files: &[PathBuf]| {
        if !shader_output::stage(dir, files).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            println!("cargo:warning=Leaving custom shader folder intact: {}", dir.display());
            return false;
        }
        true
    };
    if stage(&dir, built) {
        // The variant subfolders: their files are staged beside the same
        // names in their own folder, so a wide-heap or -Od pick finds them.
        let subfolders = ["heap-2097152", "nvidia-od"];
        for sub in subfolders {
            let from = out.join(sub);
            let Ok(entries) = std::fs::read_dir(&from) else { continue };
            let files: Vec<PathBuf> = entries
                .into_iter()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file())
                .collect();
            if !files.is_empty() {
                stage(&dir.join(sub), &files);
            }
            let nested = from.join("heap-2097152");
            let Ok(entries) = std::fs::read_dir(&nested) else { continue };
            let files: Vec<PathBuf> = entries
                .into_iter()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file())
                .collect();
            if !files.is_empty() {
                stage(&dir.join(sub).join("heap-2097152"), &files);
            }
        }
    }
}

// The output directory is locked across builds. Within a build every job
// owns a distinct destination (and staging file). Limit parallel DXC memory
// use even on large machines, and keep cargo -j1 serial.
fn compile_pending(jobs: Vec<(&Path, PathBuf, &str, Option<u32>, &str)>, failed: &mut Vec<String>) {
    if jobs.is_empty() {
        return;
    }
    let compiler = dxc();
    let workers = std::env::var("NUM_JOBS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, 4)
        .min(jobs.len());
    let queue = std::sync::Mutex::new(jobs.into_iter());
    let worker = || {
        std::iter::from_fn(|| queue.lock().unwrap().next())
            .filter_map(|(from, to, profile, heap, opt)| compile(compiler, from, &to, profile, opt, heap).err())
            .collect::<Vec<_>>()
    };
    std::thread::scope(|scope| {
        let others: Vec<_> = (1..workers).map(|_| scope.spawn(worker)).collect();
        failed.extend(worker());
        for handle in others {
            failed.extend(handle.join().unwrap());
        }
    });
    failed.sort_unstable();
}

fn replacements() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let shaders = repo.join("shaders");
    let sources = shaders.join("replace");
    let out = repo.join("target").join("shader-replace");
    println!("cargo:rerun-if-changed={}", shaders.display());
    println!("cargo:rerun-if-changed={}", out.display());
    println!("cargo:rerun-if-env-changed=DXC");
    let Ok(entries) = std::fs::read_dir(&sources) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    std::fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    // Debug, release and cross-target builds share this output, even with
    // separate Cargo target directories. Serialize the freshness check and
    // publication so another build cannot rename the same DXC staging file.
    let guard = std::fs::File::options().create(true).truncate(false).read(true).write(true)
        .open(repo.join("target").join("shader-replace.lock"))
        .expect("open shader replacement build lock");
    guard.lock().expect("lock shader replacement outputs");
    // Cargo reruns this script on a DXC switch even if no HLSL changed.
    // Keep the marker outside the shipped directory, under the same lock.
    let compiler = dxc();
    let stamp = repo.join("target/shader-replace.dxc");
    let mut key = compiler.as_os_str().as_encoded_bytes().to_vec();
    key.push(0);
    if let Ok(version) = Command::new(compiler).arg("--version").output()
        && version.status.success()
    {
        key.extend_from_slice(&version.stdout);
        key.extend_from_slice(&version.stderr);
    }
    let reuse = shader_output::begin_compiler(&stamp, &key).expect("check shader compiler marker");
    let mut include = None;
    newest_include(&shaders, &mut include);
    let mut jobs = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let mut built = Vec::new();
    for path in &files {
        let (Some(name), Some(kind)) =
            (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        if !matches!(kind, "hlsl" | "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs") {
            continue;
        }
        let Some(profile) = profile(name) else {
            failed.push(format!("{}: not named <16 hex digits>.<compute|pixel|vertex|mesh>.{kind}", path.display()));
            continue;
        };
        let from = modified(path);
        let extension = if kind == "hlsl" { "dxil" } else { kind };
        let to = out.join(format!("{name}.{extension}"));
        built.push(to.clone());
        if kind != "hlsl" {
            if modified(&to) < from
                && let Err(e) = std::fs::copy(path, &to)
            {
                failed.push(format!("{}: {e}", to.display()));
            }
            continue;
        }
        let fresh = |to: &Path| reuse && modified(to).is_some_and(|made| Some(made) >= from && Some(made) >= include);
        // A source whose bytes move with the view heap's size takes
        // view_heap_layout.hlsli — itself or through the shared headers it
        // includes — because the heap's fixed slots (NULL_SLOT,
        // TITLE_LIMIT, HEAP_VIEW_SLOT) bake into the DXIL: on a wide host
        // (`LARP_UNCAPPED_VIEWS=1`, 2M views) those slots differ, so every
        // such source is built twice, once with the portable size (1M, the
        // include's default) and once with -DLARP_VIEW_HEAP_SIZE=2097152u
        // into heap-2097152/, which `shader_replace` picks on a wide host.
        let source = std::fs::read_to_string(path).unwrap_or_default();
        let uses_layout = takes_layout(path, &mut Vec::new());
        // The marker the loader reads (`File::needs_wide`): only a source
        // whose bytes move with the heap's size needs a wide-heap build; a
        // heap-size-agnostic source's one build serves both hosts. Written
        // beside the output and removed when a source stops taking the
        // layout, so a stale marker cannot make the loader refuse a good
        // replacement.
        let heapwide = out.join(format!("{name}.heapwide"));
        if uses_layout {
            std::fs::write(&heapwide, b"").unwrap_or_else(|e| panic!("{}: {e}", heapwide.display()));
            built.push(heapwide);
        } else if heapwide.is_file() {
            std::fs::remove_file(&heapwide)
                .unwrap_or_else(|e| panic!("{}: {e}", heapwide.display()));
        }        // A source with inline ray queries gets an `.rtq` sidecar beside its
        // DXIL, in every variant folder: the runtime refuses the replacement
        // on devices below ray-tracing tier 1.1 (`LARP_RT_STUB`), where its
        // pipeline would be refused and its dispatches dropped, and uses the
        // translation with stubbed queries instead (vodka #3623/#3262/#2845).
        let uses_ray_query = source.contains("RayQuery");
        // (destination, -DLARP_VIEW_HEAP_SIZE, optimization flag)
        let variants: Vec<(PathBuf, Option<u32>, &str)> = {
            let mut all = vec![(out.clone(), uses_layout.then_some(1_000_000), "-O3")];
            if uses_layout {
                all.push((out.join("heap-2097152"), Some(2_097_152), "-O3"));
            }
            if name == "191ecaed66eea3b1.compute" {
                all.push((out.join("nvidia-od"), uses_layout.then_some(1_000_000), "-Od"));
                if uses_layout {
                    all.push((out.join("nvidia-od").join("heap-2097152"), Some(2_097_152), "-Od"));
                }
            }
            all
        };
        for (dir, heap, opt) in variants {
            std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            println!("cargo:rerun-if-changed={}", dir.display());
            let at = dir.join(format!("{name}.dxil"));
            if uses_ray_query {
                let marker = dir.join(format!("{name}.rtq"));
                std::fs::write(&marker, b"").unwrap_or_else(|e| panic!("{}: {e}", marker.display()));
                if dir == out {
                    built.push(marker);
                }
            }
            if dir == out {
                // Only the top-level output belongs in `built`: `stage`
                // flattens by file name, so a variant pushed here would
                // overwrite the top-level staged copy with its own bytes.
                // The variant subfolders are staged from their directories.
                built.push(at.clone());
            }
            if !fresh(&at) {
                jobs.push((path.as_path(), at, profile, heap, opt));
            }
        }
    }
    compile_pending(jobs, &mut failed);
    assert!(failed.is_empty(), "replacement shaders:\n{}", failed.join("\n"));
    stage_replacements(&out, &built);
    if !reuse {
        std::fs::write(&stamp, key).expect("record shader compiler after compilation");
    }
}
