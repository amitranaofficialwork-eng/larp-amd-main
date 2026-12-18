//! Per-list fast path for repeated shadow holds. Only the locked copies_held
//! map owns references. Each populated way is an exact key from that map.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const SETS: usize = 64;

pub(super) struct RecentHolds([[AtomicUsize; 2]; SETS]);

impl Default for RecentHolds {
    fn default() -> Self {
        Self([const { [const { AtomicUsize::new(0) }; 2] }; SETS])
    }
}

#[inline(always)]
fn set(copy: usize) -> usize {
    ((copy as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - SETS.ilog2())) as usize
}

impl RecentHolds {
    #[inline(always)]
    pub(super) fn contains(&self, copy: usize) -> bool {
        debug_assert_ne!(copy, 0);
        let [first, second] = &self.0[set(copy)];
        first.load(Relaxed) == copy || second.load(Relaxed) == copy
    }

    /// Writers hold the deferred lock. A concurrent miss just rechecks the
    /// owning map under the same lock. Hits never write cache lines.
    #[inline(always)]
    pub(super) fn remember(&self, copy: usize) {
        debug_assert_ne!(copy, 0);
        let [first, second] = &self.0[set(copy)];
        let old = first.load(Relaxed);
        if old != copy {
            second.store(old, Relaxed);
            first.store(copy, Relaxed);
        }
    }

    pub(super) fn clear(&self) {
        for ways in &self.0 {
            for key in ways {
                key.store(0, Relaxed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collisions_preserve_two_exact_holds_and_reset_forgets_both() {
        let cache = RecentHolds::default();
        let mut keys = (1..).map(|i| i * 64).filter(|&k| set(k) == set(64));
        let [a, b, c] = std::array::from_fn(|_| keys.next().unwrap());
        cache.remember(a);
        cache.remember(b);
        cache.remember(b);
        assert!(cache.contains(a) && cache.contains(b));
        assert!(!cache.contains(c));
        cache.remember(c);
        assert!(!cache.contains(a));
        assert!(cache.contains(b) && cache.contains(c));
        cache.clear();
        assert!(!cache.contains(b) && !cache.contains(c));
    }
}
