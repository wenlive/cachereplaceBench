use crate::cache::Cache;

/// Clock (Second-Chance) page-replacement algorithm.
///
/// Maintains a circular buffer of frames, each with a reference bit.
/// A clock hand scans until it finds a frame with ref_bit == 0 and
/// evicts it; frames with ref_bit == 1 get a "second chance"
/// (bit cleared, hand advances).
pub struct ClockCache {
    frames: Vec<Frame>,
    hand: usize,
    hits: u64,
    misses: u64,
}

struct Frame {
    page: Option<usize>, // None = empty slot
    ref_bit: bool,
}

impl ClockCache {
    /// Number of resident pages (occupied slots).
    fn resident_count(&self) -> usize {
        self.frames.iter().filter(|f| f.page.is_some()).count()
    }

    /// Find the index of `page` in `frames`, if present.
    fn find_page(&self, page: usize) -> Option<usize> {
        self.frames.iter().position(|f| f.page == Some(page))
    }

    /// Scan from `hand` to find a victim frame.  Clears ref bits
    /// along the way.  Returns the victim index and advances `hand`
    /// past it.
    fn find_victim(&mut self) -> usize {
        let n = self.frames.len();
        loop {
            let f = &mut self.frames[self.hand];
            if !f.ref_bit {
                let victim = self.hand;
                self.hand = (self.hand + 1) % n;
                return victim;
            }
            // Give second chance: clear the bit and move on.
            f.ref_bit = false;
            self.hand = (self.hand + 1) % n;
        }
    }
}

impl ClockCache {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        ClockCache {
            frames: (0..cap)
                .map(|_| Frame {
                    page: None,
                    ref_bit: false,
                })
                .collect(),
            hand: 0,
            hits: 0,
            misses: 0,
        }
    }
}

impl Cache for ClockCache {
    fn access(&mut self, page: usize) -> bool {
        // 1. Check if page is already resident → hit.
        if let Some(i) = self.find_page(page) {
            self.frames[i].ref_bit = true;
            self.hits += 1;
            return true;
        }

        // 2. Miss — find victim and replace.
        self.misses += 1;
        let victim = self.find_victim();
        self.frames[victim].page = Some(page);
        self.frames[victim].ref_bit = true;
        false
    }

    fn name(&self) -> &'static str {
        "Clock"
    }
    fn capacity(&self) -> usize {
        self.frames.len()
    }
    fn len(&self) -> usize {
        self.resident_count()
    }
    fn hit_count(&self) -> u64 {
        self.hits
    }
    fn miss_count(&self) -> u64 {
        self.misses
    }
    fn reset_stats(&mut self) {
        self.hits = 0;
        self.misses = 0;
    }
}
