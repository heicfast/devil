//! Regenerates the shader-pack pin (`launcher/src-tauri/shader-pack-pin`)
//! for a built release pack.
//!
//! The check the launcher's System section runs compares the fingerprint of
//! the shader-replace folder against `SHADER_PACK_SHA256`, which build.rs
//! derives from the built pack when it is complete and otherwise takes from
//! the pin file. When the built pack is not there (a launcher-only build),
//! the pin is what the check expects — regenerate it after shipping changed
//! replacements: run this over the built pack and write the printed digest
//! into launcher/src-tauri/shader-pack-pin (64 hex chars, no newline).
//!
//! Usage, from the repository root, once the release pack's DXIL has been
//! built (the app's build script compiles it under `target/shader-replace`):
//!
//! ```sh
//! cargo run --manifest-path launcher/src-tauri/Cargo.toml \
//!     --bin bundled_shader_fingerprint -- target/shader-replace
//! ```

use std::fs;
use std::path::PathBuf;

// The same build-generated lists the check itself uses. SHIPPED_SHADERS is
// read below only to keep the generated file whole (and to prove the
// release list is a subset of it).
include!(concat!(env!("OUT_DIR"), "/shipped_shaders.rs"));

const SHADOW_OD: &str = "nvidia-od/191ecaed66eea3b1.compute.dxil";

fn main() {
    let mut names: Vec<&str> = RELEASE_SHADERS.to_vec();
    names.push(SHADOW_OD);
    names.sort_unstable();
    assert!(
        names
            .iter()
            .all(|n| SHIPPED_SHADERS.binary_search(n).is_ok() || *n == SHADOW_OD),
        "the release list has a name the shipped list lacks"
    );
    let mut pack = sha2::Sha256::new();
    for &name in &names {
        let path = PathBuf::from(
            std::env::args()
                .nth(1)
                .expect("usage: bundled_shader_fingerprint <pack-dir>"),
        )
        .join(name);
        let bytes = fs::read(&path).unwrap_or_else(|e| {
            panic!(
                "reading {}: {e} (build the pack's DXIL first, or name the release folder)",
                path.display()
            )
        });
        use sha2::Digest;
        let digest = {
            let mut d = sha2::Sha256::new();
            d.update(&bytes);
            d.finalize()
        };
        pack.update(name.as_bytes());
        pack.update([0]);
        pack.update(digest);
    }
    use sha2::Digest;
    let computed = format!("{:x}", pack.finalize());
    // The build-time constant beside it (the same generated include), for
    // comparison: over the built pack the two should agree.
    println!("{computed}");
    println!("build-time constant: {SHADER_PACK_SHA256}");
    if computed != SHADER_PACK_SHA256 {
        println!(
            "note: differs from the build-time constant — paste this output into launcher/src-tauri/shader-pack-pin if the pack on disk is the one shipping"
        );
    }
}
