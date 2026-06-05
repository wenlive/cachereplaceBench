use rand::prelude::*;
use rand_distr::Zipf;

// Re-export for convenience
pub use rand::SeedableRng;

/// A finite stream of page-accesses produced by a well-known pattern.
pub struct Pattern {
    pub name: String,
    pub pages: Vec<usize>,
}

// ---------------------------------------------------------------------------
// Built-in patterns
// ---------------------------------------------------------------------------

/// Sequential scan: 0,1,2,...,range-1, repeated `repeat` times.
pub fn sequential(range: usize, repeat: usize) -> Pattern {
    let pages: Vec<usize> = (0..repeat)
        .flat_map(|_| 0..range)
        .collect();
    Pattern {
        name: format!("Sequential(r={range}, ×{repeat})"),
        pages,
    }
}

/// Uniform random accesses in [0, range).
pub fn uniform(range: usize, count: usize, seed: u64) -> Pattern {
    let mut rng = StdRng::seed_from_u64(seed);
    let pages: Vec<usize> = (0..count).map(|_| rng.gen_range(0..range)).collect();
    Pattern {
        name: format!("Uniform(r={range}, n={count}, s={seed})"),
        pages,
    }
}

/// Zipfian (power-law) distribution — a few pages are extremely hot.
/// `range` is the number of distinct pages, `skew` is typically 0.5–1.5
/// (higher = more skewed toward hot pages).
pub fn zipfian(range: usize, count: usize, skew: f64, seed: u64) -> Pattern {
    let mut rng = StdRng::seed_from_u64(seed);
    // rand_distr::Zipf expects a > 1.  We map the user-friendly skew.
    let a = (1.0 + skew).max(1.01);
    let dist = Zipf::new(range as u64, a).unwrap();
    let pages: Vec<usize> = (0..count)
        .map(|_| (rng.sample(dist) as usize).saturating_sub(1)) // Zipf returns 1..=range
        .collect();
    Pattern {
        name: format!("Zipf(r={range}, n={count}, skew={skew:.1})"),
        pages,
    }
}

/// Hot/cold pattern: `hot_ratio` fraction of accesses go to a small set
/// of `hot_pages` pages; the rest go uniformly to `cold_pages` pages.
pub fn hot_cold(
    hot_ratio: f64,
    hot_pages: usize,
    cold_pages: usize,
    count: usize,
    seed: u64,
) -> Pattern {
    let mut rng = StdRng::seed_from_u64(seed);
    let pages: Vec<usize> = (0..count)
        .map(|_| {
            if rng.gen::<f64>() < hot_ratio {
                rng.gen_range(0..hot_pages)
            } else {
                hot_pages + rng.gen_range(0..cold_pages)
            }
        })
        .collect();
    Pattern {
        name: format!(
            "HotCold(hot={hot_pct:.0}%×{hot_pages}, cold={cold_pages}, n={count})",
            hot_pct = hot_ratio * 100.0,
        ),
        pages,
    }
}

/// All standard patterns for a benchmark run.
pub fn standard_patterns() -> Vec<Pattern> {
    vec![
        sequential(200, 50),               // 10 000 accesses
        uniform(500, 10_000, 42),
        zipfian(500, 10_000, 0.8, 42),
        hot_cold(0.80, 50, 450, 10_000, 42),
    ]
}
