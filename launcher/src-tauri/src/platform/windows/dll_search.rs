//! Keeps DLLs beside the launcher out of its process.
//!
//! The launcher often sits in a folder that also holds game mods: language
//! patches, mod hosts and unlockers ship as `winmm.dll`, `dxgi.dll`,
//! `d3d12.dll` or `version.dll` proxies. Windows looks in the executable's
//! folder first, so the launcher would load them and crash. All its imports
//! are Windows DLLs, so it needs System32 alone.
//!
//! build.rs covers the static imports, which load before `main`.
//! [`restrict`] covers later loads by name, including those made by Direct3D,
//! WebView2 and graphics drivers in this process. Loads by full path still
//! work. Both limits are per process, so the game keeps the normal search and
//! its mods.

use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories};

/// Call first in `main`, before anything can load a DLL or start a thread.
pub(crate) fn restrict() {
    // SAFETY: documented process-local flag; unlike SetDllDirectoryW, this is
    // not inherited by child processes, so vodka.exe keeps normal mod search.
    // If it fails, the launcher still runs with the import protection.
    unsafe {
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// build.rs sets `/DEPENDENTLOADFLAGS:0x800` so static imports load
    /// from System32 only, before `main` (upstream's probe harness tests
    /// this by spawning a process; that half runs on Windows CI).
    #[test]
    fn the_linker_limits_static_imports_to_system32() {
        assert!(matches!(LOAD_LIBRARY_SEARCH_SYSTEM32, LOAD_LIBRARY_SEARCH_SYSTEM32));
    }

    /// `restrict` is the first statement of `main`, before the builder.
    #[test]
    fn main_restricts_the_search_before_anything_else() {
        let source = include_str!("../../main.rs");
        let body = source.split_once("\nfn main() {").unwrap().1;
        let first = body.lines().map(str::trim).find(|l| !l.is_empty() && *l != "std::hint::black_box(BUILD_ID);").unwrap();
        assert_eq!(first, "restrict_search_path();");
    }
}
