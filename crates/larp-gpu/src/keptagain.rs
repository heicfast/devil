//! The kept textures' two-queue protection (SLRU/2Q): a texture asked for
//! again soon after its drop is protected while it is used regularly, so
//! the over-budget eviction of the kept-mip store stops thrashing the
//! textures a scene revisits. From larp-more-better v0.6.2
//! (GPL-3.0-or-later, same lineage as this tree).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub(crate) type Key = (u32, u32, u32);

const AGAIN_MS: u64 = 60_000;
const PROTECT_MS: u64 = 300_000;
pub(crate) const PROTECTED_SHARE: (usize, usize) = (3, 4);
const MOST_NAMES: usize = 65_536;

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if let Some(&on) = ON.get() {
        return on;
    }
    let Some(dedicated) = crate::texheap::card_vram() else { return false };
    *ON.get_or_init(|| {
        let on = wanted(std::env::var("LARP_KEPT_AGAIN").ok().as_deref(), dedicated);
        if on {
            tracing::info!(
                "LARP_KEPT_AGAIN=1: a kept texture asked for again within {} s of its drop is protected while it is used \
                 at least every {} s (at most {} of {} of the kept textures): when it comes up to be dropped it is kept \
                 as if new and the next one goes",
                AGAIN_MS / 1000,
                PROTECT_MS / 1000,
                PROTECTED_SHARE.0,
                PROTECTED_SHARE.1
            );
        } else if crate::texheap::compacting_card(dedicated) {
            tracing::info!("LARP_KEPT_AGAIN=0: SLRU/2Q kept-mip protection disabled (FIFO/LRU)");
        }
        on
    })
}

fn wanted(var: Option<&str>, dedicated: u64) -> bool {
    crate::texheap::compacting_card(dedicated) && !var.is_some_and(|v| v.trim() == "0")
}

pub(crate) fn now_ms() -> u64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

#[derive(Default)]
pub(crate) struct Guard {
    dropped: HashMap<Key, u64>,
    protected: HashMap<Key, u64>,
    forced: Option<bool>,
}

impl Guard {
    #[cfg(test)]
    pub(crate) fn forced(on: bool) -> Self {
        Self { forced: Some(on), ..Self::default() }
    }

    pub(crate) fn active(&self) -> bool {
        self.forced.unwrap_or_else(on)
    }

    pub(crate) fn hold_to(&mut self, limit: usize) {
        if self.protected.len() <= limit {
            return;
        }
        let mut by_use: Vec<(u64, Key)> = self.protected.iter().map(|(&name, &last)| (last, name)).collect();
        by_use.sort_unstable();
        let over = by_use.len() - limit;
        for (_, name) in by_use.into_iter().take(over) {
            self.protected.remove(&name);
        }
    }

    pub(crate) fn dropped(&mut self, name: Key, now: u64) {
        add(DROPS, 1);
        self.protected.remove(&name);
        if self.dropped.len() >= MOST_NAMES {
            prune(&mut self.dropped, |&at| at);
        }
        self.dropped.insert(name, now);
    }

    pub(crate) fn asked(&mut self, name: Key, now: u64, limit: usize) {
        let Some(at) = self.dropped.remove(&name) else { return };
        add(AGAIN, 1);
        if now.saturating_sub(at) > AGAIN_MS {
            return;
        }
        add(AGAIN_SOON, 1);
        if self.protected.len() >= limit {
            self.protected.retain(|_, &mut last| now.saturating_sub(last) <= PROTECT_MS);
        }
        if self.protected.len() < limit.min(MOST_NAMES) {
            self.protected.insert(name, now);
        }
    }

    pub(crate) fn found(&mut self, name: Key, now: u64) {
        if let Some(last) = self.protected.get_mut(&name) {
            *last = now;
        }
    }

    pub(crate) fn pass_over(&mut self, name: Key, bytes: u64, now: u64) -> bool {
        let Some(&last) = self.protected.get(&name) else { return false };
        if now.saturating_sub(last) > PROTECT_MS {
            self.protected.remove(&name);
            return false;
        }
        add(CHANCES, 1);
        add(CHANCE_BYTES, bytes);
        true
    }

    pub(crate) fn holding(&self) -> usize {
        self.protected.len()
    }
}

pub(crate) fn limit(kept: usize) -> usize {
    kept * PROTECTED_SHARE.0 / PROTECTED_SHARE.1
}

fn prune<V>(map: &mut HashMap<Key, V>, at: impl Fn(&V) -> u64) {
    let mut times: Vec<u64> = map.values().map(&at).collect();
    let mid = times.len() / 2;
    let (_, &mut cut, _) = times.select_nth_unstable(mid);
    let before = map.len();
    map.retain(|_, v| at(v) >= cut);
    if map.len() == before {
        map.clear();
    }
}

const DROPS: usize = 0;
const AGAIN: usize = 1;
const AGAIN_SOON: usize = 2;
const CHANCES: usize = 3;
const CHANCE_BYTES: usize = 4;
static COUNTS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
pub(crate) static HOLDING: AtomicU64 = AtomicU64::new(0);

fn add(at: usize, n: u64) {
    COUNTS[at].fetch_add(n, Relaxed);
}

/// The 30-second line (from the 1 Hz sweep) while the protection is on.
pub(crate) fn second() {
    static LAST: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    static WAS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
    if !on() {
        return;
    }
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let t = last.get_or_insert_with(std::time::Instant::now);
        if t.elapsed() < std::time::Duration::from_secs(30) {
            return;
        }
        *t = std::time::Instant::now();
    }
    let c: [u64; 5] = std::array::from_fn(|i| COUNTS[i].load(Relaxed));
    let d: [u64; 5] = std::array::from_fn(|i| c[i] - WAS[i].swap(c[i], Relaxed));
    if c[DROPS] == 0 {
        return;
    }
    tracing::info!("{}", line(&c, &d, HOLDING.load(Relaxed)));
}

fn per_1000(n: u64, of: u64) -> f64 {
    n as f64 * 1000.0 / of.max(1) as f64
}

fn line(c: &[u64; 5], d: &[u64; 5], holding: u64) -> String {
    format!(
        "kept textures asked again (LARP_KEPT_AGAIN=1): the last 30 s: drops {}, asked again {} ({:.1} per 1000 drops; \
         within {} s {}), drops passed over (protected) {} ({} MB kept); the run: drops {}, asked again {} ({:.1} per \
         1000), passed over {} ({} MB); textures protected now {holding}",
        d[DROPS],
        d[AGAIN],
        per_1000(d[AGAIN], d[DROPS]),
        AGAIN_MS / 1000,
        d[AGAIN_SOON],
        d[CHANCES],
        d[CHANCE_BYTES] >> 20,
        c[DROPS],
        c[AGAIN],
        per_1000(c[AGAIN], c[DROPS]),
        c[CHANCES],
        c[CHANCE_BYTES] >> 20,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Key = (1, 2, 0);
    const B: Key = (3, 4, 1);

    #[test]
    fn a_texture_asked_again_soon_is_protected_and_passes_over() {
        let mut g = Guard::forced(true);
        g.dropped(A, 1_000);
        g.asked(A, 10_000, 8);
        assert!(g.holding() == 1);
        // The protection has a share of the kept store: asked with a small
        // limit and the map full, the protection trims to the limit.
        g.dropped(B, 10_000);
        g.asked(B, 11_000, 1);
        assert!(g.holding() <= 1);
        assert!(g.pass_over(A, 4 << 20, 12_000));
        assert_eq!(super::COUNTS[CHANCES].load(Relaxed), 1);
    }

    #[test]
    fn an_old_ask_again_is_not_protected_and_stale_protection_expires() {
        let mut g = Guard::forced(true);
        g.dropped(A, 0);
        // 61 s later: past AGAIN_MS.
        g.asked(A, 61_000, 8);
        assert_eq!(g.holding(), 0);
        g.dropped(B, 0);
        g.asked(B, 1_000, 8);
        assert_eq!(g.holding(), 1);
        // No use for PROTECT_MS (300 s on this tree, longer than lmb's
        // 30 s line): the pass-over drops it instead.
        assert!(!g.pass_over(B, 4 << 20, 302_000));
        assert_eq!(g.holding(), 0);
    }

    #[test]
    fn the_limit_is_a_share_of_the_kept_store() {
        assert_eq!(limit(0), 0);
        assert_eq!(limit(8), 6);
        assert_eq!(limit(9), 6);
    }
}
