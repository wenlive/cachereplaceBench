use crate::clock::ClockCache;
use crate::arc::ArcCache;
use crate::lirs::LirsCache;
use crate::twoq::TwoQCache;

/// Common trait implemented by all page-replacement algorithms.
pub trait Cache {
    /// Access a page (read or write). Returns `true` on hit, `false` on miss.
    fn access(&mut self, page: usize) -> bool;

    /// Human-readable name of this algorithm.
    fn name(&self) -> &'static str;

    /// Total number of resident-page slots.
    fn capacity(&self) -> usize;

    /// Current number of resident pages.
    fn len(&self) -> usize;

    /// Number of hits since creation or last reset.
    fn hit_count(&self) -> u64;

    /// Number of misses since creation or last reset.
    fn miss_count(&self) -> u64;

    /// Reset statistics counters.
    fn reset_stats(&mut self);

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Enum dispatching to any of the four algorithms.
/// Allows easy runtime switching.
pub enum Algorithm {
    Clock(ClockCache),
    Arc(ArcCache),
    Lirs(LirsCache),
    TwoQ(TwoQCache),
}

impl Algorithm {
    /// Build an algorithm variant by name.  Capacity is the number of physical
    /// slots.  "clock" | "arc" | "lirs" | "2q" (case-insensitive prefix).
    pub fn new(name: &str, capacity: usize) -> Self {
        let n = name.to_lowercase();
        if n.starts_with("clock") {
            Algorithm::Clock(ClockCache::new(capacity))
        } else if n.starts_with("arc") {
            Algorithm::Arc(ArcCache::new(capacity))
        } else if n.starts_with("lirs") {
            Algorithm::Lirs(LirsCache::new(capacity))
        } else if n.starts_with("2q") || n.starts_with("twoq") {
            Algorithm::TwoQ(TwoQCache::new(capacity))
        } else {
            panic!("unknown algorithm: {name}.  Choose clock, arc, lirs, or 2q");
        }
    }

    pub fn all(capacity: usize) -> Vec<Self> {
        vec![
            Algorithm::Clock(ClockCache::new(capacity)),
            Algorithm::Arc(ArcCache::new(capacity)),
            Algorithm::Lirs(LirsCache::new(capacity)),
            Algorithm::TwoQ(TwoQCache::new(capacity)),
        ]
    }
}

impl Cache for Algorithm {
    fn access(&mut self, page: usize) -> bool {
        match self {
            Algorithm::Clock(c) => c.access(page),
            Algorithm::Arc(c) => c.access(page),
            Algorithm::Lirs(c) => c.access(page),
            Algorithm::TwoQ(c) => c.access(page),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Algorithm::Clock(_) => "Clock",
            Algorithm::Arc(_) => "ARC",
            Algorithm::Lirs(_) => "LIRS",
            Algorithm::TwoQ(_) => "2Q",
        }
    }

    fn capacity(&self) -> usize {
        match self {
            Algorithm::Clock(c) => c.capacity(),
            Algorithm::Arc(c) => c.capacity(),
            Algorithm::Lirs(c) => c.capacity(),
            Algorithm::TwoQ(c) => c.capacity(),
        }
    }

    fn len(&self) -> usize {
        match self {
            Algorithm::Clock(c) => c.len(),
            Algorithm::Arc(c) => c.len(),
            Algorithm::Lirs(c) => c.len(),
            Algorithm::TwoQ(c) => c.len(),
        }
    }

    fn hit_count(&self) -> u64 {
        match self {
            Algorithm::Clock(c) => c.hit_count(),
            Algorithm::Arc(c) => c.hit_count(),
            Algorithm::Lirs(c) => c.hit_count(),
            Algorithm::TwoQ(c) => c.hit_count(),
        }
    }

    fn miss_count(&self) -> u64 {
        match self {
            Algorithm::Clock(c) => c.miss_count(),
            Algorithm::Arc(c) => c.miss_count(),
            Algorithm::Lirs(c) => c.miss_count(),
            Algorithm::TwoQ(c) => c.miss_count(),
        }
    }

    fn reset_stats(&mut self) {
        match self {
            Algorithm::Clock(c) => c.reset_stats(),
            Algorithm::Arc(c) => c.reset_stats(),
            Algorithm::Lirs(c) => c.reset_stats(),
            Algorithm::TwoQ(c) => c.reset_stats(),
        }
    }
}
