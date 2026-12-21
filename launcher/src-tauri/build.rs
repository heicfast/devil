use std::{env, fs, path::PathBuf};

include!("../../crates/larp-gpu/src/retired_shaders.rs");

fn emit_shipped_shaders() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let shaders_dir = manifest_dir.join("../../shaders/replace");
    println!("cargo:rerun-if-changed=../../crates/larp-gpu/src/retired_shaders.rs");
    println!("cargo:rerun-if-changed={}", shaders_dir.display());

    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(&shaders_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            let shipped = match ext.to_ascii_lowercase().as_str() {
                "hlsl" => path.with_extension("dxil"),
                "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs" => path,
                _ => continue,
            };
            if let Some(name) = shipped.file_name().and_then(|n| n.to_str()) {
                names.push(name.to_ascii_lowercase());
            }
        }
    }
    names.sort();
    names.dedup();

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut code = String::from("pub(crate) const SHIPPED_SHADERS: &[&str] = &[\n");
    for name in &names {
        code.push_str(&format!("    {name:?},\n"));
    }
    code.push_str("];\n");
    code.push_str("pub(crate) const RELEASE_SHADERS: &[&str] = &[\n");
    for name in &names {
        if let Some((stem, _)) = name.rsplit_once('.')
            && !RETIRED.contains(&stem)
        {
            code.push_str(&format!("    {name:?},\n"));
        }
    }
    code.push_str("];\n");

    // The bundled-pack fingerprint the PC check compares the installed pack
    // against, derived at build time (vodka #3755/#3749: the hand-pinned
    // digest drifted from the shipped pack after every shader change, so
    // clean installs read "files differ"). Same recipe as pcsetup's
    // shader_fingerprint: sorted names (the release manifest plus the guarded
    // variant, which the walk above does not see in its subdirectory), each
    // name, NUL, then the file's SHA-256. The bytes hashed are the BUILT
    // pack's (.dxil: the app's build script compiles the replacements into
    // target/shader-replace, where the release pipeline cuts the payload
    // from) — shaders/replace holds the .hlsl sources, so hashing it (the
    // first cut of this derivation) hashed empty stand-ins for every
    // shader and pinned a value no clean install could match. Without the
    // built pack the pin stands: launcher/src-tauri/shader-pack-pin, the
    // 64-hex digest regenerated over the built pack with
    // bundled_shader_fingerprint (src/bin), pasted there when shipping
    // changed replacements.
    let mut names = names.clone();
    names.retain(|name| {
        name.rsplit_once('.')
            .is_some_and(|(stem, _)| !RETIRED.contains(&stem))
    });
    names.push("nvidia-od/191ecaed66eea3b1.compute.dxil".to_owned());
    names.sort();
    let built = manifest_dir.join("../../target/shader-replace");
    let digest = {
        use sha2::{Digest, Sha256};
        let mut pack = Sha256::new();
        let mut complete = true;
        for name in &names {
            // The built pack first (the release payload's bytes); a real
            // binary in the source tree second (the guarded variant ships
            // as one); nothing left to hash means the pack is not built and
            // the pin stands.
            let bytes = fs::read(built.join(name))
                .or_else(|_| fs::read(shaders_dir.join(name)))
                .unwrap_or_else(|_| {
                    complete = false;
                    Vec::new()
                });
            let digest = Sha256::digest(&bytes);
            pack.update(name.as_bytes());
            pack.update([0]);
            pack.update(digest);
        }
        if complete {
            format!("{:x}", pack.finalize())
        } else {
            println!(
                "cargo:warning=shader-pack digest from the pin (target/shader-replace not built yet)"
            );
            fs::read_to_string(manifest_dir.join("shader-pack-pin"))
                .expect("shader-pack-pin beside Cargo.toml")
                .trim()
                .to_owned()
        }
    };
    code.push_str(&format!(
        "pub(crate) const SHADER_PACK_SHA256: &str = \"{digest}\";\n"
    ));
    fs::write(out_dir.join("shipped_shaders.rs"), code).unwrap();
}

/// Loads every static import from System32 (`LOAD_LIBRARY_SEARCH_SYSTEM32`),
/// never from the launcher's folder, where game mods may have left their own
/// `winmm.dll` or `dxgi.dll` (vodka 1b586687). Windows applies it before
/// `main`, which limits later loads itself (src/platform/windows/dll_search.rs).
fn limit_imports_to_system32() {
    let target = |key: &str| env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bin=larp-launcher=/DEPENDENTLOADFLAG:0x800");
    }
}

fn main() {
    limit_imports_to_system32();
    println!("cargo:rerun-if-changed=icons/icon.ico");
    // Release identity checked by scripts/build-release.ps1 (see apps/larp/build.rs).
    println!("cargo:rerun-if-env-changed=VODKA_BUILD_ID");
    let id = env::var("VODKA_BUILD_ID").ok().filter(|v| !v.is_empty());
    println!(
        "cargo:rustc-env=VODKA_BUILD_ID={}",
        id.as_deref().unwrap_or("dev")
    );
    emit_shipped_shaders();
    tauri_build::build();
}
