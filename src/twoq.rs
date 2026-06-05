use crate::cache::Cache;
use std::collections::{HashMap, VecDeque};

/// 2Q (Two-Queue) page-replacement algorithm.
///
/// Three structures:
/// - `A1in`  — FIFO queue for first-time pages (resident).
/// - `A1out` — FIFO ghost queue (page ids only, no data).
/// - `Am`    — LRU list for pages accessed ≥ 2 times (hot).
///
/// Total resident slots = |A1in| + |Am| ≤ capacity.
/// The ghost queue size is capped at `capacity` to bound memory.
pub struct TwoQCache {
    capacity: usize,
    kin: usize, // max A1in size (≈ capacity / 2)

    a1in: VecDeque<usize>,     // FIFO, front = oldest
    a1out: VecDeque<usize>,    // FIFO ghost, front = oldest
    am: Vec<usize>,            // LRU, index 0 = MRU, last = LRU

    /// Where each known page lives.
    location: HashMap<usize, Loc>,

    hits: u64,
    misses: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Loc {
    A1in,
    Am,
    A1out,
}

impl TwoQCache {
    /// Remove a specific page from A1in (linear scan).
    fn remove_a1in(&mut self, page: usize) {
        if let Some(p) = self.a1in.iter().position(|&x| x == page) {
            self.a1in.remove(p);
        }
    }

    /// Pop the oldest page from A1out, forgetting it.
    fn pop_a1out(&mut self) {
        if let Some(old) = self.a1out.pop_front() {
            self.location.remove(&old);
        }
    }

    /// Evict the LRU page from Am.
    fn evict_am_lru(&mut self) {
        if let Some(victim) = self.am.pop() {
            self.location.remove(&victim);
        }
    }

    /// Move a page to the MRU position of Am.
    fn am_move_to_mru(&mut self, page: usize) {
        self.am.retain(|&x| x != page);
        self.am.insert(0, page);
    }

    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        TwoQCache {
            capacity: cap,
            kin: (cap / 2).max(1),
            a1in: VecDeque::new(),
            a1out: VecDeque::new(),
            am: Vec::new(),
            location: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }
}

impl Cache for TwoQCache {
    fn access(&mut self, page: usize) -> bool {
        match self.location.get(&page).copied() {
            // Case 1: hit in Am (hot page) → move to MRU.
            Some(Loc::Am) => {
                self.am_move_to_mru(page);
                self.hits += 1;
                true
            }

            // Case 2: hit in A1in (second access) → promote to Am.
            Some(Loc::A1in) => {
                self.remove_a1in(page);
                self.am.insert(0, page);
                self.location.insert(page, Loc::Am);
                self.hits += 1;
                true
            }

            // Case 3: ghost hit in A1out → page was recently evicted
            //          but is accessed again; put it directly into Am.
            Some(Loc::A1out) => {
                self.a1out.retain(|&x| x != page);
                self.location.remove(&page);

                // Ensure Am has room.
                while self.am.len() >= self.capacity - self.kin {
                    self.evict_am_lru();
                }
                self.am.insert(0, page);
                self.location.insert(page, Loc::Am);
                self.misses += 1;
                false
            }

            // Case 4: complete miss.
            None => {
                self.misses += 1;

                // If A1in is full, demote its oldest page to A1out.
                if self.a1in.len() >= self.kin {
                    if let Some(oldest) = self.a1in.pop_front() {
                        self.location.remove(&oldest);
                        self.a1out.push_back(oldest);
                        self.location.insert(oldest, Loc::A1out);
                        // Bound ghost queue.
                        while self.a1out.len() > self.capacity {
                            self.pop_a1out();
                        }
                    }
                }

                // Also ensure Am + A1in ≤ capacity.
                while self.a1in.len() + self.am.len() >= self.capacity {
                    if !self.am.is_empty() {
                        self.evict_am_lru();
                    } else if !self.a1in.is_empty() {
                        let old = self.a1in.pop_front().unwrap();
                        self.location.remove(&old);
                    } else {
                        break;
                    }
                }

                // Insert new page into A1in.
                self.a1in.push_back(page);
                self.location.insert(page, Loc::A1in);
                false
            }
        }
    }

    fn name(&self) -> &'static str {
        "2Q"
    }
    fn capacity(&self) -> usize {
        self.capacity
    }
    fn len(&self) -> usize {
        self.a1in.len() + self.am.len()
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
