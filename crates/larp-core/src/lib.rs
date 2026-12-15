//! Shared plumbing for every larp crate and tool.
//!
//! * [`commit`]: Windows' commit limit: refusals recorded for the crash
//!   report, and the messages that say them.
//! * [`cpu`]: the CPU the process runs on, its instruction sets and its
//!   hybrid P/E topology, read from CPUID once.
//! * [`affinity`]: the logical processors the OS gives this process,
//!   and the pinning of one thread to one of them.
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.

pub mod affinity;
pub mod commit;
pub mod config;
pub mod cpu;
pub mod logging;
pub mod pad;
pub mod policy;
pub mod switch;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

/// Temporary test directory. Never remove a pre-existing folder.
#[cfg(test)]
struct Scratch(std::path::PathBuf);

#[cfg(test)]
impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("larp-core-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

#[cfg(test)]
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
