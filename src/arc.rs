use crate::cache::Cache;
use std::collections::HashMap;

/// ARC (Adaptive Replacement Cache).
///
/// Balances recency (LRU) and frequency (LFU) automatically via four lists:
/// - `T1` — resident pages accessed once (LRU order).
/// - `T2` — resident pages accessed ≥ 2 times (LRU order).
/// - `B1` — ghost of pages evicted from T1.
/// - `B2` — ghost of pages evicted from T2.
///
/// An adaptive parameter `p` (0 ≤ p ≤ c) steers the target size of T1.
/// Ghost hits on B1/B2 nudge `p` up/down, shifting balance between
/// recency-friendliness and frequency-friendliness.
pub struct ArcCache {
    capacity: usize, // c = |T1| + |T2| upper bound
    p: usize,        // target T1 size, adaptive

    // Each list is kept in LRU order: index 0 = MRU (head), last = LRU (tail).
    t1: Vec<usize>,
    t2: Vec<usize>,
    b1: Vec<usize>,
    b2: Vec<usize>,

    /// Which list holds each live page.
    location: HashMap<usize, Loc>,

    hits: u64,
    misses: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loc {
    T1,
    T2,
    B1,
    B2,
}

// ---------------------------------------------------------------------------
// Internal helpers — operations on Vec<usize> as LRU list
// ---------------------------------------------------------------------------
impl ArcCache {
    /// Move `page` to the head (MRU position) of `list`.  Assumes it is
    /// already present somewhere in the list.
    fn move_to_head(list: &mut Vec<usize>, page: usize) {
        list.retain(|&x| x != page);
        list.insert(0, page);
    }

    /// Remove and return the tail (LRU) page.
    fn pop_tail(list: &mut Vec<usize>) -> Option<usize> {
        list.pop()
    }

    /// Push `page` to the head of `list`.
    fn push_head(list: &mut Vec<usize>, page: usize) {
        list.insert(0, page);
    }

    /// Remove `page` from whichever internal list it is in.
    fn remove_from_list(&mut self, page: usize, loc: Loc) {
        let list = match loc {
            Loc::T1 => &mut self.t1,
            Loc::T2 => &mut self.t2,
            Loc::B1 => &mut self.b1,
            Loc::B2 => &mut self.b2,
        };
        list.retain(|&x| x != page);
    }

    /// Resident page count.
    fn resident_len(&self) -> usize {
        self.t1.len() + self.t2.len()
    }

    /// Replace one resident page, moving it to the appropriate ghost list.
    /// Implements the standard ARC `replace` subroutine.
    fn replace(&mut self, x_in_b2: bool) {
        // Condition: evict from T1 if T1 is non-empty AND
        //   (|T1| > p  OR  (x is in B2 and |T1| == p))
        let evict_t1 = !self.t1.is_empty()
            && (self.t1.len() > self.p || (x_in_b2 && self.t1.len() == self.p));

        if evict_t1 {
            let victim = Self::pop_tail(&mut self.t1).unwrap();
            self.location.remove(&victim);
            Self::push_head(&mut self.b1, victim);
            self.location.insert(victim, Loc::B1);
            // Bound ghost list.
            while self.b1.len() > self.capacity {
                let old = self.b1.pop().unwrap();
                self.location.remove(&old);
            }
        } else {
            let victim = Self::pop_tail(&mut self.t2).unwrap();
            self.location.remove(&victim);
            Self::push_head(&mut self.b2, victim);
            self.location.insert(victim, Loc::B2);
            while self.b2.len() > self.capacity {
                let old = self.b2.pop().unwrap();
                self.location.remove(&old);
            }
        }
    }

    pub fn new(capacity: usize) -> Self {
        ArcCache {
            capacity: capacity.max(1),
            p: 0,
            t1: Vec::new(),
            t2: Vec::new(),
            b1: Vec::new(),
            b2: Vec::new(),
            location: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }
}

impl Cache for ArcCache {
    fn access(&mut self, page: usize) -> bool {
        match self.location.get(&page).copied() {
            // ------------------------------------------------
            // Case 1: page is resident (T1 or T2) → hit.
            // ------------------------------------------------
            Some(loc @ Loc::T1) => {
                // Move from T1 to T2 head.
                self.remove_from_list(page, loc);
                Self::push_head(&mut self.t2, page);
                self.location.insert(page, Loc::T2);
                self.hits += 1;
                true
            }
            Some(Loc::T2) => {
                // Move to T2 head.
                Self::move_to_head(&mut self.t2, page);
                self.hits += 1;
                true
            }

            // ------------------------------------------------
            // Case 2: ghost hit in B1 or B2 → adapt p + replace.
            // ------------------------------------------------
            Some(loc @ Loc::B1) => {
                // Adapt p upward.
                let delta = if self.b2.len() >= self.b1.len() {
                    1
                } else {
                    (self.b2.len() / self.b1.len()).max(1)
                };
                self.p = (self.p + delta).min(self.capacity);

                self.replace(false); // x not in B2 (it's in B1)
                self.remove_from_list(page, loc);
                Self::push_head(&mut self.t2, page);
                self.location.insert(page, Loc::T2);
                self.misses += 1;
                false
            }
            Some(loc @ Loc::B2) => {
                // Adapt p downward.
                let delta = if self.b1.len() >= self.b2.len() {
                    1
                } else {
                    (self.b1.len() / self.b2.len()).max(1)
                };
                self.p = self.p.saturating_sub(delta);

                self.replace(true); // x is in B2
                self.remove_from_list(page, loc);
                Self::push_head(&mut self.t2, page);
                self.location.insert(page, Loc::T2);
                self.misses += 1;
                false
            }

            // ------------------------------------------------
            // Case 3: complete miss.
            // ------------------------------------------------
            None => {
                self.misses += 1;

                // If cache is full, evict one page.
                if self.resident_len() >= self.capacity {
                    // When completely new page, the replace condition uses
                    // "x in B2" = false (since x wasn't in any list).
                    self.replace(false);
                }

                // Add new page to T1 head.
                Self::push_head(&mut self.t1, page);
                self.location.insert(page, Loc::T1);
                false
            }
        }
    }

    fn name(&self) -> &'static str {
        "ARC"
    }
    fn capacity(&self) -> usize {
        self.capacity
    }
    fn len(&self) -> usize {
        self.resident_len()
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
