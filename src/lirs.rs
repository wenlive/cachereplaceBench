use crate::cache::Cache;
use std::collections::HashSet;

/// LIRS (Low Inter-reference Recency Set) page-replacement algorithm.
///
/// Pages are split into two classes:
/// - **LIR**  — hot pages with small inter-reference recency; rarely evicted.
/// - **HIR**  — cold pages; candidates for eviction.
///
/// A global stack `S` records all page accesses in recency order (MRU at
/// front).  Resident HIR pages are also kept in a dedicated LRU list to
/// make eviction O(1).  A HIR page that is re-accessed quickly (small
/// recency) may be promoted to LIR; the least-recently-used LIR page is
/// demoted to HIR when the LIR set overflows.
pub struct LirsCache {
    capacity: usize,
    lir_limit: usize, // max LIR pages (≈ capacity / 2)

    /// Global stack — most recently accessed page at index 0.
    s: Vec<usize>,

    /// Set of page ids currently classified as LIR.
    lir: HashSet<usize>,

    /// HIR resident list in LRU order: index 0 = MRU, last = LRU.
    hir: Vec<usize>,

    hits: u64,
    misses: u64,
}

impl LirsCache {
    /// Current number of resident pages.
    fn resident_len(&self) -> usize {
        self.lir.len() + self.hir.len()
    }

    /// Remove `page` from the global stack `S` and return the index it
    /// occupied (its *recency* before removal).  Returns `None` if the
    /// page was not in `S`.
    fn s_remove(&mut self, page: usize) -> Option<usize> {
        self.s.iter().position(|&x| x == page).inspect(|&pos| {
            self.s.remove(pos);
        })
    }

    /// Push `page` to the front (MRU position) of `S`.
    fn s_push_front(&mut self, page: usize) {
        self.s.insert(0, page);
        // Bound stack size to avoid unbounded growth.
        while self.s.len() > 2 * self.capacity {
            self.s.pop();
        }
    }

    /// Find the LIR page with the largest recency (closest to the back
    /// of `S`).  Returns `None` only if the LIR set is empty.
    fn lru_lir(&self) -> Option<usize> {
        self.s.iter().rev().find(|&&p| self.lir.contains(&p)).copied()
    }

    /// Evict one resident page (always an HIR page).  If no HIR page
    /// exists, demote the LRU LIR page to HIR first, then evict it.
    fn evict(&mut self) {
        if !self.hir.is_empty() {
            // Evict the LRU HIR resident.
            let victim = self.hir.pop().unwrap();
            self.s_remove(victim);
        } else if !self.lir.is_empty() {
            // No HIR pages left — demote the LRU LIR and then evict it.
            if let Some(victim) = self.lru_lir() {
                self.lir.remove(&victim);
                // Now it's effectively HIR; evict it directly.
                self.s_remove(victim);
            }
        }
    }

    /// Try to promote `page` (currently a resident HIR) to LIR.
    /// Returns `true` if promotion succeeded.
    fn try_promote(&mut self, page: usize, recency: usize) {
        if self.lir.len() < self.lir_limit {
            // Room available — promote directly.
            self.hir.retain(|&x| x != page);
            self.lir.insert(page);
            return;
        }

        // LIR set is full.  Compare recency with the LRU LIR page.
        if let Some(lru) = self.lru_lir() {
            let lru_recency = self.s.iter().position(|&x| x == lru).unwrap_or(usize::MAX);
            if recency < lru_recency {
                // The HIR page was accessed more recently than the LRU LIR page.
                // Demote the LIR page, promote the HIR page.
                self.lir.remove(&lru);
                self.hir.insert(0, lru); // demoted LIR becomes resident HIR (MRU)

                self.hir.retain(|&x| x != page);
                self.lir.insert(page);
            }
        }
    }
}

impl LirsCache {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        LirsCache {
            capacity: cap,
            lir_limit: (cap / 2).max(1),
            s: Vec::new(),
            lir: HashSet::new(),
            hir: Vec::new(),
            hits: 0,
            misses: 0,
        }
    }
}

impl Cache for LirsCache {
    fn access(&mut self, page: usize) -> bool {
        // --- Case 1: LIR hit -------------------------------------------------
        if self.lir.contains(&page) {
            self.s_remove(page);
            self.s_push_front(page);
            self.hits += 1;
            return true;
        }

        // --- Case 2: HIR resident hit ----------------------------------------
        if let Some(hir_pos) = self.hir.iter().position(|&x| x == page) {
            // Move to MRU of HIR list.
            self.hir.remove(hir_pos);
            self.hir.insert(0, page);

            // Update global stack and get recency.
            let recency = self.s_remove(page).unwrap_or(0);
            self.s_push_front(page);

            // Attempt promotion to LIR.
            self.try_promote(page, recency);

            self.hits += 1;
            return true;
        }

        // --- Case 3: Miss ----------------------------------------------------
        self.misses += 1;

        // Evict if cache is full.
        if self.resident_len() >= self.capacity {
            self.evict();
        }

        // Add new page as resident HIR (MRU position).
        self.hir.insert(0, page);
        self.s_push_front(page);
        false
    }

    fn name(&self) -> &'static str {
        "LIRS"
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
