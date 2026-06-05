/// Aggregate statistics for one benchmark run.
#[derive(Debug, Clone)]
pub struct BenchResult {
    /// Algorithm name (e.g. "Clock", "ARC", …).
    pub algorithm: String,
    /// Access-pattern label.
    pub pattern: String,
    /// Cache capacity (slots).
    pub capacity: usize,
    /// Total number of page accesses.
    pub accesses: u64,
    /// Number of cache hits.
    pub hits: u64,
    /// Number of cache misses.
    pub misses: u64,
    /// Hit rate = hits / accesses.
    pub hit_rate: f64,
}

impl BenchResult {
    /// Build a result from the raw counters of a cache that has
    /// already finished processing a pattern.
    pub fn new(
        algorithm: &str,
        pattern: &str,
        capacity: usize,
        accesses: u64,
        hits: u64,
        misses: u64,
    ) -> Self {
        let hit_rate = if accesses > 0 {
            hits as f64 / accesses as f64
        } else {
            0.0
        };
        BenchResult {
            algorithm: algorithm.to_string(),
            pattern: pattern.to_string(),
            capacity,
            accesses,
            hits,
            misses,
            hit_rate,
        }
    }
}

/// Pretty-print a table of results.
pub fn print_table(results: &[BenchResult]) {
    if results.is_empty() {
        println!("(no results)");
        return;
    }

    // Column widths
    let w_alg = results.iter().map(|r| r.algorithm.len()).max().unwrap_or(8).max(9);
    let w_pat = results.iter().map(|r| r.pattern.len()).max().unwrap_or(10).max(10);
    let w_cap = 8;
    let w_acc = 10;
    let w_hit = 10;
    let w_mis = 10;
    let w_rate = 8;

    let sep = || {
        print!("+");
        print!("-{:-<w_alg$}-+", "");
        print!("-{:-<w_pat$}-+", "");
        print!("-{:-<w_cap$}-+", "");
        print!("-{:-<w_acc$}-+", "");
        print!("-{:-<w_hit$}-+", "");
        print!("-{:-<w_mis$}-+", "");
        println!("-{:-<w_rate$}-+", "");
    };

    let header = || {
        print!("| {:<w_alg$} ", "Algorithm");
        print!("| {:<w_pat$} ", "Pattern");
        print!("| {:<w_cap$} ", "Capacity");
        print!("| {:<w_acc$} ", "Accesses");
        print!("| {:<w_hit$} ", "Hits");
        print!("| {:<w_mis$} ", "Misses");
        println!("| {:<w_rate$} |", "HitRate");
    };

    sep();
    header();
    sep();

    for r in results {
        print!("| {:<w_alg$} ", r.algorithm);
        print!("| {:<w_pat$} ", r.pattern);
        print!("| {:>w_cap$} ", r.capacity);
        print!("| {:>w_acc$} ", r.accesses);
        print!("| {:>w_hit$} ", r.hits);
        print!("| {:>w_mis$} ", r.misses);
        println!("| {:>7.2}% |", r.hit_rate * 100.0);
    }
    sep();
}
