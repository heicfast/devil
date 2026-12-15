//! Entries no run has used for a while leave the content-addressed caches.
//!
//! A cache key covers everything a result depends on (the translator's own
//! source for shaders, the driver for pipeline blobs), so an update leaves
//! the previous results under keys no later run asks for. Nothing removed
//! them: a translator change or a driver update added a full new set of
//! entries beside the old one each time.
//!
//! An entry's modification time is its last use. A hit refreshes it
//! ([`read_marking_use`]) when it is older than [`MARK_AFTER`], so a file is
//! written at most once every few days however often it is read. A run then
//! removes, in the background, the entries of the content-addressed folders
//! ([`prune_unused`]) not used for `LARP_CACHE_MAX_AGE_DAYS` days (default
//! [`DEFAULT_MAX_AGE_DAYS`], `0` keeps everything). A removed entry that is
//! wanted again is a miss: it is made again, as after an update.
//!
//! Only `<root>/<2 hex digits>/<hex digits>` entries and the temporary files
//! of [`crate::Cache::store`] beside them are considered, so lists and
//! manifests kept elsewhere under the same roots are never touched.

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A hit refreshes an entry's time only when it is older than this.
pub const MARK_AFTER: Duration = Duration::from_secs(3 * 24 * 3600);
/// Unused entries older than this many days are removed by default.
pub const DEFAULT_MAX_AGE_DAYS: u64 = 30;
/// How long a run waits before it starts removing: its startup reads the
/// caches hardest.
const START_AFTER: Duration = Duration::from_secs(90);

/// Soft size cap of the shader translations (`LARP_SHADER_CACHE_MAX_GB`):
/// over it, the oldest-mtime entries leave until the root holds three
/// quarters of it. `0` leaves them uncapped.
const DEFAULT_SHADER_MAX_GB: u64 = 4;
/// Soft size cap of each pipeline-blob folder (`LARP_PIPELINE_CACHE_MAX_GB`),
/// same rules as the shader cap. From Praisser/DarlingLucia `cacheprune.rs`
/// (GPL-3.0-or-later, same family), which measured the two caches growing
/// past any age bound on variant-heavy titles.
const DEFAULT_PIPELINE_MAX_GB: u64 = 8;
/// A size cap evicts down to this share of itself (three quarters), so the
/// pass does not repeat on the next entry.
const CAP_FLOOR_NUM: u64 = 3;
/// Cap denominator ([`CAP_FLOOR_NUM`]).
const CAP_FLOOR_DEN: u64 = 4;
/// Entries at least this new are never evicted by a size cap, so a run
/// populating its cache is never raced by the pass.
const MIN_PRUNE_AGE: Duration = Duration::from_secs(10 * 60);
/// How large a cap asked for in GiB may be.
const MOST_GB: u64 = 128;

/// The whole entry at `path`, refreshing its modification time first when
/// it is older than [`MARK_AFTER`]. The refresh is best effort: a cache on
/// read-only storage still reads.
pub fn read_marking_use(path: &Path) -> io::Result<Vec<u8>> {
    let mut file = std::fs::File::open(path)?;
    let meta = file.metadata()?;
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.read_to_end(&mut bytes)?;
    drop(file);
    mark_use(path, meta.modified().ok(), SystemTime::now());
    Ok(bytes)
}

/// Sets `path`'s modification time to `now` if `modified` is older than
/// [`MARK_AFTER`] (or unknown).
fn mark_use(path: &Path, modified: Option<SystemTime>, now: SystemTime) {
    let stale = modified.is_none_or(|m| now.duration_since(m).is_ok_and(|age| age >= MARK_AFTER));
    if stale {
        let _ = std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|f| f.set_modified(now));
    }
}

/// `LARP_CACHE_MAX_AGE_DAYS`: `None` when unused entries are kept.
pub fn max_age_from_env() -> Option<Duration> {
    max_age(std::env::var("LARP_CACHE_MAX_AGE_DAYS").ok().as_deref())
}

/// `LARP_CACHE_PRUNE=0` keeps every entry: neither the age pass nor the size
/// caps remove anything (a diagnostic's caches survive the run).
pub fn pruning_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("LARP_CACHE_PRUNE").ok().as_deref() != Some("0")
    })
}

/// `LARP_SHADER_CACHE_MAX_GB` / `LARP_PIPELINE_CACHE_MAX_GB`:
/// the soft size cap in GiB, `None` when uncapped. Junk parses as the
/// default; `0` asks for no cap; anything above [`MOST_GB`] clamps to it.
fn cap_from_env(name: &str, default_gb: u64) -> Option<u64> {
    cap_from(name, std::env::var(name).ok().as_deref(), default_gb)
}

fn cap_from(name: &str, value: Option<&str>, default_gb: u64) -> Option<u64> {
    match value.map(str::trim).filter(|s| !s.is_empty()) {
        None => Some(default_gb << 30),
        Some(v) => match v.parse::<u64>() {
            Ok(0) => None,
            Ok(gb) => Some(gb.min(MOST_GB) << 30),
            Err(_) => {
                tracing::warn!(value = v, "{name}: not a number of GiB, using {default_gb}");
                Some(default_gb << 30)
            }
        },
    }
}

fn max_age(value: Option<&str>) -> Option<Duration> {
    let days = match value.map(str::trim) {
        None | Some("") => DEFAULT_MAX_AGE_DAYS,
        Some(v) => match v.parse::<u64>() {
            Ok(days) => days,
            Err(_) => {
                tracing::warn!(
                    value = v,
                    "LARP_CACHE_MAX_AGE_DAYS: not a number of days, using {DEFAULT_MAX_AGE_DAYS}"
                );
                DEFAULT_MAX_AGE_DAYS
            }
        },
    };
    (days > 0).then(|| Duration::from_secs(days.saturating_mul(24 * 3600)))
}

/// What [`prune_unused`] did in one root.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pruned {
    /// Entries removed, and their bytes.
    pub removed: u64,
    pub removed_bytes: u64,
    /// Entries left because they were used recently.
    pub kept: u64,
    /// Entries that could not be checked or removed (in use, permissions).
    pub failed: u64,
}

fn hex(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Removes from `root` the content-addressed entries whose modification
/// time is older than `max_age` at `now`.
pub fn prune_unused(root: &Path, max_age: Duration, now: SystemTime) -> Pruned {
    let mut pruned = Pruned::default();
    let Some(cutoff) = now.checked_sub(max_age) else {
        return pruned;
    };
    let Ok(shards) = std::fs::read_dir(root) else {
        return pruned;
    };
    for shard in shards.flatten() {
        let name = shard.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.len() != 2 || !hex(name) || !shard.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(shard.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            if !(hex(file_name) || file_name.starts_with(".tmp-")) {
                continue;
            }
            if !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            match remove_if_older(&entry.path(), cutoff) {
                Ok(Some(bytes)) => {
                    pruned.removed += 1;
                    pruned.removed_bytes += bytes;
                }
                Ok(None) => pruned.kept += 1,
                Err(_) => pruned.failed += 1,
            }
        }
        // An emptied shard folder goes too; one still in use stays.
        let _ = std::fs::remove_dir(shard.path());
    }
    pruned
}

/// One content-addressed entry a size cap may evict: its path, its bytes,
/// and when it was last modified (the scan's time; the removal re-checks
/// on its own handle).
struct Candidate {
    path: PathBuf,
    modified: SystemTime,
}

/// Enforces `cap` on `root`: when the content-addressed entries hold more
/// than it, the oldest-modified ones leave (never one modified within
/// [`MIN_PRUNE_AGE`] of `now`) until the root holds three quarters of it —
/// adapted from Praisser/DarlingLucia `cacheprune.rs` (GPL-3.0-or-later,
/// same family), this tree's shard layout and removal checks. `None` is a
/// root without a cap. An evicted entry wanted again is a miss: it is made
/// again, as after an update.
pub fn enforce_size_cap(root: &Path, cap: Option<u64>, now: SystemTime) -> Pruned {
    let mut pruned = Pruned::default();
    let Some(cap) = cap else { return pruned };
    let Ok(shards) = std::fs::read_dir(root) else {
        return pruned;
    };
    let fresh = now
        .checked_sub(MIN_PRUNE_AGE)
        .expect("the clock is past 1970 plus ten minutes");
    let mut held = 0u64;
    let mut candidates = Vec::new();
    for shard in shards.flatten() {
        let name = shard.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.len() != 2 || !hex(name) || !shard.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(shard.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            if !(hex(file_name) || file_name.starts_with(".tmp-")) {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let bytes = meta.len();
            held += bytes;
            match meta.modified() {
                Ok(modified) if modified < fresh => candidates.push(Candidate {
                    path: entry.path(),
                    modified,
                }),
                _ => pruned.kept += 1,
            }
        }
    }
    if held <= cap {
        return pruned;
    }
    // Evict oldest-first until three quarters of the cap: the pass does not
    // repeat on the entry after. Fresh entries never leave, whatever it takes.
    let floor = cap * CAP_FLOOR_NUM / CAP_FLOOR_DEN;
    candidates.sort_by_key(|c| c.modified);
    for c in candidates {
        if held <= floor {
            break;
        }
        // The removal re-checks the file's time on its own handle: an entry
        // a writer re-made fresh since the scan stays.
        match remove_if_older(&c.path, fresh) {
            Ok(Some(bytes)) => {
                held -= bytes;
                pruned.removed += 1;
                pruned.removed_bytes += bytes;
            }
            Ok(None) => pruned.kept += 1,
            Err(_) => pruned.failed += 1,
        }
    }
    pruned
}

/// Removes the file at `path` if it was last modified before `cutoff`;
/// `Some(its length)` when it was removed. The time is checked on the same
/// handle the file is removed through, so an entry that a writer published
/// under this name since the scan (a new file, with a new time) is never
/// the one removed.
#[cfg(windows)]
fn remove_if_older(path: &Path, cutoff: SystemTime) -> io::Result<Option<u64>> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_DISPOSITION_INFO, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, FileDispositionInfo, SetFileInformationByHandle,
    };

    let file = std::fs::OpenOptions::new()
        .access_mode(DELETE | FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .open(path)?;
    let meta = file.metadata()?;
    if meta.modified()? >= cutoff {
        return Ok(None);
    }
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: a handle opened above with DELETE access, and a disposition
    // record of the size given, both alive for the call.
    let ok = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle() as _,
            FileDispositionInfo,
            (&raw const info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // The file goes when this, its last handle of ours, closes.
    Ok(Some(meta.len()))
}

#[cfg(not(windows))]
fn remove_if_older(path: &Path, cutoff: SystemTime) -> io::Result<Option<u64>> {
    let meta = std::fs::metadata(path)?;
    if meta.modified()? >= cutoff {
        return Ok(None);
    }
    std::fs::remove_file(path)?;
    Ok(Some(meta.len()))
}

/// Starts a background thread that, after the run's startup, keeps the
/// caches bounded: first the entries no run has used for
/// `LARP_CACHE_MAX_AGE_DAYS` days go, then each root over its soft size cap
/// (`LARP_SHADER_CACHE_MAX_GB` for the translations, one
/// `LARP_PIPELINE_CACHE_MAX_GB` for every blob folder) evicts its
/// oldest-mtime entries. Does nothing when `LARP_CACHE_MAX_AGE_DAYS=0`,
/// when a cap is `0`, or when `LARP_CACHE_PRUNE=0`.
pub fn prune_in_background(shaders: PathBuf, pipelines: Vec<PathBuf>) {
    if !pruning_enabled() {
        tracing::info!("cache: no entry is removed (LARP_CACHE_PRUNE=0)");
        return;
    }
    let shader_cap = cap_from_env("LARP_SHADER_CACHE_MAX_GB", DEFAULT_SHADER_MAX_GB);
    let pipeline_cap = cap_from_env("LARP_PIPELINE_CACHE_MAX_GB", DEFAULT_PIPELINE_MAX_GB);
    let Some(max_age) = max_age_from_env() else {
        tracing::info!("cache: unused entries are kept (LARP_CACHE_MAX_AGE_DAYS=0)");
        return;
    };
    let spawned = std::thread::Builder::new().name("larp-cache-prune".into()).spawn(move || {
        std::thread::sleep(START_AFTER);
        background_io();
        for root in std::iter::once(shaders).chain(pipelines) {
            let age_pass = prune_unused(&root, max_age, SystemTime::now());
            let cap = if root.ends_with("shaders") { shader_cap } else { pipeline_cap };
            let cap_pass = enforce_size_cap(&root, cap, SystemTime::now());
            let days = max_age.as_secs() / (24 * 3600);
            let removed = age_pass.removed + cap_pass.removed;
            let bytes = age_pass.removed_bytes + cap_pass.removed_bytes;
            if removed > 0 || age_pass.failed > 0 || cap_pass.failed > 0 {
                tracing::info!(
                    root = %root.display(),
                    removed,
                    mb = bytes >> 20,
                    kept = age_pass.kept + cap_pass.kept,
                    failed = age_pass.failed + cap_pass.failed,
                    "cache: removed unused ({days} days) and over-cap entries"
                );
            } else {
                tracing::debug!(root = %root.display(), kept = age_pass.kept + cap_pass.kept, "cache: nothing unused or over cap");
            }
        }
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "cache: cannot start removing unused entries");
    }
}

/// Lowers this thread's I/O and memory priority, so the removal stays out
/// of the way of the game's own reads.
fn background_io() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
        };
        // SAFETY: the pseudo handle of the calling thread.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cache, CacheKey};

    const DAY: Duration = Duration::from_secs(24 * 3600);

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("larp-cache-age-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn set_age(path: &Path, now: SystemTime, age: Duration) {
        let f = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        f.set_modified(now - age).unwrap();
    }

    fn entry(cache: &Cache, name: &[u8], bytes: &[u8]) -> PathBuf {
        let key = CacheKey::for_version("age", 1, name);
        cache.store(&key, bytes).unwrap();
        cache.path_for(&key)
    }

    #[test]
    fn entries_unused_past_the_age_go_and_recent_ones_stay() {
        let scratch = Scratch::new("prune");
        let cache = Cache::open(&scratch.0).unwrap();
        let now = SystemTime::now();
        let old = entry(&cache, b"old", b"0123456789");
        let recent = entry(&cache, b"recent", b"abc");
        let edge = entry(&cache, b"edge", b"x");
        set_age(&old, now, 45 * DAY);
        set_age(&recent, now, 2 * DAY);
        set_age(&edge, now, 30 * DAY - Duration::from_secs(60));

        let p = prune_unused(&scratch.0, 30 * DAY, now);
        assert_eq!(
            p,
            Pruned {
                removed: 1,
                removed_bytes: 10,
                kept: 2,
                failed: 0
            }
        );
        assert!(!old.exists());
        assert!(recent.exists() && edge.exists());
        // The old entry's shard folder went with it unless another entry shares it.
        let shard = old.parent().unwrap();
        assert_eq!(
            shard.exists(),
            shard == recent.parent().unwrap() || shard == edge.parent().unwrap()
        );
    }

    #[test]
    fn only_content_addressed_entries_are_considered() {
        let scratch = Scratch::new("layout");
        let now = SystemTime::now();
        let keep = |p: &Path| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"kept").unwrap();
            set_age(p, now, 400 * DAY);
        };
        // A manifest beside the shards, a folder with a longer name, a
        // non-hex file name inside a shard, and a nested folder.
        let manifest = scratch.0.join("warm-manifest.bin");
        let not_shard = scratch.0.join("blobs").join("ab").join("cdef");
        let not_hex = scratch.0.join("ab").join("notes.txt");
        let nested = scratch.0.join("cd").join("ef").join("0123");
        for p in [&manifest, &not_shard, &not_hex, &nested] {
            keep(p);
        }
        let tmp = scratch.0.join("ab").join(".tmp-42-0");
        keep(&tmp);

        let p = prune_unused(&scratch.0, 30 * DAY, now);
        assert_eq!(
            p.removed, 1,
            "only the old temporary file beside the entries"
        );
        assert!(!tmp.exists());
        for p in [&manifest, &not_shard, &not_hex, &nested] {
            assert!(p.exists(), "{} was touched", p.display());
        }
    }

    #[test]
    fn a_hit_refreshes_an_old_entry_but_not_a_recent_one() {
        let scratch = Scratch::new("mark");
        let cache = Cache::open(&scratch.0).unwrap();
        let now = SystemTime::now();
        let old = entry(&cache, b"old", b"payload");
        let recent = entry(&cache, b"recent", b"payload");
        set_age(&old, now, 10 * DAY);
        set_age(&recent, now, DAY);
        let recent_before = std::fs::metadata(&recent).unwrap().modified().unwrap();

        assert_eq!(read_marking_use(&old).unwrap(), b"payload");
        assert_eq!(read_marking_use(&recent).unwrap(), b"payload");

        let old_after = std::fs::metadata(&old).unwrap().modified().unwrap();
        assert!(
            now.duration_since(old_after).unwrap_or_default() < DAY,
            "a used entry is young again"
        );
        assert_eq!(
            std::fs::metadata(&recent).unwrap().modified().unwrap(),
            recent_before,
            "no write for a recent one"
        );
        // So a used entry survives the next removal.
        assert_eq!(
            prune_unused(&scratch.0, 7 * DAY, SystemTime::now()).removed,
            0
        );
    }

    #[cfg(windows)]
    #[test]
    fn an_old_entry_held_open_without_delete_sharing_is_left_and_counted() {
        use std::os::windows::fs::OpenOptionsExt;

        let scratch = Scratch::new("held");
        let cache = Cache::open(&scratch.0).unwrap();
        let now = SystemTime::now();
        let held = entry(&cache, b"held", b"bytes");
        set_age(&held, now, 90 * DAY);
        let _reader = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1) // FILE_SHARE_READ without FILE_SHARE_DELETE
            .open(&held)
            .unwrap();

        let p = prune_unused(&scratch.0, 30 * DAY, now);
        assert_eq!((p.removed, p.failed), (0, 1));
        assert!(held.exists());
    }

    #[test]
    fn an_entry_published_again_since_the_scan_is_kept() {
        let scratch = Scratch::new("republished");
        let cache = Cache::open(&scratch.0).unwrap();
        let now = SystemTime::now();
        let path = entry(&cache, b"again", b"old bytes");
        set_age(&path, now, 90 * DAY);
        // A writer replaces the entry after the scan saw the old one.
        entry(&cache, b"again", b"new bytes");
        assert_eq!(remove_if_older(&path, now - 30 * DAY).unwrap(), None);
        assert_eq!(std::fs::read(&path).unwrap(), b"new bytes");
    }

    #[test]
    fn a_missing_entry_reads_as_not_found() {
        let scratch = Scratch::new("missing");
        let e = read_marking_use(&scratch.0.join("ab").join("cd")).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn the_age_comes_from_the_environment_with_zero_to_keep_everything() {
        assert_eq!(max_age(None), Some(DAY * DEFAULT_MAX_AGE_DAYS as u32));
        assert_eq!(max_age(Some("")), Some(DAY * DEFAULT_MAX_AGE_DAYS as u32));
        assert_eq!(max_age(Some(" 7 ")), Some(7 * DAY));
        assert_eq!(max_age(Some("0")), None);
        assert_eq!(
            max_age(Some("soon")),
            Some(DAY * DEFAULT_MAX_AGE_DAYS as u32)
        );
    }

    #[test]
    fn a_missing_root_prunes_nothing() {
        let p = prune_unused(
            Path::new("Z:\\larp-no-such-cache-root"),
            DAY,
            SystemTime::now(),
        );
        assert_eq!(p, Pruned::default());
    }

    #[test]
    fn a_size_cap_evicts_the_oldest_down_to_three_quarters_keeping_the_fresh() {
        let scratch = Scratch::new("cap");
        let cache = Cache::open(&scratch.0).unwrap();
        let now = SystemTime::now();
        // Four entries of 1 KiB (4096 held) under a 2048-byte cap evict down
        // to the floor of 1536: the three old ones go, the fresh one stays
        // whatever the total.
        let oldest = entry(&cache, b"oldest", &[7u8; 1024]);
        let old = entry(&cache, b"old", &[7u8; 1024]);
        let young = entry(&cache, b"young", &[7u8; 1024]);
        let fresh = entry(&cache, b"fresh", &[7u8; 1024]);
        set_age(&oldest, now, 20 * DAY);
        set_age(&old, now, 10 * DAY);
        set_age(&young, now, 2 * DAY);
        set_age(&fresh, now, Duration::from_secs(5)); // inside MIN_PRUNE_AGE

        let p = enforce_size_cap(&scratch.0, Some(2048), now);
        assert_eq!(
            p,
            Pruned {
                removed: 3,
                removed_bytes: 3072,
                kept: 1, // the fresh entry, never evictable
                failed: 0
            }
        );
        assert!(!oldest.exists() && !old.exists() && !young.exists());
        assert!(fresh.exists());
    }

    #[test]
    fn a_size_cap_without_fresh_wins_what_it_must_and_none_keeps_everything() {
        let scratch = Scratch::new("cap-none");
        let cache = Cache::open(&scratch.0).unwrap();
        let now = SystemTime::now();
        // Four evictable entries of 1 KiB (4096 held) under a 3072-byte cap:
        // the floor is 2304, so the two oldest go and the pass stops there.
        let a = entry(&cache, b"a", &[1u8; 1024]);
        let b = entry(&cache, b"b", &[1u8; 1024]);
        let c = entry(&cache, b"c", &[1u8; 1024]);
        let d = entry(&cache, b"d", &[1u8; 1024]);
        set_age(&a, now, 40 * DAY);
        set_age(&b, now, 30 * DAY);
        set_age(&c, now, 20 * DAY);
        set_age(&d, now, 10 * DAY);

        // No cap: everything stays.
        assert_eq!(enforce_size_cap(&scratch.0, None, now), Pruned::default());
        let p = enforce_size_cap(&scratch.0, Some(3072), now);
        assert_eq!(
            p,
            Pruned {
                removed: 2,
                removed_bytes: 2048,
                kept: 0,
                failed: 0
            }
        );
        assert!(!a.exists() && !b.exists());
        assert!(c.exists() && d.exists());
    }

    #[test]
    fn an_under_cap_root_and_a_missing_root_evict_nothing() {
        let scratch = Scratch::new("cap-under");
        let cache = Cache::open(&scratch.0).unwrap();
        let path = entry(&cache, b"under", &[1u8; 16]);
        set_age(&path, SystemTime::now(), 400 * DAY);
        // Old enough to evict, but the root is far under the cap: nothing
        // leaves, and an unvisited candidate is not counted as kept.
        assert_eq!(
            enforce_size_cap(&scratch.0, Some(1 << 30), SystemTime::now()),
            Pruned::default()
        );
        assert!(path.exists());
        assert_eq!(
            enforce_size_cap(Path::new("Z:\\larp-no-such-cache-root"), Some(1), SystemTime::now()),
            Pruned::default()
        );
    }

    #[test]
    fn caps_come_from_the_environment_with_zero_uncapped_and_a_clamp() {
        assert_eq!(
            cap_from("LARP_SHADER_CACHE_MAX_GB", None, DEFAULT_SHADER_MAX_GB),
            Some(DEFAULT_SHADER_MAX_GB << 30)
        );
        assert_eq!(
            cap_from("LARP_PIPELINE_CACHE_MAX_GB", Some(" 16 "), DEFAULT_PIPELINE_MAX_GB),
            Some(16 << 30)
        );
        assert_eq!(cap_from("LARP_SHADER_CACHE_MAX_GB", Some("0"), 4), None);
        assert_eq!(
            cap_from("LARP_PIPELINE_CACHE_MAX_GB", Some("junk"), DEFAULT_PIPELINE_MAX_GB),
            Some(DEFAULT_PIPELINE_MAX_GB << 30)
        );
        assert_eq!(
            cap_from("LARP_SHADER_CACHE_MAX_GB", Some("99999"), 4),
            Some(MOST_GB << 30)
        );
    }
}
