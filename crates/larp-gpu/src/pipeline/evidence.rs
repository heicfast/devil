//! Read-only evidence for the opt-in Full and Play collector.
use super::{blobs, make, manifest};
use crate::{
    host,
    hostmem::{Place, Pool},
};
use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicU64, Ordering::Relaxed},
};

type Observer = fn(&str, &[(&str, u64)]);
static SESSION: OnceLock<Session> = OnceLock::new();

pub(crate) struct Session {
    observer: Observer,
    checkpoints: Mutex<u8>,
    ready_at: OnceLock<u64>,
    presents: AtomicU64,
}

/// Register before the first lookup. Each process owns exactly one run.
///
/// The `force_fallback` flag asks vodka's forced source-fallback proof; its
/// verification compares a warm manifest entry's expected body digest with a
/// fresh translation (`larp_shader::emit::key` plus `shader_cache`'s
/// warm-index trust and `body_digest`), none of which this fork's own
/// manifest pipeline carries. The flag is accepted for bridge parity and a
/// hit is never claimed; the collector side then fail-closes the stream,
/// which is the honest answer for a proof this build cannot make.
pub fn install_evidence(observer: Observer, _force_fallback: bool) {
    let _ = SESSION.set(Session::new(observer));
}

impl Session {
    fn new(observer: Observer) -> Self {
        Self {
            observer,
            checkpoints: Mutex::new(0),
            ready_at: OnceLock::new(),
            presents: AtomicU64::new(0),
        }
    }
}

#[inline]
pub(crate) fn session() -> Option<&'static Session> {
    SESSION.get()
}

/// Only inspect the device selected by the real launch.
pub fn evidence_device(requested: Option<u32>) -> Option<(String, String, u64, u32)> {
    host::evidence_device(requested)
}

/// Full has drained all workers by this point.
pub fn evidence_prepare() -> (bool, u64) {
    // The profile-hit half of this tuple is the warm-manifest proof above;
    // this fork never claims one, and write failures stand alone.
    (false, blobs::write_failures())
}

impl Session {
    pub(super) fn checkpoint(&self, name: &str) {
        let bit = match name {
            "startup" => 1,
            "render phases" => 2,
            _ => return,
        };
        // The two fences can race. Keep their callbacks ordered and establish
        // the cumulative baseline before doing any work for the second one.
        let mut seen = self.checkpoints.lock().unwrap_or_else(|e| e.into_inner());
        if *seen & bit != 0 {
            return;
        }
        *seen |= bit;
        if *seen == 3 {
            let _ = self.ready_at.set(make::evidence_counts().2);
        }
        let entries = manifest::original_entries();
        (self.observer)(
            name,
            &[
                ("order_violations", host::sendprep::order_violations()),
                ("profile_hit", 0),
                ("source_fallback_verified", 0),
                ("manifest_current", entries.is_some().into()),
                ("entries", entries.unwrap_or_default() as u64),
                ("manifest_skipped", manifest::SKIPPED.load(Relaxed)),
            ],
        );
    }

    pub(crate) fn sample(&self, frames: u32, draws: u64, dropped: u64, indirect: u64, gpu: f64) {
        let frames = u64::from(frames);
        let present = self.presents.fetch_add(frames, Relaxed) + frames;
        let Some(&baseline) = self.ready_at.get() else {
            return;
        };
        let cache = blobs::cache_summary();
        let (listing, waiting, finished) = make::evidence_counts();
        let pools = crate::hostmem::now().pools;
        let (used, capacity) = crate::descriptor::host::singles_peak();
        (self.observer)(
            "sample",
            &[
                ("dropped_count", dropped),
                ("indirect_count", indirect),
                ("pending", super::making()),
                ("making", make::making_now()),
                ("late_work", finished.saturating_sub(baseline)),
                ("order_violations", host::sendprep::order_violations()),
                ("shader_misses", cache.shader_misses),
                ("shader_store_failures", cache.shader_store_failures),
                ("made_without", cache.made_without),
                ("no_entry", cache.no_entry),
                ("damaged", cache.damaged),
                ("blob_refused", cache.refused),
                ("write_failed", cache.write_failed),
                ("no_blob_from_host", cache.no_blob_from_host),
                ("not_kept_no_room", cache.not_kept_no_room),
                ("pending_writes", cache.pending_writes),
                ("replacement_refused", crate::shader_replace::counts()[1]),
                ("listing", listing.into()),
                ("waiting", waiting),
                ("present", present),
                ("frames", frames),
                ("draws", draws),
                (
                    "RayTracing",
                    pools[Pool::RayTracing as usize][Place::Card as usize] >> 20,
                ),
                (
                    "Bind",
                    pools[Pool::Bind as usize][Place::Card as usize] >> 20,
                ),
                ("used", used.into()),
                ("capacity", capacity.into()),
                ("card_refused", crate::pager::total_refusals()),
                ("pressure", crate::cardmem::pressure_level().into()),
                ("disk_loaded", blobs::DISK_LOADED.load(Relaxed)),
                ("gpuPercent", gpu.round() as u64),
            ],
        );
    }

    pub(crate) fn end(&self) {
        (self.observer)("end", &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dlss::nr::clean_exit, hostmem};
    use std::{env, process::Command};

    // Isolate the process-wide session, memory accounting and NR shutdown.
    // vodka validates the emitted stream with the collector's telemetry.py
    // parser (scripts/evidence, not carried by this fork); the same event
    // order and measured fields are asserted here in Rust.
    #[test]
    fn live_callbacks() {
        const CHILD: &str = "VODKA_TEST_GPU_EVIDENCE_CHILD";
        if env::var_os(CHILD).is_some() {
            // Zero overhead with no session: nothing observes the
            // checkpoints, the samples or the clean exit.
            assert!(session().is_none());
            assert!(evidence_device(None).is_none());
            assert!(!host::hardware_host_attempted());
            assert_eq!(evidence_prepare(), (false, 0));
            let checkpoints = || {
                blobs::report_cache_reuse("startup");
                blobs::report_cache_reuse("render phases");
            };
            checkpoints();
            host::evidence_sample(7, 90, 1, 2, 45.0);
            clean_exit(0);
            assert!(session().is_none());
            install_evidence(
                |event, fields| {
                    use std::fmt::Write;
                    let mut row = format!(r#"{{"event":"{event}""#);
                    for (name, value) in fields {
                        write!(row, r#","{name}":{value}"#).unwrap();
                    }
                    println!("GPU_TEST {row}}}");
                },
                false,
            );
            checkpoints();
            checkpoints();
            hostmem::piece(Pool::RayTracing, Place::Card, 23 << 20);
            hostmem::piece(Pool::Bind, Place::Card, 7 << 20);
            host::evidence_sample(21, 2049, 0, 0, 74.7);
            clean_exit(1);
            host::evidence_sample(32, 3001, 0, 0, 87.1);
            clean_exit(0);
            assert!(!host::hardware_host_attempted());
            return;
        }
        let child = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "pipeline::evidence::tests::live_callbacks",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(child.status.success(), "{child:?}");
        let stdout = String::from_utf8(child.stdout).unwrap();
        let events: Vec<String> = stdout
            .lines()
            .filter_map(|line| line.split_once("GPU_TEST ").map(|(_, row)| row.to_owned()))
            .collect();
        assert_eq!(events.len(), 5, "{stdout}");
        for (row, name) in events.iter().zip([
            "startup",
            "render phases",
            "sample",
            "sample",
            "end",
        ]) {
            assert!(row.starts_with(&format!("{{\"event\":\"{name}\"")), "{stdout}");
        }
        for row in &events[..2] {
            for field in [
                "\"order_violations\":0",
                "\"profile_hit\":0",
                "\"source_fallback_verified\":0",
                "\"manifest_current\":0",
                "\"entries\":0",
                "\"manifest_skipped\":0",
            ] {
                assert!(row.contains(field), "{row}");
            }
        }
        for (row, (frames, draws, present, gpu)) in events[2..4]
            .iter()
            .zip([(21, 2049, 21, 75), (32, 3001, 53, 87)])
        {
            for field in [
                format!("\"frames\":{frames}"),
                format!("\"draws\":{draws}"),
                format!("\"present\":{present}"),
                format!("\"gpuPercent\":{gpu}"),
                "\"RayTracing\":23".to_owned(),
                "\"Bind\":7".to_owned(),
            ] {
                assert!(row.contains(&field), "{row}");
            }
        }
        assert_eq!(events[4], r#"{"event":"end"}"#);
    }
}
